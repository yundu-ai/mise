//! `RecipeDraft` staging model for approval-gated AI / Agent proposals (ADR-0003).

use serde::{Deserialize, Serialize};

use crate::{Recipe, RecipeDraftId, RecipeId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftStatus {
    Pending,
    Accepted,
    Discarded,
}

/// Staged AI or Agent proposal awaiting explicit human confirmation before mutating live recipes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeDraft {
    pub id: RecipeDraftId,
    /// `None` for a newly proposed recipe; `Some(id)` when proposing edits to an existing recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_recipe_id: Option<RecipeId>,
    pub proposed_recipe: Recipe,
    pub proposed_by: String,
    #[serde(default)]
    pub rationale: String,
    pub status: DraftStatus,
    pub created_at_ms: i64,
}

impl RecipeDraft {
    pub fn new(
        target_recipe_id: Option<RecipeId>,
        proposed_recipe: Recipe,
        proposed_by: impl Into<String>,
        rationale: impl Into<String>,
        created_at_ms: i64,
    ) -> Self {
        Self {
            id: RecipeDraftId::new(),
            target_recipe_id,
            proposed_recipe,
            proposed_by: proposed_by.into(),
            rationale: rationale.into(),
            status: DraftStatus::Pending,
            created_at_ms,
        }
    }
}
