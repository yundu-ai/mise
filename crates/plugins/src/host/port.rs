//! `mise_core::ExtensionHostPort` implementation and external directory discovery for `MisePluginHost`.

use std::fs;
use std::path::{Path, PathBuf};

use ironside_plugins::api::{NoopHostBridge, PluginId};
use ironside_plugins::ipc::PlatformRuntimePolicy;
use ironside_plugins::manifest::{
    HostManifestContext, LazyPluginManifest, PluginManifestTomlExt, validate_lazy_manifest,
};
use mise_core::{
    ActiveUiSlotContribution, ExtensionDispatchOutcome, ExtensionHostPort, ExtensionPluginHandle,
    KernelActionDispatcher, UiSlotId,
};
use mise_i18n::{AppLocale, I18nContext};
use serde_json::Value;

use crate::samples::localize_sample_ui_slot;

use super::MisePluginHost;

/// Lazily discovered external plugin manifest record.
#[derive(Debug, Clone)]
pub struct ExternalPluginRecord {
    pub manifest: LazyPluginManifest,
    pub manifest_path: PathBuf,
}

/// Result of lazily discovering external plugins under a directory against a platform policy.
#[derive(Debug, Clone, Default)]
pub struct ExternalDiscoveryReport {
    pub accepted: Vec<ExternalPluginRecord>,
    pub rejected: Vec<(String, String)>,
}

impl MisePluginHost {
    /// Lazily discovers external `plugin.toml` manifests under `dir` (without loading `.wasm`
    /// bytes) and filters them against the active platform runtime policy (e.g. rejecting local
    /// WASM on iOS App Store while accepting declarative and remote MCP/HTTP plugins).
    pub fn discover_external_manifests(
        dir: &Path,
        policy: &PlatformRuntimePolicy,
    ) -> Result<ExternalDiscoveryReport, String> {
        let mut accepted = Vec::new();
        let mut rejected = Vec::new();
        let host_ctx = HostManifestContext::default();

        let entries = fs::read_dir(dir)
            .map_err(|err| format!("failed to read plugin directory {}: {err}", dir.display()))?;
        for entry in entries.flatten() {
            let candidate = entry.path().join("plugin.toml");
            if !candidate.is_file() {
                continue;
            }
            let raw = fs::read_to_string(&candidate)
                .map_err(|err| format!("failed to read {}: {err}", candidate.display()))?;
            let manifest = LazyPluginManifest::from_toml(&raw)
                .map_err(|err| format!("invalid manifest {}: {err}", candidate.display()))?;
            validate_lazy_manifest(&manifest, &host_ctx)
                .map_err(|err| format!("manifest validation failed {}: {err}", candidate.display()))?;
            if policy.is_allowed(manifest.plugin.runtime) {
                accepted.push(ExternalPluginRecord {
                    manifest,
                    manifest_path: candidate,
                });
            } else {
                rejected.push((
                    manifest.plugin.id.clone(),
                    format!(
                        "runtime `{:?}` is not permitted under platform policy `{:?}`",
                        manifest.plugin.runtime, policy.platform
                    ),
                ));
            }
        }
        accepted.sort_by(|a, b| a.manifest.plugin.id.cmp(&b.manifest.plugin.id));
        Ok(ExternalDiscoveryReport { accepted, rejected })
    }

    fn clear_plugin_registrations(&mut self, id: PluginId) {
        self.plugin_runtimes.remove(&id);
        self.importers.remove(&id);
        self.transformers.remove(&id);
        self.tools.retain(|(pid, _), _| *pid != id);
    }
}

impl ExtensionHostPort for MisePluginHost {
    fn ui_slot_contributions(
        &self,
        slot: UiSlotId,
        locale_tag: &str,
    ) -> Vec<ActiveUiSlotContribution> {
        let locale = if locale_tag.to_ascii_lowercase().starts_with("zh") {
            AppLocale::ZhCn
        } else {
            AppLocale::EnUs
        };
        let i18n = I18nContext::new(locale);
        MisePluginHost::ui_slot_contributions(self, slot)
            .into_iter()
            .map(|c| localize_sample_ui_slot(c, &i18n))
            .collect()
    }

    fn dispatch_ui_slot_action(
        &self,
        plugin_key: &str,
        action: &str,
        params: Value,
        dispatch_kernel: KernelActionDispatcher<'_>,
    ) -> Result<ExtensionDispatchOutcome, String> {
        if self.find_plugin_by_key(plugin_key).is_none() {
            return Err(format!("plugin `{plugin_key}` is not loaded"));
        }
        dispatch_kernel(plugin_key, action, params)
    }

    fn find_plugin_by_key(&self, plugin_key: &str) -> Option<ExtensionPluginHandle> {
        MisePluginHost::find_plugin_by_key(self, plugin_key).map(|id| ExtensionPluginHandle(id.0))
    }

    fn deactivate_plugin(&mut self, handle: ExtensionPluginHandle) {
        let id = PluginId(handle.0);
        let mut bridge = NoopHostBridge;
        let _ = self.runtime.deactivate_plugin_with_bridge(id, &mut bridge);
        self.clear_plugin_registrations(id);
    }

    fn unload_plugin(&mut self, handle: ExtensionPluginHandle) {
        let id = PluginId(handle.0);
        let mut bridge = NoopHostBridge;
        let _ = self.runtime.unload_plugin_with_bridge(id, &mut bridge);
        self.clear_plugin_registrations(id);
    }

    fn mark_plugin_failed(&mut self, handle: ExtensionPluginHandle, reason: &str) {
        let id = PluginId(handle.0);
        let mut bridge = NoopHostBridge;
        let _ = self
            .runtime
            .mark_plugin_failed_with_bridge(id, reason, &mut bridge);
        self.clear_plugin_registrations(id);
    }
}
