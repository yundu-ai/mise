//! Pure domain models, value objects, scaling, fractional ordering, and sync primitives for Mise.

pub mod bundle;
pub mod collection;
pub mod cook_log;
pub mod cooking;
pub mod draft;
pub mod error;
pub mod id;
pub mod ingredient;
pub mod media;
pub mod order;
pub mod recipe;
#[cfg(test)]
mod recipe_tests;
pub mod step;
pub mod sync;

pub use bundle::{BUNDLE_EXTENSION, BUNDLE_SCHEMA_VERSION, BUNDLE_UTI, RecipeBundleManifest};
pub use collection::Collection;
pub use cook_log::CookLog;
pub use cooking::{CookSession, CookingTimer, TimerStatus};
pub use draft::{DraftStatus, RecipeDraft};
pub use error::MiseError;
pub use id::{
    CollectionId, CookLogId, CookSessionId, CookStepId, CookingTimerId, IngredientLineId, MediaId,
    RecipeDraftId, RecipeId,
};
pub use ingredient::{IngredientLine, ScaledIngredientLine, scale_ingredients};
pub use media::{MAX_MEDIA_LONG_EDGE, MediaAsset};
pub use order::position_between;
pub use recipe::{Recipe, RecipeOrigin, RecipeSummary, Visibility};
pub use step::CookStep;
pub use sync::{
    HlcClock, HlcTimestamp, InMemorySyncTransport, SyncBatch, SyncEntityKind, SyncFieldOp,
    SyncTransport,
};
