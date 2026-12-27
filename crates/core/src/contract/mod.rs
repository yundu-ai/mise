//! Authoritative Schema.org `Recipe` (JSON-LD) & `.mise` `RecipeBundle` v2 JSON Schema contracts.

mod ingredients;
mod schema_org;
#[cfg(test)]
mod tests;
mod validate;

pub use schema_org::{SchemaOrgImportResult, recipe_to_schema_org, schema_org_to_recipe};
pub use validate::{
    BUNDLE_MANIFEST_V2_SCHEMA_ID, BUNDLE_MANIFEST_V2_SCHEMA_JSON, ContractKind,
    ContractValidationError, ContractValidationReport, RECIPE_CONTRACT_SCHEMA_ID,
    RECIPE_CONTRACT_SCHEMA_JSON, bundle_manifest_v2_schema_value, recipe_contract_schema_value,
    validate_bundle_manifest, validate_contract_document, validate_embedded_meta_schemas,
    validate_schema_org_recipe,
};
