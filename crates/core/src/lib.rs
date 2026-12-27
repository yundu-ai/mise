//! Pure domain models, authoritative contracts, scaling, fractional ordering, and sync primitives.

pub mod bundle;
pub mod collection;
pub mod contract;
pub mod cook_log;
pub mod cooking;
pub mod draft;
pub mod duration;
pub mod error;
pub mod id;
pub mod ingredient;
pub mod media;
pub mod nutrition;
pub mod order;
pub mod recipe;
#[cfg(test)]
mod recipe_tests;
pub mod step;
pub mod sync;

pub use bundle::{
    BUNDLE_EXTENSION, BUNDLE_SCHEMA_VERSION, BUNDLE_SCHEMA_VERSION_V1, BUNDLE_UTI, BundleMetadata,
    RecipeBundleManifest,
};
pub use collection::Collection;
pub use contract::{
    BUNDLE_MANIFEST_V2_SCHEMA_ID, BUNDLE_MANIFEST_V2_SCHEMA_JSON, ContractKind,
    ContractValidationError, ContractValidationReport, RECIPE_CONTRACT_SCHEMA_ID,
    RECIPE_CONTRACT_SCHEMA_JSON, SchemaOrgImportResult, bundle_manifest_v2_schema_value,
    recipe_contract_schema_value, recipe_to_schema_org, schema_org_to_recipe,
    validate_bundle_manifest, validate_contract_document, validate_embedded_meta_schemas,
    validate_schema_org_recipe,
};
pub use cook_log::CookLog;
pub use cooking::{CookSession, CookingTimer, TimerStatus};
pub use draft::{DraftStatus, RecipeDraft};
pub use duration::{format_iso8601_duration_secs, parse_iso8601_duration_secs};
pub use error::MiseError;
pub use id::{
    CollectionId, CookLogId, CookSessionId, CookStepId, CookingTimerId, IngredientLineId, MediaId,
    RecipeDraftId, RecipeId,
};
pub use ingredient::{IngredientLine, ScaledIngredientLine, scale_ingredients};
pub use media::{MAX_MEDIA_LONG_EDGE, MediaAsset};
pub use nutrition::NutritionProfile;
pub use order::position_between;
pub use recipe::{Recipe, RecipeOrigin, RecipeSummary, Visibility};
pub use step::CookStep;
pub use sync::{
    HlcClock, HlcTimestamp, InMemorySyncTransport, SyncBatch, SyncEntityKind, SyncFieldOp,
    SyncTransport,
};
