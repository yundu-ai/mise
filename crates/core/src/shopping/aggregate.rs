use super::{AisleCategory, ShoppingAmountEntry, ShoppingListItem, normalize_ingredient_key};
use crate::{Recipe, ShoppingListItemId, scale_ingredients};
use std::collections::{BTreeMap, BTreeSet};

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
    build_shopping_list_with_aliases(planned, staples, now_ms, &BTreeSet::new())
}

/// Exact suggestions only. Compound ingredients and unlisted names stay separate.
pub fn suggested_purchase_name(name: &str) -> Option<&'static str> {
    match name {
        "小葱段" | "葱花" | "香葱" => Some("小葱"),
        "葱段" => Some("葱"),
        "嫩姜丝" => Some("嫩姜"),
        "姜丝" | "姜片" | "姜末" => Some("生姜"),
        "蒜末" | "蒜片" => Some("大蒜"),
        "西红柿" => Some("番茄"),
        "green onions" | "spring onions" => Some("scallions"),
        _ => None,
    }
}

/// Reapply only aliases explicitly accepted for this shopping list.
pub fn build_shopping_list_with_aliases(
    planned: &[(Recipe, f64)],
    staples: &[String],
    now_ms: i64,
    confirmed: &BTreeSet<String>,
) -> Vec<ShoppingListItem> {
    let staple_keys: BTreeSet<String> = staples
        .iter()
        .map(|s| normalize_ingredient_key(s))
        .collect();

    #[derive(Default)]
    struct Amount {
        total: Option<f64>,
        unit: String,
        sources: BTreeSet<String>,
        notes: BTreeSet<String>,
        aliases: BTreeSet<String>,
    }
    #[derive(Default)]
    struct Bucket {
        display_name: String,
        numeric: BTreeMap<String, Amount>,
        non_numeric: BTreeMap<String, Amount>,
    }

    let mut buckets: BTreeMap<String, Bucket> = BTreeMap::new();
    for (recipe, target_servings) in planned {
        let Ok(scaled) =
            scale_ingredients(&recipe.ingredients, recipe.base_servings, *target_servings)
        else {
            continue;
        };
        for line in scaled {
            let name = line.name.trim();
            if name.is_empty() {
                continue;
            }
            let alias = suggested_purchase_name(name).filter(|_| confirmed.contains(name));
            let purchase = alias.unwrap_or(name);
            let bucket = buckets
                .entry(normalize_ingredient_key(purchase))
                .or_insert_with(|| Bucket {
                    display_name: purchase.to_string(),
                    ..Default::default()
                });
            let note = line.note.as_deref().unwrap_or_default().trim();
            let amount = if let Some(qty) = line.scaled_quantity {
                let raw_unit = line.unit.as_deref().unwrap_or("").trim();
                let (key, base_qty, unit) = canonicalize_unit(qty, raw_unit);
                let entry = bucket.numeric.entry(key).or_default();
                entry.unit = unit;
                *entry.total.get_or_insert(0.) += base_qty;
                entry
            } else {
                bucket.non_numeric.entry(note.to_owned()).or_default()
            };
            amount.sources.insert(recipe.title.clone());
            if !note.is_empty() {
                amount.notes.insert(note.to_owned());
            }
            if alias.is_some() {
                amount.aliases.insert(name.to_owned());
            }
        }
    }

    let mut items = Vec::with_capacity(buckets.len());
    for (norm_key, bucket) in buckets {
        let mut amounts = Vec::new();
        for amount in bucket
            .numeric
            .into_values()
            .chain(bucket.non_numeric.into_values())
        {
            let (quantity, unit) = match amount.total {
                Some(total) => {
                    let (q, u) = format_canonical_unit(total, &amount.unit);
                    (Some(q), (!u.is_empty()).then_some(u))
                }
                None => (None, None),
            };
            amounts.push(ShoppingAmountEntry {
                quantity,
                unit,
                note: (!amount.notes.is_empty())
                    .then(|| amount.notes.into_iter().collect::<Vec<_>>().join(" / ")),
                source_recipes: amount.sources.into_iter().collect(),
                merged_aliases: amount.aliases,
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

impl ShoppingListItem {
    /// A renamed recipe or reduced portion still fits the previous purchase.
    pub fn purchase_covers(&self, updated: &Self) -> bool {
        self.checked
            && self.ingredient_name == updated.ingredient_name
            && self.amounts.len() == updated.amounts.len()
            && self.amounts.iter().zip(&updated.amounts).all(|(old, new)| {
                if old.note != new.note {
                    return false;
                }
                match (old.quantity, new.quantity) {
                    (Some(a), Some(b)) if old.unit == new.unit => b <= a,
                    (Some(a), Some(b)) => {
                        let (old_key, bought, _) =
                            canonicalize_unit(a, old.unit.as_deref().unwrap_or_default());
                        let (new_key, needed, _) =
                            canonicalize_unit(b, new.unit.as_deref().unwrap_or_default());
                        old_key == new_key && needed <= bought
                    }
                    (None, None) => old.unit == new.unit,
                    _ => false,
                }
            })
    }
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
