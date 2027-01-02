//! Sandboxed `MisePluginHost` integrating `ironside-plugins` (`PluginRuntime`, static + WASM)
//! with `ironside_ui::KernelPluginBridge`, default-deny `CapabilityPolicy`, revocation, and cleanup.

mod dispatch;
mod port;

use std::collections::BTreeMap;
use std::sync::Arc;

use ironside_core::agent::{
    ActionRisk, ActorKind, ActorSelector, CapabilityPolicy, CapabilityRule,
};
use ironside_core::semantic::{NativeIslandData, SemanticKey};
use ironside_kernel::AgentKernel;
use ironside_plugins::api::{PluginId, PluginLifecycle};
use ironside_plugins::error::PluginError;
use ironside_plugins::manifest::{PluginManifest, RuntimeType};
use ironside_plugins::runtime::PluginRuntime;
#[cfg(feature = "wasm-sandbox")]
use ironside_plugins::runtime::SandboxLimits;
use ironside_ui::KernelPluginBridge;
use mise_kernel::MiseKernelApp;

use crate::points::register_mise_extension_points;
use crate::traits::{ImporterHandler, ToolHandler, TransformerHandler};

/// Host-managed sandboxed plugin runtime for Mise.
///
/// Defaults to `CapabilityPolicy::default_deny()`, enforces capability pre-checks and live
/// revocation, bridges every kernel interaction through `KernelPluginBridge`, routes all
/// `mise.transformer` outputs through `mise.propose_draft`, and automatically reclaims all
/// contributions, handlers, UI slots, and declared native islands on failure, deactivation, or unload.
pub struct MisePluginHost {
    pub(super) runtime: PluginRuntime,
    pub(super) plugin_runtimes: BTreeMap<PluginId, RuntimeType>,
    pub(super) importers: BTreeMap<PluginId, Arc<dyn ImporterHandler>>,
    pub(super) transformers: BTreeMap<PluginId, Arc<dyn TransformerHandler>>,
    pub(super) tools: BTreeMap<(PluginId, String), Arc<dyn ToolHandler>>,
    pub(super) declared_islands: BTreeMap<(String, SemanticKey), NativeIslandData>,
}

impl Default for MisePluginHost {
    fn default() -> Self {
        Self::new()
    }
}

impl MisePluginHost {
    /// Creates a new `MisePluginHost` initialized with `CapabilityPolicy::default_deny()`.
    pub fn new() -> Self {
        Self::with_policy(CapabilityPolicy::default_deny())
    }

    /// Creates a new `MisePluginHost` with an explicit `CapabilityPolicy`.
    pub fn with_policy(policy: CapabilityPolicy) -> Self {
        let mut runtime = PluginRuntime::with_policy(policy);
        register_mise_extension_points(runtime.registry_mut())
            .expect("canonical Mise extension points must register cleanly");
        Self {
            runtime,
            plugin_runtimes: BTreeMap::new(),
            importers: BTreeMap::new(),
            transformers: BTreeMap::new(),
            tools: BTreeMap::new(),
            declared_islands: BTreeMap::new(),
        }
    }

    pub fn runtime(&self) -> &PluginRuntime {
        &self.runtime
    }

    pub fn policy(&self) -> &CapabilityPolicy {
        self.runtime.policy()
    }

    /// Replaces the live `CapabilityPolicy`; revocations take effect on the very next call.
    pub fn set_policy(&mut self, policy: CapabilityPolicy) {
        self.runtime.set_policy(policy);
    }

    pub fn allow_plugin_capability(
        &mut self,
        plugin_key: &str,
        action_pattern: &str,
        max_risk: ActionRisk,
    ) {
        let policy = self.runtime.policy().clone().with_rule(
            CapabilityRule::allow(ActorSelector::Exact {
                kind: ActorKind::Plugin,
                id: plugin_key.to_string(),
            })
            .with_action_pattern(action_pattern)
            .with_max_risk(max_risk),
        );
        self.runtime.set_policy(policy);
    }

    pub fn revoke_plugin_capability(&mut self, plugin_key: &str, action_pattern: &str) {
        let policy = self.runtime.policy().clone().with_rule(
            CapabilityRule::deny(ActorSelector::Exact {
                kind: ActorKind::Plugin,
                id: plugin_key.to_string(),
            })
            .with_action_pattern(action_pattern)
            .with_max_risk(ActionRisk::Destructive),
        );
        self.runtime.set_policy(policy);
    }

    pub fn load_static_plugin(
        &mut self,
        manifest: PluginManifest,
        plugin: Box<dyn PluginLifecycle>,
    ) -> Result<PluginId, PluginError> {
        let id = self.runtime.load_static_plugin(manifest, plugin)?;
        self.plugin_runtimes.insert(id, RuntimeType::Static);
        Ok(id)
    }

    #[cfg(feature = "wasm-sandbox")]
    pub fn load_wasm_plugin(
        &mut self,
        manifest: PluginManifest,
        component_bytes: &[u8],
        limits: SandboxLimits,
    ) -> Result<PluginId, PluginError> {
        let id = self
            .runtime
            .load_wasm_plugin(manifest, component_bytes, limits)?;
        self.plugin_runtimes.insert(id, RuntimeType::Wasm);
        Ok(id)
    }

    pub fn attach_importer(&mut self, plugin_id: PluginId, handler: Arc<dyn ImporterHandler>) {
        self.importers.insert(plugin_id, handler);
    }

    pub fn attach_transformer(
        &mut self,
        plugin_id: PluginId,
        handler: Arc<dyn TransformerHandler>,
    ) {
        self.transformers.insert(plugin_id, handler);
    }

    pub fn attach_tool(&mut self, plugin_id: PluginId, handler: Arc<dyn ToolHandler>) {
        let name = handler.tool_name().to_string();
        self.tools.insert((plugin_id, name), handler);
    }

    pub fn init_plugin(
        &mut self,
        plugin_id: PluginId,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<(), PluginError> {
        let mut bridge = KernelPluginBridge::new(kernel);
        let res = self.runtime.init_plugin_with_bridge(plugin_id, &mut bridge);
        if res.is_err() {
            self.reclaim_plugin_local_state(plugin_id);
        }
        res
    }

    pub fn activate_plugin(
        &mut self,
        plugin_id: PluginId,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<(), PluginError> {
        let mut bridge = KernelPluginBridge::new(kernel);
        let res = self
            .runtime
            .activate_plugin_with_bridge(plugin_id, &mut bridge);
        match res {
            Ok(()) => {
                for ((owner, key), data) in bridge.declared_islands() {
                    self.declared_islands
                        .insert((owner.clone(), key.clone()), data.clone());
                }
                Ok(())
            }
            Err(err) => {
                self.reclaim_plugin_local_state(plugin_id);
                Err(err)
            }
        }
    }

    pub fn deactivate_plugin(
        &mut self,
        plugin_id: PluginId,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<(), PluginError> {
        let mut bridge = KernelPluginBridge::new(kernel);
        let res = self
            .runtime
            .deactivate_plugin_with_bridge(plugin_id, &mut bridge);
        self.reclaim_plugin_local_state(plugin_id);
        res
    }

    pub fn unload_plugin(
        &mut self,
        plugin_id: PluginId,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<(), PluginError> {
        let mut bridge = KernelPluginBridge::new(kernel);
        let res = self
            .runtime
            .unload_plugin_with_bridge(plugin_id, &mut bridge);
        self.reclaim_plugin_local_state(plugin_id);
        res
    }

    pub fn mark_plugin_failed(
        &mut self,
        plugin_id: PluginId,
        reason: impl Into<String>,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<(), PluginError> {
        let mut bridge = KernelPluginBridge::new(kernel);
        let res = self
            .runtime
            .mark_plugin_failed_with_bridge(plugin_id, reason, &mut bridge);
        self.reclaim_plugin_local_state(plugin_id);
        res
    }

    pub fn declared_islands(&self) -> &BTreeMap<(String, SemanticKey), NativeIslandData> {
        &self.declared_islands
    }

    pub fn find_plugin_by_key(&self, plugin_key: &str) -> Option<PluginId> {
        self.runtime
            .plugins()
            .iter()
            .find(|p| p.metadata.plugin_key == plugin_key)
            .map(|p| p.id)
    }

    fn reclaim_plugin_local_state(&mut self, plugin_id: PluginId) {
        if let Some(inst) = self.runtime.get_plugin(plugin_id) {
            let key = inst.metadata.plugin_key.clone();
            self.declared_islands.retain(|(owner, _), _| owner != &key);
        }
        self.importers.remove(&plugin_id);
        self.transformers.remove(&plugin_id);
        self.tools.retain(|(pid, _), _| *pid != plugin_id);
    }
}
