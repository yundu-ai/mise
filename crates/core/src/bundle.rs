//! Portable `RecipeBundle` (`.mise`, UTI `com.mise.recipe-bundle`) manifest types.

use serde::{Deserialize, Serialize};

use crate::{CookLog, MediaAsset, Recipe};

pub const BUNDLE_SCHEMA_VERSION: u32 = 1;
pub const BUNDLE_EXTENSION: &str = "mise";
pub const BUNDLE_UTI: &str = "com.mise.recipe-bundle";

/// Versioned JSON manifest embedded at `manifest.json` inside a `.mise` ZIP archive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeBundleManifest {
    pub schema_version: u32,
    pub exported_at_ms: i64,
    pub recipes: Vec<Recipe>,
    #[serde(default)]
    pub cook_logs: Vec<CookLog>,
    #[serde(default)]
    pub media_assets: Vec<MediaAsset>,
}
