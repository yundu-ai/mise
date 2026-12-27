//! Adapter connecting `MisePluginHost` into `MiseKernelApp`'s `PluginActionBridge` seam.

use std::sync::{Arc, Mutex};

use ironside_core::agent::{ActionError, Actor};
use ironside_plugins::api::NoopHostBridge;
use mise_kernel::{PluginActionBridge, PluginSummaryView};
use serde_json::Value;

use crate::host::MisePluginHost;

/// Shared bridge injected into `MiseKernelApp` so `mise.list_plugins` and
/// `mise.invoke_plugin_tool` read live state from `MisePluginHost`.
pub struct SharedPluginActionBridge {
    host: Arc<Mutex<MisePluginHost>>,
}

impl SharedPluginActionBridge {
    pub fn new(host: Arc<Mutex<MisePluginHost>>) -> Self {
        Self { host }
    }
}

impl PluginActionBridge for SharedPluginActionBridge {
    fn list_plugins(&self) -> Vec<PluginSummaryView> {
        self.host
            .lock()
            .map(|h| h.plugin_summaries())
            .unwrap_or_default()
    }

    fn invoke_tool(
        &mut self,
        plugin_id: &str,
        tool_name: &str,
        params: &Value,
    ) -> Result<Value, ActionError> {
        let host = self.host.lock().map_err(|_| ActionError::ExecutionFailed {
            reason: "plugin host lock poisoned".into(),
        })?;
        host.invoke_stateless_tool(plugin_id, tool_name, params)
    }
}

impl MisePluginHost {
    /// Invokes a tool handler with a non-reentrant `NoopHostBridge` when called from inside
    /// `MiseKernelApp::execute` (`mise.invoke_plugin_tool`). Tools requiring full kernel
    /// dispatch should be invoked via [`MisePluginHost::invoke_tool`] on the outer host boundary.
    pub(crate) fn invoke_stateless_tool(
        &self,
        plugin_key: &str,
        tool_name: &str,
        params: &Value,
    ) -> Result<Value, ActionError> {
        let Some(pid) = self.find_plugin_by_key(plugin_key) else {
            return Err(ActionError::ExecutionFailed {
                reason: format!("plugin `{plugin_key}` not found"),
            });
        };
        let verified_key = self
            .verify_tool_permission(pid, plugin_key)
            .map_err(|reason| ActionError::PermissionDenied {
                actor: Actor::plugin(plugin_key),
                action: crate::points::CAP_TOOL_INVOKE.into(),
                reason,
            })?;
        let Some(handler) = self.get_tool_handler(pid, tool_name) else {
            return Err(ActionError::ExecutionFailed {
                reason: format!("tool `{tool_name}` not registered on plugin `{verified_key}`"),
            });
        };
        let actor = Actor::plugin(verified_key);
        let mut noop = NoopHostBridge;
        handler.execute(params, &actor, &mut noop)
    }
}
