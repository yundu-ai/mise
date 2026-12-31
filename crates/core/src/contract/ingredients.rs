//! Dual-state `IngredientLine` & `CookStep` parsing/formatting for Schema.org JSON-LD.

use serde_json::Value;

use crate::{
    CookStep, IngredientLine, MediaId, MiseError, parse_iso8601_duration_secs,
    parse_natural_ingredient_line,
};

pub(super) fn extract_media_id(raw: &str) -> Option<MediaId> {
    let candidate = raw.strip_prefix("media/").unwrap_or(raw);
    MediaId::parse(candidate).ok()
}

pub(super) fn parse_ingredients(doc: &Value) -> Result<Vec<IngredientLine>, MiseError> {
    if let Some(arr) = doc.get("x-mise-ingredients").and_then(Value::as_array) {
        let mut lines = Vec::with_capacity(arr.len());
        for (idx, item) in arr.iter().enumerate() {
            let name = item.get("name").and_then(Value::as_str).ok_or_else(|| {
                MiseError::InvalidInput("x-mise-ingredients item missing name".into())
            })?;
            let mut line = IngredientLine::new(name, (idx as f64 + 1.0) * 100.0)?;
            if let Some(g) = item.get("group").and_then(Value::as_str) {
                line = line.with_group(g);
            }
            if let Some(q) = item.get("quantity").and_then(Value::as_f64) {
                let unit = item.get("unit").and_then(Value::as_str).unwrap_or("");
                line = line.with_amount(q, unit)?;
            }
            if let Some(n) = item.get("note").and_then(Value::as_str) {
                line = line.with_note(n);
            }
            lines.push(line);
        }
        return Ok(lines);
    }

    let Some(arr) = doc.get("recipeIngredient").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut lines = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let Some(raw) = item.as_str() else {
            continue;
        };
        if let Some(line) = parse_ingredient_string(raw, (idx as f64 + 1.0) * 100.0)? {
            lines.push(line);
        }
    }
    Ok(lines)
}

pub(super) fn parse_instructions(val: Option<&Value>) -> Result<Vec<CookStep>, MiseError> {
    let mut steps = Vec::new();
    let Some(v) = val else {
        return Ok(steps);
    };
    match v {
        Value::String(text) => {
            for line in text.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let pos = (steps.len() as f64 + 1.0) * 100.0;
                    steps.push(CookStep::new(trimmed, pos)?);
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                append_instruction_item(item, &mut steps)?;
            }
        }
        _ => {}
    }
    Ok(steps)
}

pub(super) fn format_ingredient_text(line: &IngredientLine) -> String {
    let mut parts = Vec::new();
    if let Some(ref g) = line.group {
        parts.push(format!("[{g}]"));
    }
    if let Some(q) = line.quantity {
        parts.push(trim_num(q));
        if let Some(ref u) = line.unit {
            parts.push(u.clone());
        }
    }
    parts.push(line.name.clone());
    let mut s = parts.join(" ");
    if let Some(ref n) = line.note {
        s.push_str(&format!(" ({n})"));
    }
    s
}

pub(super) fn trim_num(v: f64) -> String {
    if (v.fract()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v}")
    }
}

fn parse_ingredient_string(raw: &str, position: f64) -> Result<Option<IngredientLine>, MiseError> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(parse_natural_ingredient_line(raw, position)?))
}

fn append_instruction_item(item: &Value, out: &mut Vec<CookStep>) -> Result<(), MiseError> {
    match item {
        Value::String(s) => {
            let t = s.trim();
            if !t.is_empty() {
                let pos = (out.len() as f64 + 1.0) * 100.0;
                out.push(CookStep::new(t, pos)?);
            }
        }
        Value::Object(obj) => {
            let kind = obj
                .get("@type")
                .and_then(Value::as_str)
                .unwrap_or("HowToStep");
            if kind == "HowToSection" {
                let section_prefix = obj
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                if let Some(list) = obj.get("itemListElement").and_then(Value::as_array) {
                    for sub in list {
                        let start_idx = out.len();
                        append_instruction_item(sub, out)?;
                        if let Some(prefix) = section_prefix {
                            for step in &mut out[start_idx..] {
                                if !step.instruction.starts_with('[') {
                                    step.instruction = format!("[{prefix}] {}", step.instruction);
                                }
                            }
                        }
                    }
                }
            } else if let Some(text) = obj.get("text").and_then(Value::as_str) {
                let pos = (out.len() as f64 + 1.0) * 100.0;
                let mut step = CookStep::new(text, pos)?;
                if let Some(dur_str) = obj
                    .get("performTime")
                    .or_else(|| obj.get("totalTime"))
                    .and_then(Value::as_str)
                {
                    let secs = parse_iso8601_duration_secs(dur_str)?;
                    step = step.with_duration_secs(secs)?;
                }
                if let Some(img) = obj.get("image").and_then(Value::as_str) {
                    if let Some(mid) = extract_media_id(img) {
                        step = step.with_media(mid);
                    }
                }
                out.push(step);
            }
        }
        _ => {}
    }
    Ok(())
}
