//! Plugin discovery and capability-gated tool invocation kernel actions.

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use serde_json::{Value, json};

use super::{object_schema, req_str};
use crate::MiseKernelApp;

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.list_plugins",
            "List Mise Plugins",
            "List registered MisePlugins, runtime types, states, extension points, and granted capabilities",
            ActionRisk::Read,
            object_schema(json!({}), &[]),
        ),
        ActionDescriptor::new(
            "mise.invoke_plugin_tool",
            "Invoke Plugin Tool",
            "Invoke a capability-gated tool contributed by an active MisePlugin",
            ActionRisk::Write,
            object_schema(
                json!({
                    "plugin_id": { "type": "string", "minLength": 1 },
                    "tool": { "type": "string", "minLength": 1 },
                    "params": { "type": "object" }
                }),
                &["plugin_id", "tool"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.list_plugins" => Some(list_plugins(app)),
        "mise.invoke_plugin_tool" => Some(invoke_plugin_tool(app, &request.params)),
        _ => None,
    }
}

fn list_plugins(app: &MiseKernelApp) -> Result<Value, ActionError> {
    let plugins = app
        .plugin_bridge
        .as_ref()
        .map(|b| b.list_plugins())
        .unwrap_or_default();
    Ok(json!({
        "plugins": plugins,
        "count": plugins.len(),
    }))
}

fn invoke_plugin_tool(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let plugin_id = req_str(params, "plugin_id")?;
    let tool_name = req_str(params, "tool")?;
    let tool_params = params.get("params").cloned().unwrap_or_else(|| json!({}));

    let Some(bridge) = app.plugin_bridge.as_mut() else {
        return Err(ActionError::ExecutionFailed {
            reason: "no plugin host bridge is attached to MiseKernelApp".into(),
        });
    };
    let output = bridge.invoke_tool(plugin_id, tool_name, &tool_params)?;
    Ok(json!({
        "plugin_id": plugin_id,
        "tool": tool_name,
        "output": output,
    }))
}
