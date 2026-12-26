//! Ordered `CookStep` domain entity with stable UUID and optional timer metadata.

use serde::{Deserialize, Serialize};

use crate::{CookStepId, IngredientLineId, MediaId, MiseError};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CookStep {
    pub id: CookStepId,
    pub instruction: String,
    pub position: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_id: Option<MediaId>,
    #[serde(default)]
    pub ingredient_ids: Vec<IngredientLineId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_duration_secs: Option<u32>,
}

impl CookStep {
    pub fn new(instruction: impl Into<String>, position: f64) -> Result<Self, MiseError> {
        let instruction = instruction.into().trim().to_string();
        if instruction.is_empty() {
            return Err(MiseError::InvalidInput(
                "cook step instruction must not be empty".into(),
            ));
        }
        Ok(Self {
            id: CookStepId::new(),
            instruction,
            position,
            media_id: None,
            ingredient_ids: Vec::new(),
            suggested_duration_secs: None,
        })
    }

    pub fn with_duration_secs(mut self, secs: u32) -> Result<Self, MiseError> {
        if secs == 0 {
            return Err(MiseError::InvalidInput(
                "suggested_duration_secs must be greater than zero".into(),
            ));
        }
        self.suggested_duration_secs = Some(secs);
        Ok(self)
    }

    pub fn with_ingredients(mut self, ids: Vec<IngredientLineId>) -> Self {
        self.ingredient_ids = ids;
        self
    }

    pub fn with_media(mut self, media_id: MediaId) -> Self {
        self.media_id = Some(media_id);
        self
    }
}
