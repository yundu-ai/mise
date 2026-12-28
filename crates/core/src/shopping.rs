//! Safe ingredient aggregation (`ShoppingList`), supermarket aisle grouping, pantry staple memory,
//! and plain-text / Reminders export formatting (ADR-0008).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{MiseError, Recipe, ShoppingListItemId, scale_ingredients};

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
}

impl ShoppingAmountEntry {
    /// Formats the numeric/unit/note parts without inventing a locale-specific default note.
    pub fn display_compact(&self) -> String {
        let mut parts = Vec::new();
        if let Some(q) = self.quantity {
            let num = if (q - q.round()).abs() < 1e-6 {
                format!("{}", q.round() as i64)
            } else {
                format!("{q:.1}")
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

/// Safely aggregates ingredients from planned `(Recipe, target_servings)` pairs.
///
/// Rules:
/// - Compatible measurable units (`g`/`kg`, `ml`/`L`, or exact same unit) sum accurately.
/// - Incompatible units or non-numeric notes ("少许", "适量") stay side-by-side under the same
///   ingredient item with source recipe names preserved — never guessed into wrong numbers.
pub fn build_shopping_list(
    planned: &[(Recipe, f64)],
    staples: &[String],
    now_ms: i64,
) -> Vec<ShoppingListItem> {
    let staple_keys: BTreeSet<String> = staples
        .iter()
        .map(|s| normalize_ingredient_key(s))
        .collect();

    #[derive(Default)]
    struct Bucket {
        display_name: String,
        // Key: (dimension_tag, unit_label, is_numeric)
        numeric: BTreeMap<String, (f64, String, BTreeSet<String>)>,
        non_numeric: BTreeMap<String, BTreeSet<String>>,
    }

    let mut buckets: BTreeMap<String, Bucket> = BTreeMap::new();

    for (recipe, target_servings) in planned {
        let Ok(scaled) =
            scale_ingredients(&recipe.ingredients, recipe.base_servings, *target_servings)
        else {
            continue;
        };
        for line in scaled {
            let key = normalize_ingredient_key(&line.name);
            if key.is_empty() {
                continue;
            }
            let bucket = buckets.entry(key).or_insert_with(|| Bucket {
                display_name: line.name.trim().to_string(),
                ..Default::default()
            });

            if let Some(qty) = line.scaled_quantity {
                let raw_unit = line.unit.as_deref().unwrap_or("").trim();
                let (merge_key, base_qty, canonical_unit) = canonicalize_unit(qty, raw_unit);
                let entry = bucket
                    .numeric
                    .entry(merge_key)
                    .or_insert_with(|| (0.0, canonical_unit.clone(), BTreeSet::new()));
                entry.0 += base_qty;
                entry.2.insert(recipe.title.clone());
            } else {
                let note_label = line
                    .note
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_string();
                bucket
                    .non_numeric
                    .entry(note_label)
                    .or_default()
                    .insert(recipe.title.clone());
            }
        }
    }

    let mut items = Vec::with_capacity(buckets.len());
    for (norm_key, bucket) in buckets {
        let mut amounts = Vec::new();
        for (_k, (sum, unit, sources)) in bucket.numeric {
            let (display_qty, display_unit) = format_canonical_unit(sum, &unit);
            amounts.push(ShoppingAmountEntry {
                quantity: Some(display_qty),
                unit: if display_unit.is_empty() {
                    None
                } else {
                    Some(display_unit)
                },
                note: None,
                source_recipes: sources.into_iter().collect(),
            });
        }
        for (note, sources) in bucket.non_numeric {
            amounts.push(ShoppingAmountEntry {
                quantity: None,
                unit: None,
                note: (!note.is_empty()).then_some(note),
                source_recipes: sources.into_iter().collect(),
            });
        }

        let aisle = AisleCategory::infer_from_name(&bucket.display_name);
        items.push(ShoppingListItem {
            id: ShoppingListItemId::new(),
            ingredient_name: bucket.display_name,
            aisle,
            amounts,
            checked: false,
            in_pantry: staple_keys.contains(&norm_key),
            is_manual: false,
            updated_at_ms: now_ms,
        });
    }

    items.sort_by(|a, b| {
        a.aisle
            .cmp(&b.aisle)
            .then_with(|| a.ingredient_name.cmp(&b.ingredient_name))
    });
    items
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
            let amount_str = item
                .amounts
                .iter()
                .map(|a| {
                    let s = a.display_compact();
                    if s.is_empty() {
                        "to taste".to_string()
                    } else {
                        s
                    }
                })
                .collect::<Vec<_>>()
                .join(" + ");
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
            let amount_str = item
                .amounts
                .iter()
                .map(|a| {
                    let s = a.display_compact();
                    if s.is_empty() {
                        "to taste".to_string()
                    } else {
                        s
                    }
                })
                .collect::<Vec<_>>()
                .join(" + ");
            format!(
                "[{}] {} ({})",
                item.aisle.canonical_label(),
                item.ingredient_name,
                amount_str
            )
        })
        .collect()
}

fn canonicalize_unit(qty: f64, unit: &str) -> (String, f64, String) {
    match unit.to_lowercase().as_str() {
        "g" | "克" | "gram" | "grams" => ("dim:mass".into(), qty, "g".into()),
        "kg" | "千克" | "公斤" => ("dim:mass".into(), qty * 1000.0, "g".into()),
        "ml" | "毫升" => ("dim:volume".into(), qty, "ml".into()),
        "l" | "升" => ("dim:volume".into(), qty * 1000.0, "ml".into()),
        other => (format!("unit:{other}"), qty, unit.to_string()),
    }
}

fn format_canonical_unit(sum: f64, unit: &str) -> (f64, String) {
    if unit == "g" && sum >= 1000.0 {
        (sum / 1000.0, "kg".into())
    } else if unit == "ml" && sum >= 1000.0 {
        (sum / 1000.0, "L".into())
    } else {
        (sum, unit.to_string())
    }
}
