use crate::actions::{invalid, req_str};
use crate::{MiseKernelApp, map_err};
use ironside_core::agent::ActionError;
use mise_core::{ShoppingListItem, build_shopping_list_with_aliases, suggested_purchase_name};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub(in crate::actions) fn refresh(
    store: &mise_store::MiseStore,
    clock: &mut mise_core::HlcClock,
    now: i64,
) -> Result<Value, mise_core::MiseError> {
    let existing = store.list_shopping_items()?;
    let aliases = merged_names(&existing);
    generate(store, clock, now, None, existing, &aliases)
}

pub(super) fn rebuild(
    store: &mise_store::MiseStore,
    clock: &mut mise_core::HlcClock,
    now: i64,
    start: Option<&str>,
    end: Option<&str>,
) -> Result<Value, mise_core::MiseError> {
    let existing = store.list_shopping_items()?;
    let aliases = merged_names(&existing);
    // Alias edits must respect the last generated date range, including an empty list.
    store.set_app_meta("shopping_range", &json!([start, end]).to_string())?;
    generate(store, clock, now, Some((start, end)), existing, &aliases)
}

fn merged_names(items: &[ShoppingListItem]) -> BTreeSet<String> {
    items
        .iter()
        .flat_map(|i| &i.amounts)
        .flat_map(|a| a.merged_aliases.iter().cloned())
        .collect()
}

pub(super) fn handle_alias(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let name = req_str(params, "ingredient_name")?;
    let merge = params["merge"]
        .as_bool()
        .ok_or_else(|| invalid("missing boolean merge"))?;
    let target =
        suggested_purchase_name(name).ok_or_else(|| invalid("unsupported shopping alias"))?;
    let now = app.next_timestamp_ms();
    app.store
        .atomic(|| {
            let existing = app.store.list_shopping_items()?;
            let mut aliases = merged_names(&existing);
            let eligible = existing
                .iter()
                .any(|i| !i.is_manual && !i.checked && !i.in_pantry && i.ingredient_name == name);
            if merge {
                if !eligible
                    || existing.iter().any(|i| {
                        !i.is_manual && i.ingredient_name == target && (i.checked || i.in_pantry)
                    })
                {
                    return Err(mise_core::MiseError::InvalidInput(
                        "alias requires unpurchased items".into(),
                    ));
                }
                aliases.insert(name.to_owned());
            } else if !aliases.remove(name) {
                return Err(mise_core::MiseError::InvalidInput(
                    "alias not merged".into(),
                ));
            }
            generate(
                &app.store,
                &mut app.hlc_clock,
                now,
                None,
                existing,
                &aliases,
            )
        })
        .map_err(map_err)
}

fn generate(
    store: &mise_store::MiseStore,
    clock: &mut mise_core::HlcClock,
    now: i64,
    requested: Option<(Option<&str>, Option<&str>)>,
    existing: Vec<ShoppingListItem>,
    aliases: &BTreeSet<String>,
) -> Result<Value, mise_core::MiseError> {
    let saved: (Option<String>, Option<String>) = if requested.is_none() {
        let raw = store.get_app_meta("shopping_range")?;
        serde_json::from_str(raw.as_deref().unwrap_or("[null,null]"))
            .map_err(|e| mise_core::MiseError::Storage(e.to_string()))?
    } else {
        (None, None)
    };
    let (start, end) = requested.unwrap_or((saved.0.as_deref(), saved.1.as_deref()));
    let entries = store.list_meal_plan_range(start, end)?;
    let mut planned = Vec::with_capacity(entries.len());
    for entry in entries {
        if let Some(recipe) = store.get_recipe(entry.recipe_id)? {
            planned.push((recipe, entry.servings));
        }
    }
    let staple_names: Vec<String> = store
        .list_pantry_staples()?
        .into_iter()
        .map(|s| s.ingredient_name)
        .collect();

    let mut generated = build_shopping_list_with_aliases(&planned, &staple_names, now, aliases);

    // Keep a one-time restock until the next explicit shopping list.
    if requested.is_none() {
        for item in &mut generated {
            if existing.iter().any(|old| {
                !old.is_manual && !old.in_pantry && old.ingredient_name == item.ingredient_name
            }) {
                item.in_pantry = false;
            }
        }
    }
    let generated_count = generated.len();
    for old in existing.into_iter().filter(|i| !i.is_manual) {
        if let Some(idx) = generated.iter().position(|item| {
            item.ingredient_name == old.ingredient_name
                && item.amounts == old.amounts
                && item.in_pantry == old.in_pantry
                && item.aisle == old.aisle
        }) {
            generated.swap_remove(idx);
            continue;
        }
        // A renamed dish or a smaller portion does not invalidate an existing purchase.
        if let Some(item) = generated
            .iter_mut()
            .find(|i| i.ingredient_name == old.ingredient_name)
        {
            item.id = old.id;
            item.checked = old.checked
                && item.amounts.len() == old.amounts.len()
                && item.amounts.iter().zip(&old.amounts).all(|(new, prev)| {
                    new.unit == prev.unit
                        && new.note == prev.note
                        && match (new.quantity, prev.quantity) {
                            (Some(a), Some(b)) => a <= b,
                            (None, None) => true,
                            _ => false,
                        }
                });
            continue;
        }
        store.record_shopping_item_tombstone(old.id, clock, now)?;
    }
    for item in &generated {
        store.record_shopping_item_upsert(item, clock, now)?;
    }

    let all = store.list_shopping_items()?;
    Ok(json!({ "generated_count": generated_count, "items": all }))
}
