//! Bidirectional Schema.org `Recipe` (W3C JSON-LD) <-> Mise `Recipe` mapper.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::{
    Collection, MiseError, NutritionProfile, Recipe, RecipeOrigin, format_iso8601_duration_secs,
    parse_iso8601_duration_secs,
};

use super::ingredients::{
    extract_media_id, format_ingredient_text, parse_ingredients, parse_instructions, trim_num,
};
use super::validate_schema_org_recipe;

/// Parsed result of importing a Schema.org `Recipe` JSON-LD document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaOrgImportResult {
    pub recipe: Recipe,
    /// Category names extracted from `recipeCategory`, ready to be mapped to `Collection`s.
    pub collection_names: Vec<String>,
    /// External image URLs or relative paths discovered in `image` (when not already SHA-256 `MediaId`s).
    pub image_refs: Vec<String>,
}

/// Serializes a Mise `Recipe` (plus resolved `Collection`s) to a valid Schema.org `Recipe` JSON-LD document.
pub fn recipe_to_schema_org(
    recipe: &Recipe,
    collections: &[Collection],
    image_refs: &[String],
) -> Value {
    let mut obj = Map::new();
    obj.insert("@context".into(), json!("https://schema.org"));
    obj.insert("@type".into(), json!("Recipe"));

    let identifier = recipe
        .origin
        .external_source()
        .map(|(_, id)| id.to_string())
        .unwrap_or_else(|| recipe.id.to_string());
    obj.insert("identifier".into(), json!(identifier));
    obj.insert("name".into(), json!(recipe.title));

    if let Some(ref sub) = recipe.subtitle {
        if !sub.trim().is_empty() {
            obj.insert("description".into(), json!(sub));
        }
    }

    let servings_label = if (recipe.base_servings.fract()).abs() < f64::EPSILON {
        format!("{} servings", recipe.base_servings as i64)
    } else {
        format!("{} servings", recipe.base_servings)
    };
    obj.insert("recipeYield".into(), json!(servings_label));

    if let Some(secs) = recipe.prep_duration_secs {
        obj.insert("prepTime".into(), json!(format_iso8601_duration_secs(secs)));
    }
    if let Some(secs) = recipe.cook_duration_secs {
        obj.insert("cookTime".into(), json!(format_iso8601_duration_secs(secs)));
    }
    if let Some(secs) = recipe.total_duration_secs {
        obj.insert(
            "totalTime".into(),
            json!(format_iso8601_duration_secs(secs)),
        );
    }

    let cats: Vec<String> = recipe
        .collection_ids
        .iter()
        .filter_map(|cid| collections.iter().find(|c| c.id == *cid))
        .map(|c| c.name.clone())
        .collect();
    if !cats.is_empty() {
        obj.insert("recipeCategory".into(), json!(cats));
    }

    let ing_strings: Vec<String> = recipe
        .ingredients
        .iter()
        .map(format_ingredient_text)
        .collect();
    obj.insert("recipeIngredient".into(), json!(ing_strings));

    let structured_ings: Vec<Value> = recipe
        .ingredients
        .iter()
        .map(|line| {
            let mut m = Map::new();
            m.insert("name".into(), json!(line.name));
            if let Some(ref g) = line.group {
                m.insert("group".into(), json!(g));
            }
            if let Some(q) = line.quantity {
                m.insert("quantity".into(), json!(q));
            }
            if let Some(ref u) = line.unit {
                m.insert("unit".into(), json!(u));
            }
            if let Some(ref n) = line.note {
                m.insert("note".into(), json!(n));
            }
            Value::Object(m)
        })
        .collect();
    if !structured_ings.is_empty() {
        obj.insert("x-mise-ingredients".into(), Value::Array(structured_ings));
    }

    let steps: Vec<Value> = recipe
        .steps
        .iter()
        .enumerate()
        .map(|(idx, step)| {
            let mut s = Map::new();
            s.insert("@type".into(), json!("HowToStep"));
            s.insert("name".into(), json!(format!("Step {}", idx + 1)));
            s.insert("text".into(), json!(step.instruction));
            if let Some(secs) = step.suggested_duration_secs {
                s.insert(
                    "performTime".into(),
                    json!(format_iso8601_duration_secs(secs)),
                );
            }
            if let Some(ref mid) = step.media_id {
                s.insert("image".into(), json!(format!("media/{}", mid.as_str())));
            }
            Value::Object(s)
        })
        .collect();
    obj.insert("recipeInstructions".into(), Value::Array(steps));

    if let Some(ref nut) = recipe.nutrition {
        if !nut.is_empty() {
            obj.insert("nutrition".into(), nutrition_to_schema_org(nut));
        }
    }

    let mut images = image_refs.to_vec();
    if images.is_empty() {
        if let Some(ref cover) = recipe.cover_media_id {
            images.push(format!("media/{}", cover.as_str()));
        }
    }
    if images.len() == 1 {
        obj.insert("image".into(), json!(images[0]));
    } else if images.len() > 1 {
        obj.insert("image".into(), json!(images));
    }

    Value::Object(obj)
}

/// Validates and maps a Schema.org `Recipe` JSON-LD document into a Mise `Recipe` + metadata.
pub fn schema_org_to_recipe(
    document: &Value,
    source_label: impl Into<String>,
    now_ms: i64,
) -> Result<SchemaOrgImportResult, MiseError> {
    let report = validate_schema_org_recipe(document);
    if !report.valid {
        let joined = report
            .errors
            .iter()
            .map(|e| format!("{}: {}", e.instance_path, e.message))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(MiseError::InvalidInput(format!(
            "Schema.org Recipe contract validation failed: {joined}"
        )));
    }

    let name = document
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| MiseError::InvalidInput("missing recipe `name`".into()))?;
    let base_servings = parse_recipe_yield(document.get("recipeYield"))?;

    let mut recipe = Recipe::new(name, base_servings, now_ms)?;
    if let Some(desc) = document.get("description").and_then(Value::as_str) {
        let trimmed = desc.trim();
        if !trimmed.is_empty() {
            recipe.subtitle = Some(trimmed.to_string());
        }
    }

    recipe.prep_duration_secs = parse_opt_duration(document, "prepTime")?;
    recipe.cook_duration_secs = parse_opt_duration(document, "cookTime")?;
    recipe.total_duration_secs = parse_opt_duration(document, "totalTime")?;

    if let Some(nut_val) = document.get("nutrition") {
        let profile = parse_nutrition(nut_val)?;
        if !profile.is_empty() {
            recipe.nutrition = Some(profile);
        }
    }

    recipe.ingredients = parse_ingredients(document)?;
    recipe.steps = parse_instructions(document.get("recipeInstructions"))?;

    let collection_names = parse_categories(document.get("recipeCategory"));
    let image_refs = parse_images(document.get("image"));
    if let Some(first_img) = image_refs.first() {
        if let Some(mid) = extract_media_id(first_img) {
            recipe.cover_media_id = Some(mid);
        }
    }

    let source_recipe_id = document
        .get("identifier")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let fingerprint = recipe.content_fingerprint();
    recipe.origin = RecipeOrigin::Imported {
        source_label: source_label.into(),
        source_recipe_id,
        source_content_hash: Some(fingerprint),
    };

    Ok(SchemaOrgImportResult {
        recipe,
        collection_names,
        image_refs,
    })
}

fn nutrition_to_schema_org(nut: &NutritionProfile) -> Value {
    let mut m = Map::new();
    m.insert("@type".into(), json!("NutritionInformation"));
    if let Some(ref s) = nut.serving_size {
        m.insert("servingSize".into(), json!(s));
    }
    if let Some(v) = nut.calories_kcal {
        m.insert("calories".into(), json!(format!("{} kcal", trim_num(v))));
    }
    if let Some(v) = nut.protein_g {
        m.insert("proteinContent".into(), json!(format!("{} g", trim_num(v))));
    }
    if let Some(v) = nut.fat_g {
        m.insert("fatContent".into(), json!(format!("{} g", trim_num(v))));
    }
    if let Some(v) = nut.carbohydrate_g {
        m.insert(
            "carbohydrateContent".into(),
            json!(format!("{} g", trim_num(v))),
        );
    }
    if let Some(v) = nut.sodium_mg {
        m.insert("sodiumContent".into(), json!(format!("{} mg", trim_num(v))));
    }
    Value::Object(m)
}

fn parse_nutrition(val: &Value) -> Result<NutritionProfile, MiseError> {
    let obj = val
        .as_object()
        .ok_or_else(|| MiseError::InvalidInput("nutrition must be an object".into()))?;
    let profile = NutritionProfile {
        serving_size: obj
            .get("servingSize")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned),
        calories_kcal: parse_nutrition_measure(obj.get("calories"), "calories")?,
        protein_g: parse_nutrition_measure(obj.get("proteinContent"), "proteinContent")?,
        fat_g: parse_nutrition_measure(obj.get("fatContent"), "fatContent")?,
        carbohydrate_g: parse_nutrition_measure(
            obj.get("carbohydrateContent"),
            "carbohydrateContent",
        )?,
        sodium_mg: parse_nutrition_measure(obj.get("sodiumContent"), "sodiumContent")?,
    };
    profile.validate()?;
    Ok(profile)
}

fn parse_nutrition_measure(val: Option<&Value>, field: &str) -> Result<Option<f64>, MiseError> {
    let Some(v) = val else {
        return Ok(None);
    };
    if let Some(num) = v.as_f64() {
        return Ok(Some(num));
    }
    let Some(raw) = v.as_str() else {
        return Err(MiseError::InvalidInput(format!(
            "nutrition.{field} must be a number or measurement string"
        )));
    };
    let trimmed = raw.trim();
    let num_prefix: String = trimmed
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let parsed = num_prefix.parse::<f64>().map_err(|_| {
        MiseError::InvalidInput(format!(
            "invalid numeric measure in nutrition.{field}: `{raw}`"
        ))
    })?;
    if trimmed.to_ascii_lowercase().contains("kj") && field == "calories" {
        Ok(Some((parsed / 4.184 * 10.0).round() / 10.0))
    } else {
        Ok(Some(parsed))
    }
}

fn parse_opt_duration(doc: &Value, field: &str) -> Result<Option<u32>, MiseError> {
    match doc.get(field).and_then(Value::as_str) {
        Some(raw) => Ok(Some(parse_iso8601_duration_secs(raw)?)),
        None => Ok(None),
    }
}

fn parse_recipe_yield(val: Option<&Value>) -> Result<f64, MiseError> {
    let Some(v) = val else {
        return Ok(2.0);
    };
    if let Some(n) = v.as_f64() {
        return validate_positive_servings(n);
    }
    if let Some(arr) = v.as_array() {
        if let Some(first) = arr.first() {
            return parse_recipe_yield(Some(first));
        }
        return Ok(2.0);
    }
    if let Some(s) = v.as_str() {
        if let Some(num) = extract_first_positive_number(s) {
            return validate_positive_servings(num);
        }
        return Ok(2.0);
    }
    Ok(2.0)
}

fn validate_positive_servings(n: f64) -> Result<f64, MiseError> {
    if !n.is_finite() || n <= 0.0 {
        return Err(MiseError::InvalidInput(
            "recipeYield must resolve to a positive finite number".into(),
        ));
    }
    Ok(n)
}

fn extract_first_positive_number(s: &str) -> Option<f64> {
    let mut buf = String::new();
    let mut started = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() || (ch == '.' && started) {
            buf.push(ch);
            started = true;
        } else if started {
            break;
        }
    }
    buf.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.0)
}

fn parse_categories(val: Option<&Value>) -> Vec<String> {
    let mut out = Vec::new();
    match val {
        Some(Value::String(s)) => {
            for part in s.split([',', '，']) {
                let t = part.trim();
                if !t.is_empty() && !out.iter().any(|x| x == t) {
                    out.push(t.to_string());
                }
            }
        }
        Some(Value::Array(arr)) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let t = s.trim();
                    if !t.is_empty() && !out.iter().any(|x| x == t) {
                        out.push(t.to_string());
                    }
                }
            }
        }
        _ => {}
    }
    out
}

fn parse_images(val: Option<&Value>) -> Vec<String> {
    let mut out = Vec::new();
    match val {
        Some(Value::String(s)) if !s.trim().is_empty() => out.push(s.trim().to_string()),
        Some(Value::Object(obj)) => {
            if let Some(u) = obj
                .get("url")
                .or_else(|| obj.get("contentUrl"))
                .and_then(Value::as_str)
            {
                if !u.trim().is_empty() {
                    out.push(u.trim().to_string());
                }
            }
        }
        Some(Value::Array(arr)) => {
            for item in arr {
                out.extend(parse_images(Some(item)));
            }
        }
        _ => {}
    }
    out
}
