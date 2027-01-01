//! `pack`, `import`, and `export` commands for `.mise` v2 `RecipeBundle`, Schema.org JSON-LD and Markdown.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use mise_core::{
    BUNDLE_EXTENSION, BUNDLE_SCHEMA_VERSION, BundleMetadata, Collection, RecipeBundleManifest,
    RecipeId, recipe_to_schema_org, schema_org_to_recipe,
};
use mise_plugins::{COOKLIKEHOC_IMPORTER_ID, pack_cooklikehoc_directory};
use mise_store::{
    export_mise_bundle_with_meta, import_mise_bundle, pack_manifest_to_zip,
    validate_mise_bundle_bytes,
};
use serde_json::{Value, json};

use crate::{EXIT_ERROR, EXIT_NOT_FOUND, EXIT_VALIDATION_FAILED, open_cli_runtime};

use super::CmdResult;

pub fn cmd_pack(
    source_dir: &Path,
    out_file: &Path,
    plugin: &str,
    bundle_name: Option<&str>,
    author: Option<&str>,
    license: Option<&str>,
) -> CmdResult {
    if !source_dir.exists() {
        return CmdResult::fail(
            "pack",
            EXIT_NOT_FOUND,
            format!("source path `{}` does not exist", source_dir.display()),
            json!({}),
        );
    }

    let now_ms = 1_735_000_000_000_i64;
    let use_cooklikehoc = plugin == COOKLIKEHOC_IMPORTER_ID
        || (plugin == "auto" && looks_like_cooklikehoc(source_dir));

    let bytes = if use_cooklikehoc {
        match pack_cooklikehoc_directory(source_dir, now_ms) {
            Ok((b, _stats)) => b,
            Err(err) => {
                return CmdResult::fail("pack", EXIT_VALIDATION_FAILED, err.to_string(), json!({}));
            }
        }
    } else {
        match pack_schema_org_directory(source_dir, bundle_name, author, license, now_ms) {
            Ok(b) => b,
            Err(err) => {
                return CmdResult::fail("pack", EXIT_VALIDATION_FAILED, err, json!({}));
            }
        }
    };

    let check = validate_mise_bundle_bytes(&bytes);
    if !check.valid {
        return CmdResult::fail(
            "pack",
            EXIT_VALIDATION_FAILED,
            format!(
                "packed bundle failed validation: {}",
                check.errors.join("; ")
            ),
            json!({ "validation": check }),
        );
    }

    if let Some(parent) = out_file.parent().filter(|p| !p.as_os_str().is_empty()) {
        if let Err(err) = fs::create_dir_all(parent) {
            return CmdResult::fail("pack", EXIT_ERROR, err.to_string(), json!({}));
        }
    }
    if let Err(err) = fs::write(out_file, &bytes) {
        return CmdResult::fail(
            "pack",
            EXIT_ERROR,
            format!("failed to write `{}`: {err}", out_file.display()),
            json!({}),
        );
    }

    let data = json!({
        "output_path": out_file.display().to_string(),
        "plugin": if use_cooklikehoc { COOKLIKEHOC_IMPORTER_ID } else { "schema_org_dir" },
        "byte_len": bytes.len(),
        "recipe_count": check.recipe_count,
        "collection_count": check.collection_count,
        "media_asset_count": check.media_asset_count,
        "valid": check.valid,
    });
    CmdResult::ok(
        "pack",
        data,
        vec![format!(
            "Packed {} ({} bytes: {} recipes, {} collections, {} media assets)",
            out_file.display(),
            bytes.len(),
            check.recipe_count,
            check.collection_count,
            check.media_asset_count
        )],
    )
}

pub fn cmd_import(data_dir: &Path, input_path: &Path, source_label: Option<&str>) -> CmdResult {
    if !input_path.exists() {
        return CmdResult::fail(
            "import",
            EXIT_NOT_FOUND,
            format!("input path `{}` does not exist", input_path.display()),
            json!({}),
        );
    }

    let (mut kernel, _host) = match open_cli_runtime(data_dir, false) {
        Ok(rt) => rt,
        Err(err) => return CmdResult::fail("import", EXIT_ERROR, err.to_string(), json!({})),
    };

    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let label = source_label.map(ToOwned::to_owned).unwrap_or_else(|| {
        input_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    });

    if ext == BUNDLE_EXTENSION || ext == "zip" {
        let bytes = match fs::read(input_path) {
            Ok(b) => b,
            Err(err) => return CmdResult::fail("import", EXIT_ERROR, err.to_string(), json!({})),
        };
        let app = kernel.app();
        match import_mise_bundle(app.store(), app.media(), &bytes, &label, 1_735_000_000_100) {
            Ok(report) => {
                let data = json!({
                    "format": "mise_bundle",
                    "source_label": label,
                    "imported_count": report.imported_recipe_ids.len(),
                    "updated_count": report.updated_recipe_ids.len(),
                    "skipped_count": report.skipped_recipe_ids.len(),
                    "conflict_draft_count": report.conflict_drafts.len(),
                    "report": report,
                });
                CmdResult::ok(
                    "import",
                    data,
                    vec![format!(
                        "Imported {}: +{} new, {} updated, {} skipped, {} conflict drafts",
                        input_path.display(),
                        report.imported_recipe_ids.len(),
                        report.updated_recipe_ids.len(),
                        report.skipped_recipe_ids.len(),
                        report.conflict_drafts.len(),
                    )],
                )
            }
            Err(err) => {
                CmdResult::fail("import", EXIT_VALIDATION_FAILED, err.to_string(), json!({}))
            }
        }
    } else {
        let raw = match fs::read_to_string(input_path) {
            Ok(s) => s,
            Err(err) => return CmdResult::fail("import", EXIT_ERROR, err.to_string(), json!({})),
        };
        let doc: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(err) => {
                return CmdResult::fail(
                    "import",
                    EXIT_VALIDATION_FAILED,
                    format!("invalid JSON: {err}"),
                    json!({}),
                );
            }
        };
        let req = ActionRequest::new(
            Actor::human("mise-cli"),
            "mise.import_schema_org",
            json!({ "document": doc, "source_label": label }),
        );
        match kernel.dispatch(req) {
            Ok(DispatchOutcome::Applied(out)) => CmdResult::ok(
                "import",
                json!({ "format": "schema_org", "result": out.output }),
                vec![format!(
                    "Imported Schema.org recipe ({})",
                    out.output["outcome"].as_str().unwrap_or("ok")
                )],
            ),
            Ok(other) => CmdResult::fail("import", EXIT_ERROR, format!("{other:?}"), json!({})),
            Err(err) => {
                CmdResult::fail("import", EXIT_VALIDATION_FAILED, err.to_string(), json!({}))
            }
        }
    }
}

pub fn cmd_export(
    data_dir: &Path,
    out_path: &Path,
    format: &str,
    recipe_id: Option<&str>,
    include_cook_logs: bool,
) -> CmdResult {
    let format = match format {
        "bundle" | "mise" => "bundle",
        "markdown" | "md" => "markdown",
        "schema-org" | "schema_org" | "json" | "jsonld" => "schema-org",
        _ => {
            return CmdResult::fail(
                "export",
                EXIT_VALIDATION_FAILED,
                format!("Unknown format {format:?}. Choose bundle, markdown or schema-org."),
                json!({}),
            );
        }
    };
    let (kernel, _host) = match open_cli_runtime(data_dir, false) {
        Ok(rt) => rt,
        Err(err) => return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({})),
    };
    let store = kernel.app().store();
    let media = kernel.app().media();

    let recipes = match recipe_id {
        Some(raw) => {
            let id = match RecipeId::parse(raw) {
                Ok(i) => i,
                Err(err) => {
                    return CmdResult::fail(
                        "export",
                        EXIT_VALIDATION_FAILED,
                        err.to_string(),
                        json!({}),
                    );
                }
            };
            match store.get_recipe(id) {
                Ok(Some(r)) => vec![r],
                Ok(None) => {
                    return CmdResult::fail(
                        "export",
                        EXIT_NOT_FOUND,
                        format!("recipe `{raw}` not found"),
                        json!({}),
                    );
                }
                Err(err) => {
                    return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({}));
                }
            }
        }
        None => match store.search_recipes(&Default::default()) {
            Ok(list) => list,
            Err(err) => return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({})),
        },
    };

    if let Some(parent) = out_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        if let Err(err) = fs::create_dir_all(parent) {
            return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({}));
        }
    }

    if format != "bundle" {
        let (name, label, text) = if format == "markdown" {
            let mut text = String::new();
            for recipe in &recipes {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&mise_store::export_recipe_markdown(recipe));
            }
            ("markdown", "Markdown", text)
        } else {
            let collections = store.list_collections().unwrap_or_default();
            let payload = if recipes.len() == 1 {
                recipe_to_schema_org(&recipes[0], &collections, &[])
            } else {
                Value::Array(
                    recipes
                        .iter()
                        .map(|r| recipe_to_schema_org(r, &collections, &[]))
                        .collect(),
                )
            };
            let text = serde_json::to_string_pretty(&payload).unwrap_or_default();
            ("schema_org", "Schema.org JSON-LD", text)
        };
        if let Err(err) = fs::write(out_path, &text) {
            return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({}));
        }
        return CmdResult::ok(
            "export",
            json!({
                "format": name,
                "output_path": out_path.display().to_string(),
                "recipe_count": recipes.len(),
                "byte_len": text.len(),
            }),
            vec![format!(
                "Exported {} recipe(s) as {label} to {}",
                recipes.len(),
                out_path.display()
            )],
        );
    }

    let ids: Vec<RecipeId> = recipes.iter().map(|r| r.id).collect();
    let bytes = match export_mise_bundle_with_meta(
        store,
        media,
        &ids,
        include_cook_logs,
        Some(BundleMetadata {
            name: "Mise Exported Cookbook".into(),
            version: Some("2.0.0".into()),
            author: Some("mise-cli".into()),
            license: None,
            description: None,
            source_url: None,
        }),
        1_735_000_000_200,
    ) {
        Ok(b) => b,
        Err(err) => return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({})),
    };
    if let Err(err) = fs::write(out_path, &bytes) {
        return CmdResult::fail("export", EXIT_ERROR, err.to_string(), json!({}));
    }
    CmdResult::ok(
        "export",
        json!({
            "format": "mise_bundle",
            "output_path": out_path.display().to_string(),
            "recipe_count": ids.len(),
            "byte_len": bytes.len(),
        }),
        vec![format!(
            "Exported {} recipe(s) to {} ({} bytes)",
            ids.len(),
            out_path.display(),
            bytes.len()
        )],
    )
}

fn looks_like_cooklikehoc(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|e| {
        let p = e.path();
        if !p.is_dir() {
            return false;
        }
        let name = e.file_name().to_string_lossy().to_string();
        mise_plugins::COOKLIKEHOC_CATEGORIES.contains(&name.as_str())
    })
}

fn pack_schema_org_directory(
    source: &Path,
    bundle_name: Option<&str>,
    author: Option<&str>,
    license: Option<&str>,
    now_ms: i64,
) -> Result<Vec<u8>, String> {
    let mut json_files = Vec::new();
    if source.is_file() {
        json_files.push(source.to_path_buf());
    } else {
        let mut entries: Vec<_> = fs::read_dir(source)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("json"))
            .collect();
        entries.sort();
        json_files.extend(entries);
    }

    if json_files.is_empty() {
        return Err(format!(
            "no Schema.org .json recipe files found in `{}`",
            source.display()
        ));
    }

    let mut collections_by_name: BTreeMap<String, Collection> = BTreeMap::new();
    let mut recipes = Vec::new();

    for file in json_files {
        let raw = fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let doc: Value = serde_json::from_str(&raw)
            .map_err(|e| format!("invalid JSON in `{}`: {e}", file.display()))?;
        let mut parsed = schema_org_to_recipe(&doc, "schema_org_pack", now_ms)
            .map_err(|e| format!("`{}`: {e}", file.display()))?;
        for cname in parsed.collection_names {
            let col = collections_by_name
                .entry(cname.clone())
                .or_insert_with(|| Collection::new(&cname, now_ms).expect("non-empty col"));
            if !parsed.recipe.collection_ids.contains(&col.id) {
                parsed.recipe.collection_ids.push(col.id);
            }
        }
        recipes.push(parsed.recipe);
    }

    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: now_ms,
        bundle_meta: Some(BundleMetadata {
            name: bundle_name.unwrap_or("Custom Recipe Bundle").to_string(),
            version: Some("1.0.0".into()),
            author: author.map(ToOwned::to_owned),
            license: license.map(ToOwned::to_owned),
            description: None,
            source_url: None,
        }),
        collections: collections_by_name.into_values().collect(),
        recipes,
        cook_logs: Vec::new(),
        media_assets: Vec::new(),
    };
    pack_manifest_to_zip(&manifest, &BTreeMap::new()).map_err(|e| e.to_string())
}
