//! `doctor`, `schema export`, and `validate` commands.

use std::fs;
use std::path::Path;

use ironside_protocol::mcp::MCP_PROTOCOL_VERSION;
use mise_core::{
    BUNDLE_EXTENSION, BUNDLE_MANIFEST_V2_SCHEMA_ID, BUNDLE_MANIFEST_V2_SCHEMA_JSON,
    BUNDLE_SCHEMA_VERSION, ContractKind, RECIPE_CONTRACT_SCHEMA_ID, RECIPE_CONTRACT_SCHEMA_JSON,
    validate_contract_document, validate_embedded_meta_schemas,
};
use mise_store::validate_mise_bundle_bytes;
use serde_json::{Value, json};

use crate::{EXIT_ERROR, EXIT_NOT_FOUND, EXIT_VALIDATION_FAILED};

use super::CmdResult;

pub fn cmd_doctor(data_dir: &Path) -> CmdResult {
    let meta_ok = validate_embedded_meta_schemas().is_ok();
    let db_path = data_dir.join("mise.db");
    let data = json!({
        "binary": "mise-cli",
        "version": env!("CARGO_PKG_VERSION"),
        "bundle_extension": BUNDLE_EXTENSION,
        "bundle_schema_version": BUNDLE_SCHEMA_VERSION,
        "mcp_protocol_version": MCP_PROTOCOL_VERSION,
        "wasm_sandbox_enabled": true,
        "embedded_meta_schemas_valid": meta_ok,
        "schemas": [
            RECIPE_CONTRACT_SCHEMA_ID,
            BUNDLE_MANIFEST_V2_SCHEMA_ID
        ],
        "data_dir": data_dir.display().to_string(),
        "database_exists": db_path.exists(),
    });
    let lines = vec![
        format!(
            "mise-cli v{} (MCP {})",
            env!("CARGO_PKG_VERSION"),
            MCP_PROTOCOL_VERSION
        ),
        format!(
            "  meta-schemas: {}",
            if meta_ok {
                "valid (Draft 2020-12)"
            } else {
                "INVALID"
            }
        ),
        format!("  data-dir:     {}", data_dir.display()),
    ];
    if meta_ok {
        CmdResult::ok("doctor", data, lines)
    } else {
        CmdResult::fail(
            "doctor",
            EXIT_VALIDATION_FAILED,
            "embedded Draft 2020-12 meta-schema validation failed",
            data,
        )
    }
}

pub fn cmd_schema_export(out_dir: Option<&Path>) -> CmdResult {
    if let Err(err) = validate_embedded_meta_schemas() {
        return CmdResult::fail(
            "schema export",
            EXIT_VALIDATION_FAILED,
            err.to_string(),
            json!({}),
        );
    }

    if let Some(dir) = out_dir {
        if let Err(err) = fs::create_dir_all(dir) {
            return CmdResult::fail(
                "schema export",
                EXIT_ERROR,
                format!("failed to create `{}`: {err}", dir.display()),
                json!({}),
            );
        }
        let recipe_path = dir.join("recipe.schema.json");
        let bundle_path = dir.join("bundle-manifest.v2.schema.json");
        if let Err(err) = fs::write(&recipe_path, RECIPE_CONTRACT_SCHEMA_JSON) {
            return CmdResult::fail(
                "schema export",
                EXIT_ERROR,
                format!("failed to write `{}`: {err}", recipe_path.display()),
                json!({}),
            );
        }
        if let Err(err) = fs::write(&bundle_path, BUNDLE_MANIFEST_V2_SCHEMA_JSON) {
            return CmdResult::fail(
                "schema export",
                EXIT_ERROR,
                format!("failed to write `{}`: {err}", bundle_path.display()),
                json!({}),
            );
        }
        let data = json!({
            "output_dir": dir.display().to_string(),
            "files": [
                { "id": RECIPE_CONTRACT_SCHEMA_ID, "path": recipe_path.display().to_string() },
                { "id": BUNDLE_MANIFEST_V2_SCHEMA_ID, "path": bundle_path.display().to_string() }
            ]
        });
        let lines = vec![
            format!("Exported Draft 2020-12 schemas to {}:", dir.display()),
            format!("  - {}", recipe_path.display()),
            format!("  - {}", bundle_path.display()),
        ];
        return CmdResult::ok("schema export", data, lines);
    }

    let recipe_val: Value =
        serde_json::from_str(RECIPE_CONTRACT_SCHEMA_JSON).unwrap_or(Value::Null);
    let bundle_val: Value =
        serde_json::from_str(BUNDLE_MANIFEST_V2_SCHEMA_JSON).unwrap_or(Value::Null);
    let data = json!({
        "schemas": {
            "recipe.schema.json": recipe_val,
            "bundle-manifest.v2.schema.json": bundle_val
        }
    });
    CmdResult::ok(
        "schema export",
        data,
        vec![
            format!("recipe.schema.json ({RECIPE_CONTRACT_SCHEMA_ID})"),
            format!("bundle-manifest.v2.schema.json ({BUNDLE_MANIFEST_V2_SCHEMA_ID})"),
        ],
    )
}

pub fn cmd_validate(path: &Path, kind_arg: &str) -> CmdResult {
    if !path.exists() {
        return CmdResult::fail(
            "validate",
            EXIT_NOT_FOUND,
            format!("path `{}` does not exist", path.display()),
            json!({ "path": path.display().to_string() }),
        );
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let is_archive = kind_arg == "bundle" && ext == BUNDLE_EXTENSION
        || (kind_arg == "auto" && (ext == BUNDLE_EXTENSION || ext == "zip"));

    if is_archive {
        let bytes = match fs::read(path) {
            Ok(b) => b,
            Err(err) => {
                return CmdResult::fail(
                    "validate",
                    EXIT_ERROR,
                    format!("failed to read `{}`: {err}", path.display()),
                    json!({}),
                );
            }
        };
        let report = validate_mise_bundle_bytes(&bytes);
        let data = json!({
            "path": path.display().to_string(),
            "target_kind": "mise_bundle_archive",
            "validation": report,
        });
        if report.valid {
            return CmdResult::ok(
                "validate",
                data,
                vec![format!(
                    "VALID .mise v{} archive: {} recipes, {} collections, {} media assets",
                    report.schema_version.unwrap_or(0),
                    report.recipe_count,
                    report.collection_count,
                    report.media_asset_count
                )],
            );
        }
        return CmdResult::fail(
            "validate",
            EXIT_VALIDATION_FAILED,
            format!(
                ".mise bundle validation failed ({} error(s)): {}",
                report.errors.len(),
                report.errors.join("; ")
            ),
            data,
        );
    }

    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => {
            return CmdResult::fail(
                "validate",
                EXIT_ERROR,
                format!("failed to read JSON file `{}`: {err}", path.display()),
                json!({}),
            );
        }
    };
    let doc: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(err) => {
            return CmdResult::fail(
                "validate",
                EXIT_VALIDATION_FAILED,
                format!("invalid JSON syntax: {err}"),
                json!({ "path": path.display().to_string(), "valid": false }),
            );
        }
    };

    let explicit = match kind_arg {
        "recipe" => Some(ContractKind::SchemaOrgRecipe),
        "bundle" | "manifest" => Some(ContractKind::BundleManifestV2),
        _ => None,
    };
    let report = validate_contract_document(&doc, explicit);
    let data = json!({
        "path": path.display().to_string(),
        "target_kind": "json_document",
        "validation": report,
    });
    if report.valid {
        CmdResult::ok(
            "validate",
            data,
            vec![format!(
                "VALID {:?} document against {}",
                report.kind, report.schema_id
            )],
        )
    } else {
        let summary = report
            .errors
            .iter()
            .map(|e| format!("{}: {}", e.instance_path, e.message))
            .collect::<Vec<_>>()
            .join("; ");
        CmdResult::fail(
            "validate",
            EXIT_VALIDATION_FAILED,
            format!(
                "contract validation failed ({} error(s)): {summary}",
                report.errors.len()
            ),
            data,
        )
    }
}
