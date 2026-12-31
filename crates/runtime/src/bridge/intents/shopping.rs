use super::*;
pub(super) fn op_shopping_by_ids(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let i18n = runtime.i18n_context();
    let ids = string_list(params, "ids");
    let groceries = runtime.shopping_items()?;
    let list: Vec<Value> = ids
        .iter()
        .filter_map(|id| groceries.iter().find(|i| i.id.to_string() == *id))
        .map(|item| shopping_dto(item, &i18n))
        .collect();
    Ok(Value::Array(list))
}

pub(super) fn op_search_shopping(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let i18n = runtime.i18n_context();
    let query = query_param(params);
    let limit = limit_param(params, 30);
    let groceries = runtime.shopping_items()?;
    let list: Vec<Value> = groceries
        .iter()
        .filter(|i| {
            query.is_empty()
                || i.ingredient_name.to_lowercase().contains(&query)
                || aisle_raw_value(i.aisle).contains(&query)
        })
        .take(limit)
        .map(|item| shopping_dto(item, &i18n))
        .collect();
    Ok(Value::Array(list))
}

pub(super) fn op_suggested_shopping(
    runtime: &MiseRuntime,
    params: &Value,
) -> Result<Value, String> {
    let i18n = runtime.i18n_context();
    let limit = limit_param(params, 25);
    let groceries = runtime.shopping_items()?;
    let mut items: Vec<&ShoppingListItem> = groceries.iter().collect();
    items.sort_by(|a, b| {
        a.checked
            .cmp(&b.checked)
            .then_with(|| a.ingredient_name.cmp(&b.ingredient_name))
    });
    Ok(Value::Array(
        items
            .into_iter()
            .take(limit)
            .map(|item| shopping_dto(item, &i18n))
            .collect(),
    ))
}

pub(super) fn op_toggle_shopping_item(
    runtime: &MiseRuntime,
    params: &Value,
) -> Result<Value, String> {
    let id_str = params
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing string `id`".to_string())?;
    let id = ShoppingListItemId::parse(id_str).map_err(|e| e.to_string())?;
    let groceries = runtime.shopping_items()?;
    let existing = groceries
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| format!("shopping item `{id_str}` not found"))?;
    let previous = existing.checked;
    let next_checked = params
        .get("checked")
        .and_then(Value::as_bool)
        .unwrap_or(!previous);
    let receipt = runtime.toggle_shopping_item(id, next_checked);
    if !receipt.applied {
        return Err(receipt.message.unwrap_or_else(|| "toggle failed".into()));
    }
    let updated: ShoppingListItem = receipt
        .output
        .and_then(|mut value| serde_json::from_value(value["item"].take()).ok())
        .ok_or_else(|| format!("shopping item `{id_str}` disappeared"))?;
    Ok(
        json!({ "updated": shopping_dto(&updated,&runtime.i18n_context()), "previousChecked": previous }),
    )
}

fn shopping_dto(item: &ShoppingListItem, i18n: &mise_i18n::I18nContext) -> Value {
    let quantity_text = item
        .amounts
        .iter()
        .map(|entry| crate::format_amount_compact(entry, i18n))
        .collect::<Vec<_>>()
        .join(" + ");
    json!({
        "id": item.id.to_string(),
        "name": item.ingredient_name,
        "quantityText": quantity_text,
        "aisleRawValue": aisle_raw_value(item.aisle),
        "isChecked": item.checked,
    })
}

fn aisle_raw_value(aisle: AisleCategory) -> &'static str {
    match aisle {
        AisleCategory::Produce => "produce",
        AisleCategory::MeatSeafoodEggs => "meat_seafood",
        AisleCategory::PantrySeasonings => "pantry",
        AisleCategory::ChilledFrozen => "frozen",
        AisleCategory::Other => "other",
    }
}
