//! Pure domain models, authoritative contracts, scaling, fractional ordering, and sync primitives.

pub mod bundle;
pub mod capabilities;
pub mod collection;
pub mod contract;
pub mod cook_log;
pub mod cooking;
pub mod draft;
pub mod duration;
pub mod entitlement;
#[cfg(test)]
mod entitlement_tests;
pub mod error;
pub mod ext;
pub mod id;
pub mod inbox;
pub mod ingredient;
pub mod meal_plan;
pub mod media;
pub mod nutrition;
pub mod order;
pub mod profile;
pub mod recipe;
#[cfg(test)]
mod recipe_tests;
pub mod shopping;
pub mod step;
pub mod sync;

pub use bundle::{
    BUNDLE_EXTENSION, BUNDLE_SCHEMA_VERSION, BUNDLE_SCHEMA_VERSION_V1, BUNDLE_UTI, BundleMetadata,
    RecipeBundleManifest,
};
pub use capabilities::{NoopPlatformBridge, PlatformCapabilities, ScheduledNotification};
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
pub use draft::{DraftReadiness, DraftStatus, RecipeDraft};
pub use duration::{format_iso8601_duration_secs, parse_iso8601_duration_secs};
pub use entitlement::{
    AdScreenContext, EntitlementTier, NativeAdCard, NativeAdPlacement, NativeAdPolicy,
};
pub use error::MiseError;
pub use ext::{
    ActiveUiSlotContribution, ButtonEmphasis, ExtensionDispatchOutcome, ExtensionHostPort,
    ExtensionPluginHandle, KernelActionDispatcher, NativeIslandHint, NoopExtensionHost, UiNode,
    UiSlotContribution, UiSlotId,
};
pub use id::{
    CollectionId, CookLogId, CookSessionId, CookStepId, CookingTimerId, IngredientLineId,
    MealPlanEntryId, MediaId, RecipeDraftId, RecipeId, RecipeInboxItemId, ShoppingListItemId,
};
pub use inbox::{
    AiProvider, AiProviderConfig, DeterministicMockAiProvider, InboxSourceKind, InboxStatus,
    RecipeInboxItem, extract_json_ld_recipe_from_html,
};
pub use ingredient::{
    IngredientLine, ScaledIngredientLine, format_natural_ingredient_line,
    parse_natural_ingredient_line, scale_ingredients,
};
pub use meal_plan::{MealPlanEntry, MealSlot, validate_iso_date};
pub use media::{MAX_MEDIA_LONG_EDGE, MediaAsset};
pub use nutrition::NutritionProfile;
pub use order::position_between;
pub use profile::{CookingRole, KITCHEN_PROFILE_ENTITY_ID, KitchenProfile};
pub use recipe::{Recipe, RecipeOrigin, RecipeSummary, Visibility};
pub use shopping::{
    AisleCategory, PantryStaple, PurchaseAliasSuggestion, ShoppingAmountEntry, ShoppingListItem,
    build_shopping_list, build_shopping_list_with_aliases, format_shopping_list_text,
    normalize_ingredient_key, procurement_base_name, shopping_list_reminder_items,
    suggest_purchase_alias, suggested_purchase_name,
};
pub use step::CookStep;
pub use sync::{
    DEFAULT_QR_TTL_MS, DeviceSyncPhase, DeviceSyncReport, HlcClock, HlcTimestamp,
    InMemorySyncTransport, QR_SYNC_PROTOCOL_VERSION, QR_SYNC_URI_PREFIX, QrSyncPayload, SyncBatch,
    SyncEntityKind, SyncFieldOp, SyncTransport,
};
