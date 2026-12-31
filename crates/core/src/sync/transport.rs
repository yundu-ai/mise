//! Platform-agnostic `SyncTransport` trait and in-memory mock transport for multi-device tests.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::sync::HlcTimestamp;
use crate::{MediaAsset, MediaId, MiseError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncEntityKind {
    Recipe,
    IngredientLine,
    CookStep,
    Collection,
    CookLog,
    KitchenProfile,
    MealPlanEntry,
    ShoppingListItem,
    ShoppingRange,
    PantryStaple,
}

impl SyncEntityKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Recipe => "recipe",
            Self::IngredientLine => "ingredient_line",
            Self::CookStep => "cook_step",
            Self::Collection => "collection",
            Self::CookLog => "cook_log",
            Self::KitchenProfile => "kitchen_profile",
            Self::MealPlanEntry => "meal_plan_entry",
            Self::ShoppingListItem => "shopping_list_item",
            Self::ShoppingRange => "shopping_range",
            Self::PantryStaple => "pantry_staple",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, MiseError> {
        match raw {
            "recipe" => Ok(Self::Recipe),
            "ingredient_line" => Ok(Self::IngredientLine),
            "cook_step" => Ok(Self::CookStep),
            "collection" => Ok(Self::Collection),
            "cook_log" => Ok(Self::CookLog),
            "kitchen_profile" => Ok(Self::KitchenProfile),
            "meal_plan_entry" => Ok(Self::MealPlanEntry),
            "shopping_list_item" => Ok(Self::ShoppingListItem),
            "shopping_range" => Ok(Self::ShoppingRange),
            "pantry_staple" => Ok(Self::PantryStaple),
            other => Err(MiseError::InvalidInput(format!(
                "unknown sync entity kind `{other}`"
            ))),
        }
    }
}

/// Atomic field-level or UUID-keyed list-item sync operation (ADR-0004).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFieldOp {
    pub entity_kind: SyncEntityKind,
    pub entity_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Field name (e.g. `"title"`, `"base_servings"`, `"item"`, `"deleted"`, `"append"`).
    pub field: String,
    pub value_json: String,
    pub hlc: HlcTimestamp,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncBatch {
    pub ops: Vec<SyncFieldOp>,
    pub next_cursor: u64,
}

/// Platform-agnostic sync boundary (ADR-0001).
/// Apple platforms implement this via a thin Swift CloudKit Private DB adapter;
/// non-Apple platforms can plug in WebDAV or self-hosted sync without changing Rust core logic.
pub trait SyncTransport {
    fn push_deltas(&mut self, ops: &[SyncFieldOp]) -> Result<(), MiseError>;
    fn pull_deltas(&self, since_cursor: u64) -> Result<SyncBatch, MiseError>;
    fn upload_media(&mut self, asset: &MediaAsset, bytes: &[u8]) -> Result<(), MiseError>;
    fn download_media(&self, media_id: &MediaId) -> Result<Option<Vec<u8>>, MiseError>;
}

/// Deterministic in-memory `SyncTransport` simulating a shared cloud relay (e.g. CloudKit Private DB).
#[derive(Debug, Default)]
pub struct InMemorySyncTransport {
    log: Vec<SyncFieldOp>,
    media_blobs: BTreeMap<MediaId, Vec<u8>>,
}

impl InMemorySyncTransport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn delta_count(&self) -> usize {
        self.log.len()
    }

    pub fn media_count(&self) -> usize {
        self.media_blobs.len()
    }
}

impl SyncTransport for InMemorySyncTransport {
    fn push_deltas(&mut self, ops: &[SyncFieldOp]) -> Result<(), MiseError> {
        self.log.extend(ops.iter().cloned());
        Ok(())
    }

    fn pull_deltas(&self, since_cursor: u64) -> Result<SyncBatch, MiseError> {
        let start = (since_cursor as usize).min(self.log.len());
        Ok(SyncBatch {
            ops: self.log[start..].to_vec(),
            next_cursor: self.log.len() as u64,
        })
    }

    fn upload_media(&mut self, asset: &MediaAsset, bytes: &[u8]) -> Result<(), MiseError> {
        self.media_blobs.insert(asset.id.clone(), bytes.to_vec());
        Ok(())
    }

    fn download_media(&self, media_id: &MediaId) -> Result<Option<Vec<u8>>, MiseError> {
        Ok(self.media_blobs.get(media_id).cloned())
    }
}
