//! `plugins list` and `plugins run` commands wired to `MisePluginHost`.

use std::fs;
use std::path::Path;

use mise_plugins::{
    COOKLIKEHOC_IMPORTER_ID, COOKLIKEHOC_PLUGIN_ID, ImporterOutput, SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID,
};
use serde_json::{Value, json};

use crate::{EXIT_ERROR, EXIT_NOT_FOUND, EXIT_VALIDATION_FAILED, open_cli_runtime};

use super::CmdResult;

pub fn cmd_plugins_list(data_dir: &Path) -> CmdResult {
    let (_kernel, host_arc) = match open_cli_runtime(data_dir, false) {
        Ok(rt) => rt,
        Err(err) => {
            return CmdResult::fail("plugins list", EXIT_ERROR, err.to_string(), json!({}));
        }
    };
    let summaries = host_arc
        .lock()
        .map(|h| h.plugin_summaries())
        .unwrap_or_default();

    let mut lines = vec![format!("Registered MisePlugins ({}):", summaries.len())];
    for p in &summaries {
        lines.push(format!(
            "  - {} v{} [{} | {}] points=[{}]",
            p.plugin_id,
            p.version,
            p.runtime,
            p.state,
            p.extension_points.join(", ")
        ));
    }

    CmdResult::ok(
        "plugins list",
        json!({
            "count": summaries.len(),
            "plugins": summaries,
        }),
        lines,
    )
}

pub fn cmd_plugins_run(
    data_dir: &Path,
    plugin_selector: &str,
    source: Option<&Path>,
    out_file: Option<&Path>,
    tool_name: Option<&str>,
    input_json: Option<&str>,
) -> CmdResult {
    let (mut kernel, host_arc) = match open_cli_runtime(data_dir, false) {
        Ok(rt) => rt,
        Err(err) => return CmdResult::fail("plugins run", EXIT_ERROR, err.to_string(), json!({})),
    };

    let normalized_key = match plugin_selector {
        COOKLIKEHOC_IMPORTER_ID | COOKLIKEHOC_PLUGIN_ID => COOKLIKEHOC_PLUGIN_ID,
        "cookbook_tools" | "pantry_summary" => SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID,
        other => other,
    };

    let params: Value = match input_json {
        Some(raw) => match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(err) => {
                return CmdResult::fail(
                    "plugins run",
                    EXIT_VALIDATION_FAILED,
                    format!("invalid --input JSON: {err}"),
                    json!({}),
                );
            }
        },
        None => json!({}),
    };

    let host = match host_arc.lock() {
        Ok(g) => g,
        Err(_) => {
            return CmdResult::fail(
                "plugins run",
                EXIT_ERROR,
                "plugin host lock poisoned",
                json!({}),
            );
        }
    };

    let Some(pid) = host.find_plugin_by_key(normalized_key) else {
        return CmdResult::fail(
            "plugins run",
            EXIT_NOT_FOUND,
            format!("plugin `{plugin_selector}` not found"),
            json!({}),
        );
    };

    if normalized_key == COOKLIKEHOC_PLUGIN_ID {
        let Some(src) = source else {
            return CmdResult::fail(
                "plugins run",
                EXIT_VALIDATION_FAILED,
                "CookLikeHOC importer requires `--source <DIR>`",
                json!({}),
            );
        };
        let output = match host.run_importer(pid, src, &params) {
            Ok(o) => o,
            Err(err) => {
                return CmdResult::fail(
                    "plugins run",
                    EXIT_VALIDATION_FAILED,
                    err.to_string(),
                    json!({}),
                );
            }
        };
        let ImporterOutput::MiseBundleBytes(bytes) = output else {
            return CmdResult::fail(
                "plugins run",
                EXIT_ERROR,
                "unexpected importer output variant",
                json!({}),
            );
        };
        let check = mise_store::validate_mise_bundle_bytes(&bytes);
        if let Some(out) = out_file {
            if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(err) = fs::write(out, &bytes) {
                return CmdResult::fail("plugins run", EXIT_ERROR, err.to_string(), json!({}));
            }
        }
        return CmdResult::ok(
            "plugins run",
            json!({
                "plugin_id": normalized_key,
                "kind": "importer",
                "output_path": out_file.map(|p| p.display().to_string()),
                "byte_len": bytes.len(),
                "recipe_count": check.recipe_count,
                "collection_count": check.collection_count,
                "media_asset_count": check.media_asset_count,
                "valid": check.valid,
            }),
            vec![format!(
                "Ran `{normalized_key}`: packed {} recipes, {} collections, {} media assets ({} bytes)",
                check.recipe_count,
                check.collection_count,
                check.media_asset_count,
                bytes.len()
            )],
        );
    }

    let tool = tool_name.unwrap_or("pantry_summary");
    match host.invoke_tool(normalized_key, tool, &params, &mut kernel) {
        Ok(out) => CmdResult::ok(
            "plugins run",
            json!({
                "plugin_id": normalized_key,
                "kind": "tool",
                "tool": tool,
                "output": out,
            }),
            vec![format!(
                "Ran `{normalized_key}` tool `{tool}` successfully."
            )],
        ),
        Err(err) => CmdResult::fail("plugins run", EXIT_ERROR, err.to_string(), json!({})),
    }
}
