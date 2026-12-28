//! Capability-gated plugin UI slot action dispatch and lifecycle reclamation.

use ironside_core::agent::DispatchOutcome;
use mise_plugins::PluginId;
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
                return CommandReceipt::failed("Plugin host lock poisoned.");
            };
            let Ok(mut kernel) = self.kernel.lock() else {
                return CommandReceipt::failed("Kernel lock poisoned.");
            };
            host.dispatch_ui_slot_action(plugin_key, action, params, &mut kernel)
        };
        match outcome {
            Ok(DispatchOutcome::Applied(out)) => {
                let count_hint = out
                    .output
                    .get("count")
                    .and_then(Value::as_u64)
                    .map(|n| format!(" ({n} items)"))
                    .unwrap_or_default();
                CommandReceipt::applied(
                    format!("Plugin `{plugin_key}` ran `{action}`{count_hint}."),
                    Some(out.output),
                )
            }
            Ok(DispatchOutcome::PendingApproval(p)) => CommandReceipt::applied(
                format!(
                    "Plugin `{plugin_key}` action `{action}` awaits approval #{}.",
                    p.id
                ),
                None,
            ),
            Err(err) => CommandReceipt::failed(format!(
                "Plugin `{plugin_key}` blocked on `{action}`: {err}"
            )),
        }
    }

    pub fn deactivate_plugin(&self, plugin_id: PluginId) {
        if let (Ok(mut host), Ok(mut kernel)) = (self.plugin_host.lock(), self.kernel.lock()) {
            let _ = host.deactivate_plugin(plugin_id, &mut kernel);
        }
    }

    pub fn unload_plugin(&self, plugin_id: PluginId) {
        if let (Ok(mut host), Ok(mut kernel)) = (self.plugin_host.lock(), self.kernel.lock()) {
            let _ = host.unload_plugin(plugin_id, &mut kernel);
        }
    }

    pub fn fail_plugin(&self, plugin_id: PluginId, reason: &str) {
        if let (Ok(mut host), Ok(mut kernel)) = (self.plugin_host.lock(), self.kernel.lock()) {
            let _ = host.mark_plugin_failed(plugin_id, reason, &mut kernel);
        }
    }
}
