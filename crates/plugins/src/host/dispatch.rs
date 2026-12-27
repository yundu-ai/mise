//! Capability-gated extension execution, `RecipeDraft` transformer guard, and UI slot queries.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use ironside_core::agent::{
    ActionError, ActionRequest, ActionRisk, Actor, CapabilityEffect, DispatchOutcome,
};
use ironside_kernel::AgentKernel;
use ironside_plugins::api::{CapabilityHandle, ExtensionPointId, PluginHostBridge, PluginId};
use ironside_plugins::manifest::RuntimeType;
use ironside_plugins::runtime::PluginState;
use ironside_ui::KernelPluginBridge;
use mise_core::{MiseError, RecipeId, validate_schema_org_recipe};
use mise_kernel::{MiseKernelApp, PluginSummaryView};
use mise_store::validate_mise_bundle_bytes;
use serde_json::{Value, json};

use super::MisePluginHost;
use crate::points::{
    ActiveUiSlotContribution, CAP_IMPORTER_RUN, CAP_ISLAND_DECLARE, CAP_TOOL_INVOKE,
    CAP_TRANSFORMER_RUN, EXT_IMPORTER, EXT_TOOL, EXT_TRANSFORMER, EXT_UI_SLOT, UiSlotContribution,
    UiSlotId,
};
use crate::traits::{ImporterOutput, ToolHandler};

impl MisePluginHost {
    /// Runs a `mise.importer` plugin and validates every emitted Schema.org document or `.mise` v2 archive.
    pub fn run_importer(
        &self,
        plugin_id: PluginId,
        source_path: &Path,
        options: &Value,
    ) -> Result<ImporterOutput, MiseError> {
        let plugin_key =
            self.require_running_capability(plugin_id, EXT_IMPORTER, CAP_IMPORTER_RUN)?;
        let handler = self.importers.get(&plugin_id).ok_or_else(|| {
            MiseError::NotFound(format!(
                "no importer handler attached to plugin `{plugin_key}`"
            ))
        })?;
        let output = handler.run_import(source_path, options)?;
        match &output {
            ImporterOutput::SchemaOrgDocuments(docs) => {
                for (idx, doc) in docs.iter().enumerate() {
                    let report = validate_schema_org_recipe(doc);
                    if !report.valid {
                        return Err(MiseError::InvalidInput(format!(
                            "importer `{plugin_key}` emitted invalid Schema.org document #{idx}: {:?}",
                            report.errors
                        )));
                    }
                }
            }
            ImporterOutput::MiseBundleBytes(bytes) => {
                let check = validate_mise_bundle_bytes(bytes);
                if !check.valid {
                    return Err(MiseError::InvalidInput(format!(
                        "importer `{plugin_key}` emitted invalid .mise bundle: {}",
                        check.errors.join("; ")
                    )));
                }
            }
        }
        Ok(output)
    }

    /// Runs a `mise.transformer` plugin and forces its proposal through `mise.propose_draft`
    /// (ADR-0003 / ADR-0007: transformers never silently mutate live recipes).
    pub fn run_transformer(
        &self,
        plugin_id: PluginId,
        recipe_id: RecipeId,
        params: &Value,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<DispatchOutcome, ActionError> {
        let plugin_key = self
            .require_running_capability(plugin_id, EXT_TRANSFORMER, CAP_TRANSFORMER_RUN)
            .map_err(|e| ActionError::PermissionDenied {
                actor: Actor::plugin(plugin_id.to_string()),
                action: CAP_TRANSFORMER_RUN.into(),
                reason: e.to_string(),
            })?;
        let handler =
            self.transformers
                .get(&plugin_id)
                .ok_or_else(|| ActionError::ExecutionFailed {
                    reason: format!("no transformer handler attached to plugin `{plugin_key}`"),
                })?;

        let recipe = kernel
            .app()
            .store()
            .get_recipe(recipe_id)
            .map_err(|e| ActionError::StorageFailed {
                reason: e.to_string(),
            })?
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("recipe `{recipe_id}` not found"),
            })?;

        let proposal =
            handler
                .transform(&recipe, params)
                .map_err(|e| ActionError::ExecutionFailed {
                    reason: e.to_string(),
                })?;

        let mut bridge = KernelPluginBridge::new(kernel);
        let req = ActionRequest::new(
            Actor::plugin(plugin_key.clone()),
            "mise.propose_draft",
            json!({
                "target_recipe_id": proposal.target_recipe_id.map(|id| id.to_string()),
                "title": proposal.proposed_recipe.title,
                "subtitle": proposal.proposed_recipe.subtitle,
                "base_servings": proposal.proposed_recipe.base_servings,
                "ingredients": proposal.proposed_recipe.ingredients,
                "steps": proposal.proposed_recipe.steps,
                "provider": format!("plugin:{plugin_key}"),
                "rationale": proposal.rationale,
            }),
        );
        bridge.dispatch_action(req)
    }

    /// Invokes a `mise.tool` handler through `KernelPluginBridge` under live capability policy.
    pub fn invoke_tool(
        &self,
        plugin_key: &str,
        tool_name: &str,
        params: &Value,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<Value, ActionError> {
        let plugin_id =
            self.find_plugin_by_key(plugin_key)
                .ok_or_else(|| ActionError::ExecutionFailed {
                    reason: format!("plugin `{plugin_key}` not found"),
                })?;
        let verified_key = self
            .require_running_capability(plugin_id, EXT_TOOL, CAP_TOOL_INVOKE)
            .map_err(|e| ActionError::PermissionDenied {
                actor: Actor::plugin(plugin_key),
                action: CAP_TOOL_INVOKE.into(),
                reason: e.to_string(),
            })?;
        let handler = self
            .tools
            .get(&(plugin_id, tool_name.to_string()))
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("tool `{tool_name}` not registered on plugin `{verified_key}`"),
            })?;
        let actor = Actor::plugin(verified_key);
        let mut bridge = KernelPluginBridge::new(kernel);
        handler.execute(params, &actor, &mut bridge)
    }

    /// Dispatches a button press originating from a `mise.ui_slot` contribution through both
    /// plugin capability policy and `KernelPluginBridge`.
    pub fn dispatch_ui_slot_action(
        &self,
        plugin_key: &str,
        action: &str,
        params: Value,
        kernel: &mut AgentKernel<MiseKernelApp>,
    ) -> Result<DispatchOutcome, ActionError> {
        let plugin_id =
            self.find_plugin_by_key(plugin_key)
                .ok_or_else(|| ActionError::ExecutionFailed {
                    reason: format!("plugin `{plugin_key}` not found"),
                })?;
        let inst =
            self.runtime
                .get_plugin(plugin_id)
                .ok_or_else(|| ActionError::ExecutionFailed {
                    reason: format!("plugin `{plugin_key}` not found"),
                })?;
        if inst.state != PluginState::Running {
            return Err(ActionError::PermissionDenied {
                actor: Actor::plugin(plugin_key),
                action: action.to_string(),
                reason: format!("plugin `{plugin_key}` is not running"),
            });
        }
        let desc = kernel
            .actions()
            .into_iter()
            .find(|d| d.name == action)
            .ok_or_else(|| ActionError::UnknownAction {
                action: action.to_string(),
            })?;
        let caps = CapabilityHandle::for_plugin_with_grants(
            plugin_key.to_string(),
            self.runtime.policy().clone(),
            inst.granted_capabilities().iter().cloned(),
        );
        if caps.evaluate(action, desc.risk, None) != CapabilityEffect::Allow {
            return Err(ActionError::PermissionDenied {
                actor: Actor::plugin(plugin_key),
                action: action.to_string(),
                reason: format!("plugin `{plugin_key}` is not authorized to invoke `{action}`"),
            });
        }
        let mut bridge = KernelPluginBridge::new(kernel);
        bridge.dispatch_action(ActionRequest::new(
            Actor::plugin(plugin_key),
            action,
            params,
        ))
    }

    /// Returns all currently active declarative UI contributions registered for `slot`.
    /// Contributions disappear immediately when a plugin deactivates, unloads, or fails.
    pub fn ui_slot_contributions(&self, slot: UiSlotId) -> Vec<ActiveUiSlotContribution> {
        let point = ExtensionPointId::new(EXT_UI_SLOT);
        let mut out = Vec::new();
        for entry in self.runtime.registry().contributions_for_point(&point) {
            let Some(inst) = self.runtime.get_plugin(entry.plugin_id) else {
                continue;
            };
            if inst.state != PluginState::Running {
                continue;
            }
            let Ok(parsed) = serde_json::from_value::<UiSlotContribution>(entry.data.clone())
            else {
                continue;
            };
            if parsed.slot != slot {
                continue;
            }
            let caps = CapabilityHandle::for_plugin_with_grants(
                entry.plugin_key.clone(),
                self.runtime.policy().clone(),
                inst.granted_capabilities().iter().cloned(),
            );
            let is_static =
                self.plugin_runtimes.get(&entry.plugin_id) == Some(&RuntimeType::Static);
            let island_authorized = is_static
                && parsed.native_island.is_some()
                && caps.evaluate(CAP_ISLAND_DECLARE, ActionRisk::Write, None)
                    == CapabilityEffect::Allow;

            out.push(ActiveUiSlotContribution {
                plugin_key: entry.plugin_key.clone(),
                contribution_id: entry.id.value(),
                contribution: parsed,
                island_authorized,
            });
        }
        out
    }

    /// Produces structured plugin inventory for `mise.list_plugins` and `mise-cli plugins list`.
    pub fn plugin_summaries(&self) -> Vec<PluginSummaryView> {
        self.runtime
            .plugins()
            .iter()
            .map(|inst| {
                let points: BTreeSet<String> = self
                    .runtime
                    .registry()
                    .contributions_for_plugin(inst.id)
                    .into_iter()
                    .map(|c| c.extension_point_id.as_str().to_string())
                    .collect();
                let rt = self
                    .plugin_runtimes
                    .get(&inst.id)
                    .copied()
                    .unwrap_or(RuntimeType::Static);
                PluginSummaryView {
                    plugin_id: inst.metadata.plugin_key.clone(),
                    name: inst.metadata.name.clone(),
                    version: inst.metadata.version.to_string(),
                    runtime: format!("{rt:?}").to_lowercase(),
                    state: format!("{:?}", inst.state),
                    extension_points: points.into_iter().collect(),
                    granted_capabilities: inst.granted_capabilities().to_vec(),
                }
            })
            .collect()
    }

    fn require_running_capability(
        &self,
        plugin_id: PluginId,
        extension_point: &str,
        capability: &str,
    ) -> Result<String, MiseError> {
        let inst = self
            .runtime
            .get_plugin(plugin_id)
            .ok_or_else(|| MiseError::NotFound(format!("plugin `{plugin_id}` not found")))?;
        let key = inst.metadata.plugin_key.clone();
        if inst.state != PluginState::Running {
            return Err(MiseError::PermissionDenied(format!(
                "plugin `{key}` is in state {:?}, expected Running",
                inst.state
            )));
        }
        let has_contribution = self
            .runtime
            .registry()
            .contributions_for_plugin(plugin_id)
            .iter()
            .any(|c| c.extension_point_id.as_str() == extension_point);
        if !has_contribution {
            return Err(MiseError::PermissionDenied(format!(
                "plugin `{key}` has not registered a contribution on `{extension_point}`"
            )));
        }
        let caps = CapabilityHandle::for_plugin_with_grants(
            key.clone(),
            self.runtime.policy().clone(),
            inst.granted_capabilities().iter().cloned(),
        );
        if caps.evaluate(capability, ActionRisk::Write, None) != CapabilityEffect::Allow {
            return Err(MiseError::PermissionDenied(format!(
                "plugin `{key}` lacks capability `{capability}` under active CapabilityPolicy"
            )));
        }
        Ok(key)
    }

    pub(crate) fn verify_tool_permission(
        &self,
        plugin_id: PluginId,
        _plugin_key: &str,
    ) -> Result<String, String> {
        self.require_running_capability(plugin_id, EXT_TOOL, CAP_TOOL_INVOKE)
            .map_err(|e| e.to_string())
    }

    pub(crate) fn get_tool_handler(
        &self,
        plugin_id: PluginId,
        tool_name: &str,
    ) -> Option<Arc<dyn ToolHandler>> {
        self.tools.get(&(plugin_id, tool_name.to_string())).cloned()
    }
}
