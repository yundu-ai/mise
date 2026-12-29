//! Weekly `MealPlan` scheduling domain model (date + meal slot + per-meal servings).

use serde::{Deserialize, Serialize};

use crate::{MealPlanEntryId, MiseError, RecipeId};

/// Daily meal slot in a household `MealPlan` (defaults to `Dinner` for C1 weekday focus).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum MealSlot {
    Breakfast,
    Lunch,
    #[default]
    Dinner,
}

impl MealSlot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Breakfast => "breakfast",
            Self::Lunch => "lunch",
            Self::Dinner => "dinner",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, MiseError> {
        match raw {
            "breakfast" => Ok(Self::Breakfast),
            "lunch" => Ok(Self::Lunch),
            "dinner" => Ok(Self::Dinner),
            other => Err(MiseError::InvalidInput(format!(
                "unknown meal slot `{other}`"
            ))),
        }
    }
}

/// Validates strict ISO calendar date format `YYYY-MM-DD`.
pub fn validate_iso_date(date: &str) -> Result<(), MiseError> {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, b)| matches!(i, 4 | 7) || b.is_ascii_digit())
        || bytes[4] != b'-'
        || bytes[7] != b'-'
    {
        return Err(MiseError::InvalidInput(format!(
            "invalid ISO date `{date}` (expected YYYY-MM-DD)"
        )));
    }
    let year: u16 = date[0..4]
        .parse()
        .map_err(|_| MiseError::InvalidInput(format!("invalid year in `{date}`")))?;
    let month: u8 = date[5..7]
        .parse()
        .map_err(|_| MiseError::InvalidInput(format!("invalid month in `{date}`")))?;
    let day: u8 = date[8..10]
        .parse()
        .map_err(|_| MiseError::InvalidInput(format!("invalid day in `{date}`")))?;
    let max_day = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1970..=9999).contains(&year) || !(1..=12).contains(&month) || !(1..=max_day).contains(&day)
    {
        return Err(MiseError::InvalidInput(format!(
            "out-of-range ISO date `{date}`"
        )));
    }
    Ok(())
}

/// A single planned `Recipe` scheduled into a date and `MealSlot` with optional serving override.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MealPlanEntry {
    pub id: MealPlanEntryId,
    /// Calendar date in `YYYY-MM-DD`.
    pub date: String,
    pub slot: MealSlot,
    pub recipe_id: RecipeId,
    /// Planned serving count for this meal (defaults to `KitchenProfile::default_servings()`).
    pub servings: f64,
    pub position: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub updated_at_ms: i64,
}

impl MealPlanEntry {
    pub fn new(
        date: impl Into<String>,
        slot: MealSlot,
        recipe_id: RecipeId,
        servings: f64,
        position: f64,
        updated_at_ms: i64,
    ) -> Result<Self, MiseError> {
        let date = date.into();
        validate_iso_date(&date)?;
        if !servings.is_finite() || servings <= 0.0 {
            return Err(MiseError::InvalidInput(
                "meal plan servings must be > 0".into(),
            ));
        }
        Ok(Self {
            id: MealPlanEntryId::new(),
            date,
            slot,
            recipe_id,
            servings,
            position,
            note: None,
            updated_at_ms,
        })
    }
}
