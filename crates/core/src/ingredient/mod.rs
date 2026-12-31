//! Dual-state `IngredientLine` (structured numeric + flexible non-numeric), natural-line
//! parsing/formatting, and servings scaling.

mod amounts;
mod parse;
#[cfg(test)]
mod tests;
mod units;

pub use parse::{format_natural_ingredient_line, parse_natural_ingredient_line};

use serde::{Deserialize, Serialize};

use crate::{IngredientLineId, MiseError};

/// Single ingredient entry in a `Recipe`.
///
/// Only entries with `quantity: Some(_)` participate in servings scaling;
/// non-numeric notes (e.g. "少许", "a pinch", "diced") remain untouched.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IngredientLine {
    pub id: IngredientLineId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub position: f64,
}

impl IngredientLine {
    pub fn new(name: impl Into<String>, position: f64) -> Result<Self, MiseError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(MiseError::InvalidInput(
                "ingredient name must not be empty".into(),
            ));
        }
        Ok(Self {
            id: IngredientLineId::new(),
            group: None,
            name,
            quantity: None,
            unit: None,
            note: None,
            position,
        })
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        let g = group.into().trim().to_string();
        self.group = (!g.is_empty()).then_some(g);
        self
    }

    pub fn with_amount(
        mut self,
        quantity: f64,
        unit: impl Into<String>,
    ) -> Result<Self, MiseError> {
        if !quantity.is_finite() || quantity <= 0.0 {
            return Err(MiseError::InvalidInput(
                "ingredient quantity must be positive and finite".into(),
            ));
        }
        self.quantity = Some(quantity);
        let u = unit.into().trim().to_string();
        self.unit = (!u.is_empty()).then_some(u);
        Ok(self)
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        let n = note.into().trim().to_string();
        self.note = (!n.is_empty()).then_some(n);
        self
    }

    /// Explicit nonnumeric measures count as instructions. Preparation notes alone do not.
    pub fn has_amount(&self) -> bool {
        self.quantity.is_some() || self.note.as_deref().is_some_and(is_qualitative_amount)
    }
}

/// Ephemeral scaled view of an `IngredientLine` for a chosen target servings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScaledIngredientLine {
    pub id: IngredientLineId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scaled_quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Scales `ingredients` from `base_servings` to `target_servings` without mutating stored data.
pub fn scale_ingredients(
    ingredients: &[IngredientLine],
    base_servings: f64,
    target_servings: f64,
) -> Result<Vec<ScaledIngredientLine>, MiseError> {
    if !base_servings.is_finite() || base_servings <= 0.0 {
        return Err(MiseError::InvalidInput(
            "base_servings must be positive and finite".into(),
        ));
    }
    if !target_servings.is_finite() || target_servings <= 0.0 {
        return Err(MiseError::InvalidInput(
            "target_servings must be positive and finite".into(),
        ));
    }
    let ratio = target_servings / base_servings;
    Ok(ingredients
        .iter()
        .map(|line| ScaledIngredientLine {
            id: line.id,
            group: line.group.clone(),
            name: line.name.clone(),
            scaled_quantity: line.quantity.map(|q| round_kitchen_qty(q * ratio)),
            unit: line.unit.clone(),
            note: line.note.clone(),
        })
        .collect())
}

fn round_kitchen_qty(value: f64) -> f64 {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 { value } else { rounded }
}

pub fn is_qualitative_amount(note: &str) -> bool {
    let text = note.trim().to_lowercase();
    [
        "适量",
        "少许",
        "少量",
        "酌量",
        "若干",
        "按需",
        "一撮",
        "几滴",
        "一丢丢",
        "to taste",
        "as needed",
        "a pinch",
        "pinch",
        "a few drops",
        "dash",
        "splash",
    ]
    .iter()
    .any(|m| text.contains(m))
}
