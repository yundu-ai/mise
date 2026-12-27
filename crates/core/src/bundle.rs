//! Portable `RecipeBundle` (`.mise`, UTI `com.mise.recipe-bundle`) manifest types (v1 & v2).

use serde::{Deserialize, Serialize};

use crate::{Collection, CookLog, MediaAsset, Recipe};

pub const BUNDLE_SCHEMA_VERSION_V1: u32 = 1;
pub const BUNDLE_SCHEMA_VERSION: u32 = 2;
pub const BUNDLE_EXTENSION: &str = "mise";
pub const BUNDLE_UTI: &str = "com.mise.recipe-bundle";

/// Optional descriptive metadata carried by a `.mise` v2 `RecipeBundle`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BundleMetadata {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
}

/// Versioned JSON manifest embedded at `manifest.json` inside a `.mise` ZIP archive.
///
/// Supports reading both `schema_version = 1` (legacy bundles without `collections` or
/// `bundle_meta`) and `schema_version = 2` (full contract validated by Draft 2020-12 JSON Schema).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeBundleManifest {
    pub schema_version: u32,
    pub exported_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_meta: Option<BundleMetadata>,
    #[serde(default)]
    pub collections: Vec<Collection>,
    pub recipes: Vec<Recipe>,
    #[serde(default)]
    pub cook_logs: Vec<CookLog>,
    #[serde(default)]
    pub media_assets: Vec<MediaAsset>,
}
