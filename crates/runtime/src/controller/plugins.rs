//! Capability-gated plugin UI slot action dispatch and lifecycle reclamation
//! decoupled via `mise_core::ExtensionHostPort`.

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use mise_core::{ExtensionDispatchOutcome, ExtensionPluginHandle};
use serde_json::Value;

use super::{CommandReceipt, MiseRuntime};

impl MiseRuntime {
    pub fn dispatch_plugin_slot_action(
        &self,
        plugin_key: &str,
        action: &str,
        params: Value,
    ) -> CommandReceipt {
        let outcome = {
            let Ok(host) = self.plugin_host.lock() else {
                return CommandReceipt::failed("Extension host lock poisoned.");
            };
            let Ok(mut kernel) = self.kernel.lock() else {
                return CommandReceipt::failed("Kernel lock poisoned.");
            };
            let mut dispatch_kernel =
                |actor_plugin_key: &str,
                 action_name: &str,
                 action_params: Value|
                 -> Result<ExtensionDispatchOutcome, String> {
                    let req = ActionRequest::new(
                        Actor::plugin(actor_plugin_key.to_string()),
                        action_name,
                        action_params,
                    );
                    match kernel.dispatch(req) {
                        Ok(DispatchOutcome::Applied(out)) => {
                            Ok(ExtensionDispatchOutcome::Applied { output: out.output })
                        }
                        Ok(DispatchOutcome::PendingApproval(p)) => {
                            Ok(ExtensionDispatchOutcome::PendingApproval {
                                approval_id: p.id.0,
                            })
                        }
                        Err(err) => Err(err.to_string()),
                    }
                };
            host.dispatch_ui_slot_action(plugin_key, action, params, &mut dispatch_kernel)
        };
        match outcome {
            Ok(ExtensionDispatchOutcome::Applied { output }) => {
                let count_hint = output
                    .get("count")
                    .and_then(Value::as_u64)
                    .map(|n| format!(" ({n} items)"))
                    .unwrap_or_default();
                CommandReceipt::applied(
                    format!("Plugin `{plugin_key}` ran `{action}`{count_hint}."),
                    Some(output),
                )
            }
            Ok(ExtensionDispatchOutcome::PendingApproval { approval_id }) => {
                CommandReceipt::applied(
                    format!(
                        "Plugin `{plugin_key}` action `{action}` awaits approval #{approval_id}."
                    ),
                    None,
                )
            }
            Err(err) => CommandReceipt::failed(format!(
                "Plugin `{plugin_key}` blocked on `{action}`: {err}"
            )),
        }
    }

    pub fn deactivate_plugin(&self, plugin_id: ExtensionPluginHandle) {
        if let Ok(mut host) = self.plugin_host.lock() {
            host.deactivate_plugin(plugin_id);
        }
    }

    pub fn unload_plugin(&self, plugin_id: ExtensionPluginHandle) {
        if let Ok(mut host) = self.plugin_host.lock() {
            host.unload_plugin(plugin_id);
        }
    }

    pub fn fail_plugin(&self, plugin_id: ExtensionPluginHandle, reason: &str) {
        if let Ok(mut host) = self.plugin_host.lock() {
            host.mark_plugin_failed(plugin_id, reason);
        }
    }
}
