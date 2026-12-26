//! Independent append-only `CookLog` entity attached to a `Recipe`.

use serde::{Deserialize, Serialize};

use crate::{CookLogId, MediaId, MiseError, RecipeId};

/// A single real-world cooking retrospective attached to a `Recipe`.
/// Creating or deleting a `CookLog` never mutates the parent `Recipe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CookLog {
    pub id: CookLogId,
    pub recipe_id: RecipeId,
    pub cooked_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub media_ids: Vec<MediaId>,
}

impl CookLog {
    pub fn new(
        recipe_id: RecipeId,
        cooked_at_ms: i64,
        rating: Option<u8>,
        notes: impl Into<String>,
        media_ids: Vec<MediaId>,
    ) -> Result<Self, MiseError> {
        if let Some(r) = rating {
            if !(1..=5).contains(&r) {
                return Err(MiseError::InvalidInput(
                    "cook log rating must be between 1 and 5".into(),
                ));
            }
        }
        Ok(Self {
            id: CookLogId::new(),
            recipe_id,
            cooked_at_ms,
            rating,
            notes: notes.into().trim().to_string(),
            media_ids,
        })
    }
}
