//! Core `Recipe`, `RecipeOrigin`, and `Visibility` domain types.

use serde::{Deserialize, Serialize};

use crate::{
    CollectionId, CookStep, IngredientLine, MediaId, MiseError, RecipeId, ScaledIngredientLine,
    scale_ingredients,
};

/// Exposure scope of a `Recipe`. Defaults to `Private` in personal libraries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    #[default]
    Private,
    Unlisted,
    Public,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::Unlisted => "unlisted",
            Self::Public => "public",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, MiseError> {
        match raw {
            "private" => Ok(Self::Private),
            "unlisted" => Ok(Self::Unlisted),
            "public" => Ok(Self::Public),
            other => Err(MiseError::InvalidInput(format!(
                "unknown visibility `{other}`"
            ))),
        }
    }
}

/// Provenance of an independently owned `Recipe`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecipeOrigin {
    #[default]
    Original,
    Forked {
        source_recipe_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_author: Option<String>,
    },
    Imported {
        source_label: String,
    },
    AiGenerated {
        provider: String,
    },
}

/// An independently owned, freely editable recipe in the user's personal library.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: RecipeId,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub base_servings: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_media_id: Option<MediaId>,
    #[serde(default)]
    pub visibility: Visibility,
    #[serde(default)]
    pub origin: RecipeOrigin,
    #[serde(default)]
    pub collection_ids: Vec<CollectionId>,
    #[serde(default)]
    pub ingredients: Vec<IngredientLine>,
    #[serde(default)]
    pub steps: Vec<CookStep>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl Recipe {
    pub fn new(
        title: impl Into<String>,
        base_servings: f64,
        now_ms: i64,
    ) -> Result<Self, MiseError> {
        let title = title.into().trim().to_string();
        if title.is_empty() {
            return Err(MiseError::InvalidInput(
                "recipe title must not be empty".into(),
            ));
        }
        if !base_servings.is_finite() || base_servings <= 0.0 {
            return Err(MiseError::InvalidInput(
                "base_servings must be a positive finite number".into(),
            ));
        }
        Ok(Self {
            id: RecipeId::new(),
            title,
            subtitle: None,
            base_servings,
            cover_media_id: None,
            visibility: Visibility::Private,
            origin: RecipeOrigin::Original,
            collection_ids: Vec::new(),
            ingredients: Vec::new(),
            steps: Vec::new(),
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
        })
    }

    /// Computes scaled ingredient quantities for `target_servings` without mutating this recipe.
    pub fn scaled_ingredients(
        &self,
        target_servings: f64,
    ) -> Result<Vec<ScaledIngredientLine>, MiseError> {
        scale_ingredients(&self.ingredients, self.base_servings, target_servings)
    }

    /// Creates an independent Copy-on-Write owned fork preserving `RecipeOrigin` provenance.
    pub fn fork(&self, source_author: Option<String>, now_ms: i64) -> Self {
        let mut id_map = std::collections::HashMap::new();
        let ingredients = self
            .ingredients
            .iter()
            .map(|line| {
                let mut cloned = line.clone();
                let new_id = crate::IngredientLineId::new();
                id_map.insert(line.id, new_id);
                cloned.id = new_id;
                cloned
            })
            .collect();

        let steps = self
            .steps
            .iter()
            .map(|step| {
                let mut cloned = step.clone();
                cloned.id = crate::CookStepId::new();
                cloned.ingredient_ids = step
                    .ingredient_ids
                    .iter()
                    .filter_map(|old_id| id_map.get(old_id).copied())
                    .collect();
                cloned
            })
            .collect();

        Self {
            id: RecipeId::new(),
            title: self.title.clone(),
            subtitle: self.subtitle.clone(),
            base_servings: self.base_servings,
            cover_media_id: self.cover_media_id.clone(),
            visibility: Visibility::Private,
            origin: RecipeOrigin::Forked {
                source_recipe_id: self.id.to_string(),
                source_author,
            },
            collection_ids: Vec::new(),
            ingredients,
            steps,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
        }
    }

    pub fn summary(&self) -> RecipeSummary {
        RecipeSummary {
            id: self.id,
            title: self.title.clone(),
            base_servings: self.base_servings,
            visibility: self.visibility,
            cover_media_id: self.cover_media_id.clone(),
            collection_ids: self.collection_ids.clone(),
            updated_at_ms: self.updated_at_ms,
        }
    }
}

/// Lightweight projection for library listings and search results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeSummary {
    pub id: RecipeId,
    pub title: String,
    pub base_servings: f64,
    pub visibility: Visibility,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_media_id: Option<MediaId>,
    #[serde(default)]
    pub collection_ids: Vec<CollectionId>,
    pub updated_at_ms: i64,
}
