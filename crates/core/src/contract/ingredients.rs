//! Dual-state `IngredientLine` & `CookStep` parsing/formatting for Schema.org JSON-LD.

use serde_json::Value;

use crate::{CookStep, IngredientLine, MediaId, MiseError, parse_iso8601_duration_secs};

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
    let mut s = raw.trim();
    if s.is_empty() {
        return Ok(None);
    }
    let mut group = None;
    if let Some(rest) = s.strip_prefix('[') {
        if let Some((g, after)) = rest.split_once(']') {
            let gt = g.trim();
            if !gt.is_empty() {
                group = Some(gt.to_string());
            }
            s = after.trim();
        }
    }

    let (body, note) = extract_trailing_note(s);
    if let Some((qty, unit, name)) = parse_leading_quantity(body) {
        let mut line = IngredientLine::new(name, position)?.with_amount(qty, unit)?;
        if let Some(g) = group {
            line = line.with_group(g);
        }
        if let Some(n) = note {
            line = line.with_note(n);
        }
        return Ok(Some(line));
    }

    if let Some((name, qty, unit)) = parse_trailing_quantity(body) {
        let mut line = IngredientLine::new(name, position)?.with_amount(qty, unit)?;
        if let Some(g) = group {
            line = line.with_group(g);
        }
        if let Some(n) = note {
            line = line.with_note(n);
        }
        return Ok(Some(line));
    }

    let (name, extra_note) = split_non_numeric(body);
    let mut line = IngredientLine::new(name, position)?;
    if let Some(g) = group {
        line = line.with_group(g);
    }
    let combined_note = match (extra_note, note) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    if let Some(n) = combined_note {
        line = line.with_note(n);
    }
    Ok(Some(line))
}

fn extract_trailing_note(s: &str) -> (&str, Option<String>) {
    for (open, close) in [('(', ')'), ('（', '）')] {
        if let Some(without_close) = s.strip_suffix(close) {
            if let Some((head, inner)) = without_close.rsplit_once(open) {
                let h = head.trim();
                let n = inner.trim();
                if !h.is_empty() && !n.is_empty() {
                    return (h, Some(n.to_string()));
                }
            }
        }
    }
    (s, None)
}

fn parse_leading_quantity(body: &str) -> Option<(f64, String, String)> {
    let mut idx = 0;
    for (byte_i, ch) in body.char_indices() {
        if ch.is_ascii_digit() || ch == '.' {
            idx = byte_i + ch.len_utf8();
        } else {
            break;
        }
    }
    if idx == 0 {
        return None;
    }
    let qty: f64 = body[..idx].parse().ok()?;
    if !qty.is_finite() || qty <= 0.0 {
        return None;
    }
    let rest = body[idx..].trim();
    if rest.is_empty() {
        return None;
    }
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() >= 2 && is_known_unit(parts[0]) {
        Some((qty, parts[0].to_string(), parts[1..].join(" ")))
    } else {
        Some((qty, String::new(), rest.to_string()))
    }
}

fn parse_trailing_quantity(body: &str) -> Option<(String, f64, String)> {
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.len() < 2 {
        return None;
    }
    let last = tokens[tokens.len() - 1];
    if let Some((q, u)) = split_num_and_unit(last) {
        let name = tokens[..tokens.len() - 1].join(" ");
        if !name.is_empty() {
            return Some((name, q, u));
        }
    }
    if tokens.len() >= 3 {
        if let Ok(q) = tokens[tokens.len() - 2].parse::<f64>() {
            if q.is_finite() && q > 0.0 {
                let name = tokens[..tokens.len() - 2].join(" ");
                let unit = tokens[tokens.len() - 1].to_string();
                if !name.is_empty() {
                    return Some((name, q, unit));
                }
            }
        }
    }
    None
}

fn split_num_and_unit(token: &str) -> Option<(f64, String)> {
    let mut idx = 0;
    for (byte_i, ch) in token.char_indices() {
        if ch.is_ascii_digit() || ch == '.' {
            idx = byte_i + ch.len_utf8();
        } else {
            break;
        }
    }
    if idx == 0 {
        return None;
    }
    let q: f64 = token[..idx].parse().ok()?;
    if !q.is_finite() || q <= 0.0 {
        return None;
    }
    Some((q, token[idx..].trim().to_string()))
}

fn split_non_numeric(body: &str) -> (String, Option<String>) {
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.len() >= 2 {
        let last = tokens[tokens.len() - 1];
        if matches!(last, "适量" | "少许" | "若干" | "按需") {
            return (tokens[..tokens.len() - 1].join(" "), Some(last.to_string()));
        }
    }
    (body.to_string(), None)
}

fn is_known_unit(token: &str) -> bool {
    matches!(
        token.to_ascii_lowercase().as_str(),
        "g" | "kg"
            | "mg"
            | "ml"
            | "l"
            | "tsp"
            | "tbsp"
            | "cup"
            | "cups"
            | "oz"
            | "lb"
            | "lbs"
            | "pcs"
            | "clove"
            | "cloves"
            | "克"
            | "千克"
            | "公斤"
            | "斤"
            | "两"
            | "毫升"
            | "升"
            | "勺"
            | "汤匙"
            | "茶匙"
            | "个"
            | "只"
            | "根"
            | "片"
            | "块"
            | "瓣"
            | "颗"
            | "袋"
            | "包"
            | "盒"
            | "瓶"
            | "把"
    )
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
