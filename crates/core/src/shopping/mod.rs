//! Safe ingredient aggregation (`ShoppingList`), supermarket aisle grouping, pantry staple memory,
//! and plain-text / Reminders export formatting (ADR-0008).

mod aggregate;
mod aliases;
#[cfg(test)]
mod tests;
pub use aggregate::{build_shopping_list, build_shopping_list_with_aliases};
pub use aliases::{
    PurchaseAliasSuggestion, procurement_base_name, suggest_purchase_alias, suggested_purchase_name,
};
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{MiseError, ShoppingListItemId};

/// Supermarket aisle category ordering a household grocery trip.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AisleCategory {
    Produce,
    MeatSeafoodEggs,
    PantrySeasonings,
    ChilledFrozen,
    #[default]
    Other,
}

impl AisleCategory {
    pub const ALL: [Self; 5] = [
        Self::Produce,
        Self::MeatSeafoodEggs,
        Self::PantrySeasonings,
        Self::ChilledFrozen,
        Self::Other,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Produce => "produce",
            Self::MeatSeafoodEggs => "meat_seafood_eggs",
            Self::PantrySeasonings => "pantry_seasonings",
            Self::ChilledFrozen => "chilled_frozen",
            Self::Other => "other",
        }
    }

    /// Canonical English aisle name used by machine/kernel exports (UI uses `mise-i18n`).
    pub fn canonical_label(self) -> &'static str {
        match self {
            Self::Produce => "Produce",
            Self::MeatSeafoodEggs => "Meat & Dairy",
            Self::PantrySeasonings => "Pantry & Spices",
            Self::ChilledFrozen => "Chilled & Frozen",
            Self::Other => "Other",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, MiseError> {
        match raw {
            "produce" => Ok(Self::Produce),
            "meat_seafood_eggs" => Ok(Self::MeatSeafoodEggs),
            "pantry_seasonings" => Ok(Self::PantrySeasonings),
            "chilled_frozen" => Ok(Self::ChilledFrozen),
            "other" => Ok(Self::Other),
            other => Err(MiseError::InvalidInput(format!(
                "unknown aisle category `{other}`"
            ))),
        }
    }

    /// Best-effort aisle inference from Chinese/English ingredient keywords.
    pub fn infer_from_name(name: &str) -> Self {
        let lower = name.to_lowercase();
        let produce = [
            "葱",
            "姜",
            "蒜",
            "番茄",
            "西红柿",
            "土豆",
            "青菜",
            "西兰花",
            "白菜",
            "菠菜",
            "萝卜",
            "黄瓜",
            "茄子",
            "椒",
            "菇",
            "豆芽",
            "苹果",
            "柠檬",
            "onion",
            "garlic",
            "tomato",
            "broccoli",
            "lettuce",
            "carrot",
            "potato",
            "spinach",
            "scallion",
            "ginger",
            "daikon",
            "radish",
        ];
        if produce.iter().any(|k| lower.contains(k)) {
            return Self::Produce;
        }
        let meat = [
            "猪", "牛", "羊", "鸡", "鸭", "鱼", "虾", "蟹", "贝", "排骨", "五花", "肉", "蛋",
            "beef", "pork", "chicken", "fish", "shrimp", "egg", "salmon",
        ];
        if meat.iter().any(|k| lower.contains(k)) {
            return Self::MeatSeafoodEggs;
        }
        let chilled = [
            "牛奶", "酸奶", "黄油", "芝士", "奶酪", "豆腐", "豆皮", "丸子", "速冻", "milk",
            "butter", "cheese", "tofu", "yogurt", "cream",
        ];
        if chilled.iter().any(|k| lower.contains(k)) {
            return Self::ChilledFrozen;
        }
        let pantry = [
            "盐", "糖", "酱油", "生抽", "老抽", "醋", "料酒", "蚝油", "油", "淀粉", "面粉", "米",
            "面条", "花椒", "八角", "桂皮", "胡椒", "孜然", "豆瓣", "salt", "sugar", "soy",
            "vinegar", "oil", "flour", "rice", "pepper", "starch", "noodle", "miso", "mirin",
        ];
        if pantry.iter().any(|k| lower.contains(k)) {
            return Self::PantrySeasonings;
        }
        Self::Other
    }
}

/// A single compatible-unit amount or non-numeric note under a grouped `ShoppingListItem`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShoppingAmountEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default)]
    pub source_recipes: Vec<String>,
    /// Original ingredient names explicitly grouped into this purchase by the cook.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub merged_aliases: BTreeSet<String>,
}

impl ShoppingAmountEntry {
    /// Formats the numeric/unit/note parts without inventing a locale-specific default note.
    pub fn display_compact(&self) -> String {
        let mut parts = Vec::new();
        if let Some(q) = self.quantity {
            let num = if q > 0.0 && q < 0.000001 {
                q.to_string()
            } else {
                format!("{q:.6}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned()
            };
            match self.unit.as_deref() {
                Some(u) if !u.is_empty() => parts.push(format!("{num}{u}")),
                _ => parts.push(num),
            }
        }
        if let Some(note) = self.note.as_deref() {
            if !note.trim().is_empty() {
                parts.push(note.trim().to_string());
            }
        }
        parts.join(" ")
    }
}

/// Aggregated or manual grocery line on the household `ShoppingList`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShoppingListItem {
    pub id: ShoppingListItemId,
    pub ingredient_name: String,
    pub aisle: AisleCategory,
    pub amounts: Vec<ShoppingAmountEntry>,
    pub checked: bool,
    pub in_pantry: bool,
    pub is_manual: bool,
    pub updated_at_ms: i64,
}

impl ShoppingListItem {
    /// Only unpurchased generated rows may be combined.
    pub fn merge_target(&self, items: &[Self]) -> Option<&'static str> {
        if self.is_manual || self.checked || self.in_pantry {
            return None;
        }
        let target = suggested_purchase_name(&self.ingredient_name)?;
        let key = normalize_ingredient_key(target);
        let blocked = items.iter().any(|item| {
            !item.is_manual
                && (item.checked || item.in_pantry)
                && normalize_ingredient_key(&item.ingredient_name) == key
        });
        (!blocked).then_some(target)
    }
}

/// Remembered household staple that is usually already stocked at home.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PantryStaple {
    pub ingredient_name: String,
    pub updated_at_ms: i64,
}

/// Normalized key for matching ingredient names across recipes.
pub fn normalize_ingredient_key(name: &str) -> String {
    name.trim().to_lowercase()
}

fn export_amounts(amounts: &[ShoppingAmountEntry]) -> String {
    amounts
        .iter()
        .map(|entry| {
            let mut parts = Vec::new();
            if entry.quantity.is_none()
                && !entry
                    .note
                    .as_deref()
                    .is_some_and(crate::ingredient::is_qualitative_amount)
            {
                parts.push("quantity unspecified".to_owned());
            }
            let amount = entry.display_compact();
            if !amount.is_empty() {
                parts.push(amount);
            }
            if !entry.source_recipes.is_empty() {
                parts.push(entry.source_recipes.join(" / "));
            }
            parts.join(" · ")
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

/// Formats active (unchecked, not in-pantry) items grouped by canonical English aisle name.
///
/// User-facing UI and native exports should use `mise_runtime::format_shopping_list_text_l10n`.
pub fn format_shopping_list_text(items: &[ShoppingListItem]) -> String {
    let mut lines = Vec::new();
    for aisle in AisleCategory::ALL {
        let group: Vec<_> = items
            .iter()
            .filter(|i| i.aisle == aisle && !i.checked && !i.in_pantry)
            .collect();
        if group.is_empty() {
            continue;
        }
        lines.push(format!("[{}]", aisle.canonical_label()));
        for item in group {
            let amount_str = export_amounts(&item.amounts);
            lines.push(format!("- {}: {}", item.ingredient_name, amount_str));
        }
    }
    lines.join("\n")
}

/// Returns flat reminder item strings using canonical English aisle names.
///
/// User-facing OS Reminders exports should use `mise_runtime::shopping_list_reminder_items_l10n`.
pub fn shopping_list_reminder_items(items: &[ShoppingListItem]) -> Vec<String> {
    items
        .iter()
        .filter(|i| !i.checked && !i.in_pantry)
        .map(|item| {
            let amount_str = export_amounts(&item.amounts);
            format!(
                "[{}] {} ({})",
                item.aisle.canonical_label(),
                item.ingredient_name,
                amount_str
            )
        })
        .collect()
}
