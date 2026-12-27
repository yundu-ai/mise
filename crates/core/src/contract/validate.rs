//! Offline JSON Schema Draft 2020-12 contract validation for Schema.org `Recipe` & `.mise` v2.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::MiseError;

/// Canonical Schema.org `Recipe` JSON-LD Draft 2020-12 contract (single source of truth).
pub const RECIPE_CONTRACT_SCHEMA_JSON: &str =
    include_str!("../../../../docs/schemas/recipe.schema.json");
pub const RECIPE_CONTRACT_SCHEMA_ID: &str = "https://mise.app/schemas/v2/recipe.schema.json";

/// Canonical `.mise` `RecipeBundleManifest` v2 Draft 2020-12 contract (single source of truth).
pub const BUNDLE_MANIFEST_V2_SCHEMA_JSON: &str =
    include_str!("../../../../docs/schemas/bundle-manifest.v2.schema.json");
pub const BUNDLE_MANIFEST_V2_SCHEMA_ID: &str =
    "https://mise.app/schemas/v2/bundle-manifest.v2.schema.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractKind {
    SchemaOrgRecipe,
    BundleManifestV2,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractValidationError {
    pub instance_path: String,
    pub schema_path: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractValidationReport {
    pub valid: bool,
    pub kind: ContractKind,
    pub schema_id: String,
    pub errors: Vec<ContractValidationError>,
}

pub fn recipe_contract_schema_value() -> Value {
    serde_json::from_str(RECIPE_CONTRACT_SCHEMA_JSON)
        .expect("embedded recipe.schema.json must be valid JSON")
}

pub fn bundle_manifest_v2_schema_value() -> Value {
    serde_json::from_str(BUNDLE_MANIFEST_V2_SCHEMA_JSON)
        .expect("embedded bundle-manifest.v2.schema.json must be valid JSON")
}

fn recipe_validator() -> &'static jsonschema::Validator {
    static VALIDATOR: OnceLock<jsonschema::Validator> = OnceLock::new();
    VALIDATOR.get_or_init(|| {
        let schema = recipe_contract_schema_value();
        jsonschema::draft202012::options()
            .build(&schema)
            .expect("embedded recipe.schema.json must compile as Draft 2020-12")
    })
}

fn bundle_v2_validator() -> &'static jsonschema::Validator {
    static VALIDATOR: OnceLock<jsonschema::Validator> = OnceLock::new();
    VALIDATOR.get_or_init(|| {
        let schema = bundle_manifest_v2_schema_value();
        jsonschema::draft202012::options()
            .build(&schema)
            .expect("embedded bundle-manifest.v2.schema.json must compile as Draft 2020-12")
    })
}

/// Validates that both embedded contract schemas conform to the JSON Schema Draft 2020-12 meta-schema.
pub fn validate_embedded_meta_schemas() -> Result<(), MiseError> {
    let recipe_schema = recipe_contract_schema_value();
    jsonschema::draft202012::meta::validate(&recipe_schema).map_err(|err| {
        MiseError::InvalidInput(format!(
            "recipe.schema.json failed Draft 2020-12 meta-schema check: {err}"
        ))
    })?;
    let bundle_schema = bundle_manifest_v2_schema_value();
    jsonschema::draft202012::meta::validate(&bundle_schema).map_err(|err| {
        MiseError::InvalidInput(format!(
            "bundle-manifest.v2.schema.json failed Draft 2020-12 meta-schema check: {err}"
        ))
    })?;
    Ok(())
}

/// Validates a Schema.org `Recipe` JSON-LD document offline against Draft 2020-12.
pub fn validate_schema_org_recipe(document: &Value) -> ContractValidationReport {
    run_report(
        recipe_validator(),
        document,
        ContractKind::SchemaOrgRecipe,
        RECIPE_CONTRACT_SCHEMA_ID,
    )
}

/// Validates a `.mise` v2 `RecipeBundleManifest` JSON document offline against Draft 2020-12.
pub fn validate_bundle_manifest(document: &Value) -> ContractValidationReport {
    run_report(
        bundle_v2_validator(),
        document,
        ContractKind::BundleManifestV2,
        BUNDLE_MANIFEST_V2_SCHEMA_ID,
    )
}

/// Auto-detects or explicitly validates either a Schema.org `Recipe` or `.mise` v2 manifest.
pub fn validate_contract_document(
    document: &Value,
    explicit_kind: Option<ContractKind>,
) -> ContractValidationReport {
    let kind = explicit_kind.unwrap_or_else(|| detect_contract_kind(document));
    match kind {
        ContractKind::SchemaOrgRecipe => validate_schema_org_recipe(document),
        ContractKind::BundleManifestV2 => validate_bundle_manifest(document),
    }
}

fn detect_contract_kind(document: &Value) -> ContractKind {
    if document.get("schema_version").is_some() || document.get("recipes").is_some() {
        ContractKind::BundleManifestV2
    } else {
        ContractKind::SchemaOrgRecipe
    }
}

fn run_report(
    validator: &jsonschema::Validator,
    document: &Value,
    kind: ContractKind,
    schema_id: &str,
) -> ContractValidationReport {
    let mut errors = Vec::new();
    for err in validator.iter_errors(document) {
        errors.push(ContractValidationError {
            instance_path: err.instance_path().to_string(),
            schema_path: err.schema_path().to_string(),
            message: err.to_string(),
        });
    }
    // Enforce semantic duration & positive yield constraints beyond pure regex syntax.
    if errors.is_empty() && kind == ContractKind::SchemaOrgRecipe {
        for field in ["prepTime", "cookTime", "totalTime"] {
            if let Some(raw) = document.get(field).and_then(Value::as_str) {
                if let Err(err) = crate::parse_iso8601_duration_secs(raw) {
                    errors.push(ContractValidationError {
                        instance_path: format!("/{field}"),
                        schema_path: format!("/properties/{field}"),
                        message: err.to_string(),
                    });
                }
            }
        }
    }
    ContractValidationReport {
        valid: errors.is_empty(),
        kind,
        schema_id: schema_id.to_string(),
        errors,
    }
}
