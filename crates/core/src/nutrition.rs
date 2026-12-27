//! Structured `NutritionProfile` aligned with Schema.org `NutritionInformation`.

use serde::{Deserialize, Serialize};

use crate::MiseError;

/// Structured nutritional facts attached to a `Recipe` (all numeric values non-negative).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct NutritionProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serving_size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calories_kcal: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protein_g: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fat_g: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carbohydrate_g: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sodium_mg: Option<f64>,
}

impl NutritionProfile {
    pub fn is_empty(&self) -> bool {
        self.serving_size
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
            && self.calories_kcal.is_none()
            && self.protein_g.is_none()
            && self.fat_g.is_none()
            && self.carbohydrate_g.is_none()
            && self.sodium_mg.is_none()
    }

    pub fn validate(&self) -> Result<(), MiseError> {
        check_non_negative("calories_kcal", self.calories_kcal)?;
        check_non_negative("protein_g", self.protein_g)?;
        check_non_negative("fat_g", self.fat_g)?;
        check_non_negative("carbohydrate_g", self.carbohydrate_g)?;
        check_non_negative("sodium_mg", self.sodium_mg)?;
        Ok(())
    }
}

fn check_non_negative(field: &str, value: Option<f64>) -> Result<(), MiseError> {
    if let Some(v) = value {
        if !v.is_finite() || v < 0.0 {
            return Err(MiseError::InvalidInput(format!(
                "nutrition.{field} must be a non-negative finite number"
            )));
        }
    }
    Ok(())
}
