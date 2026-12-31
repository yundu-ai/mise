//! Natural-language `IngredientLine` parser and round-trip formatter.

use super::amounts::{
    combine_notes, parse_after_name_amount, parse_leading_quantity_line, parse_leading_range,
};
use super::units::{
    CN_QUALITATIVE, EN_LEADING_QUALITATIVE, EN_TRAILING_QUALITATIVE, format_qty,
    is_bare_qualitative_note, is_compact_unit, is_known_unit, is_range_continuation,
    parse_number_prefix, unicode_fraction,
};
use crate::{IngredientLine, MiseError};

/// Parses one natural-language or legacy pipe-formatted ingredient line into an [`IngredientLine`].
pub fn parse_natural_ingredient_line(
    raw: &str,
    position: f64,
) -> Result<IngredientLine, MiseError> {
    let normalized = raw.replace('\u{3000}', " ");
    let mut s = normalized.trim();
    if s.is_empty() {
        return Err(MiseError::InvalidInput(
            "ingredient line must not be empty".into(),
        ));
    }

    s = strip_list_prefix(s);
    if s.is_empty() {
        return Err(MiseError::InvalidInput(
            "ingredient line must not be empty".into(),
        ));
    }

    let (group, rest) = extract_leading_group(s);
    s = rest;
    if s.is_empty() {
        return Err(MiseError::InvalidInput(
            "ingredient name must not be empty".into(),
        ));
    }

    if s.contains('|') || s.contains('｜') {
        return parse_pipe_line(s, group, position);
    }

    let (body, paren_note) = extract_trailing_parens(s);

    if let Some((phrase, name)) = parse_leading_qualitative(body) {
        return build_line(
            name,
            group,
            None,
            None,
            combine_notes(Some(phrase), paren_note),
            position,
        );
    }

    if let Some((range_note, name)) = parse_leading_range(body) {
        return build_line(
            name,
            group,
            None,
            None,
            combine_notes(Some(range_note), paren_note),
            position,
        );
    }

    if let Some(parsed) = parse_leading_quantity_line(body)? {
        let note = combine_notes(parsed.note, paren_note);
        return build_line(
            parsed.name,
            group,
            Some(parsed.qty),
            parsed.unit,
            note,
            position,
        );
    }

    if let Some((name, qual)) = parse_trailing_qualitative(body) {
        return build_line(
            name,
            group,
            None,
            None,
            combine_notes(Some(qual), paren_note),
            position,
        );
    }

    if let Some(parsed) = parse_after_name_amount(body)? {
        let note = combine_notes(parsed.note, paren_note);
        return build_line(parsed.name, group, parsed.qty, parsed.unit, note, position);
    }

    if let Some((name, after)) = split_colon_pair(body) {
        return build_line(
            name.to_string(),
            group,
            None,
            None,
            combine_notes(Some(after.to_string()), paren_note),
            position,
        );
    }

    build_line(body.to_string(), group, None, None, paren_note, position)
}

/// Formats an [`IngredientLine`] into clean natural text without pipes that round-trips through
/// [`parse_natural_ingredient_line`].
pub fn format_natural_ingredient_line(line: &IngredientLine) -> String {
    let mut out = line.name.trim().to_string();
    let note = line
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty());

    if let Some(qty) = line.quantity {
        out.push(' ');
        out.push_str(&format_qty(qty));
        if let Some(unit) = line
            .unit
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty())
        {
            if is_compact_unit(unit)
                || (!is_known_unit(unit) && !unit.contains(char::is_whitespace))
            {
                out.push_str(unit);
            } else {
                out.push(' ');
                out.push_str(unit);
            }
        }
        if let Some(n) = note {
            out.push(' ');
            out.push_str(n);
        }
    } else if let Some(n) = note {
        if is_bare_qualitative_note(n) {
            out.push(' ');
            out.push_str(n);
        } else {
            out.push_str(&format!(" ({n})"));
        }
    }
    out
}

fn build_line(
    name: String,
    group: Option<String>,
    qty: Option<f64>,
    unit: Option<String>,
    note: Option<String>,
    position: f64,
) -> Result<IngredientLine, MiseError> {
    let mut line = IngredientLine::new(name, position)?;
    if let Some(g) = group {
        line = line.with_group(g);
    }
    if let Some(q) = qty {
        line = line.with_amount(q, unit.unwrap_or_default())?;
    }
    if let Some(n) = note {
        line = line.with_note(n);
    }
    Ok(line)
}

fn parse_pipe_line(
    s: &str,
    group: Option<String>,
    position: f64,
) -> Result<IngredientLine, MiseError> {
    let mut parts = s.splitn(3, ['|', '｜']).map(str::trim);
    let name = parts.next().unwrap_or("");
    let amount_col = parts.next().filter(|p| !p.is_empty());
    let note_col = parts
        .next()
        .filter(|p| !p.is_empty())
        .map(ToOwned::to_owned);

    let mut qty = None;
    let mut unit = None;
    let mut extra_note = None;

    if let Some(col) = amount_col {
        if let Some(stripped) = col.strip_prefix('-')
            && stripped
                .trim_start()
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        {
            return Err(MiseError::InvalidInput(
                "ingredient quantity must be positive and finite".into(),
            ));
        }
        if let Some((q, rest)) = parse_number_prefix(col)? {
            if is_range_continuation(rest) {
                extra_note = Some(col.to_string());
            } else {
                let u = rest.trim();
                if u.starts_with('/') || u.starts_with(',') || u.starts_with('-') {
                    return Err(MiseError::InvalidInput(format!(
                        "invalid ingredient amount `{col}`"
                    )));
                }
                qty = Some(q);
                unit = (!u.is_empty()).then(|| u.to_string());
            }
        } else {
            extra_note = Some(col.to_string());
        }
    }

    build_line(
        name.to_string(),
        group,
        qty,
        unit,
        combine_notes(extra_note, note_col),
        position,
    )
}

fn strip_list_prefix(mut s: &str) -> &str {
    for _ in 0..2 {
        let prev = s;
        s = s.trim_start();
        for b in ['•', '·', '▪', '▸', '○', '●', '√', '✓', '☐', '*'] {
            if let Some(rest) = s.strip_prefix(b) {
                s = rest.trim_start();
            }
        }
        for dash in ['-', '—', '–'] {
            if let Some(rest) = s.strip_prefix(dash)
                && rest.starts_with(char::is_whitespace)
            {
                s = rest.trim_start();
            }
        }
        if let Some(rest) = strip_numbered_prefix(s) {
            s = rest.trim_start();
        }
        if s == prev {
            break;
        }
    }
    s.trim()
}

fn strip_numbered_prefix(s: &str) -> Option<&str> {
    for (open, close) in [('(', ')'), ('（', '）')] {
        if let Some(rest) = s.strip_prefix(open)
            && let Some((digits, after)) = rest.split_once(close)
            && !digits.is_empty()
            && digits.len() <= 3
            && digits.bytes().all(|b| b.is_ascii_digit())
        {
            let trimmed = after.trim_start();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    let digit_end = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_end == 0 || digit_end > 3 {
        return None;
    }
    let after = &s[digit_end..];
    for sep in [". ", "、", ") ", "）"] {
        if let Some(rest) = after.strip_prefix(sep) {
            return (!rest.trim().is_empty()).then_some(rest);
        }
    }
    None
}

fn extract_leading_group(s: &str) -> (Option<String>, &str) {
    for (open, close) in [('[', ']'), ('【', '】')] {
        if let Some(rest) = s.strip_prefix(open)
            && let Some((g, after)) = rest.split_once(close)
        {
            let gt = g.trim();
            let at = after.trim();
            if !gt.is_empty() && !at.is_empty() {
                return (Some(gt.to_string()), at);
            }
        }
    }
    (None, s)
}

fn extract_trailing_parens(s: &str) -> (&str, Option<String>) {
    for (open, close) in [('(', ')'), ('（', '）')] {
        if let Some(without_close) = s.strip_suffix(close)
            && let Some((head, inner)) = without_close.rsplit_once(open)
        {
            let h = head.trim();
            let n = inner.trim();
            if !h.is_empty() && !n.is_empty() {
                return (h, Some(n.to_string()));
            }
        }
    }
    (s, None)
}

fn parse_leading_qualitative(body: &str) -> Option<(String, String)> {
    let lower = body.to_ascii_lowercase();
    for prefix in EN_LEADING_QUALITATIVE {
        if lower.starts_with(prefix) {
            let name = body[prefix.len()..].trim();
            if !name.is_empty() {
                let raw_phrase = body[..prefix.len()].trim();
                let phrase = raw_phrase
                    .strip_suffix(" of")
                    .or_else(|| raw_phrase.strip_suffix(" OF"))
                    .unwrap_or(raw_phrase);
                return Some((phrase.to_string(), name.to_string()));
            }
        }
    }
    for prefix in CN_QUALITATIVE {
        if let Some(rest) = body.strip_prefix(prefix) {
            let name = rest.trim_start_matches([' ', ':', '：']);
            if !name.is_empty() {
                return Some(((*prefix).to_string(), name.to_string()));
            }
        }
    }
    None
}

fn parse_trailing_qualitative(body: &str) -> Option<(String, String)> {
    let lower = body.to_ascii_lowercase();
    for suffix in EN_TRAILING_QUALITATIVE {
        if lower.ends_with(suffix) && body.len() > suffix.len() {
            let head = &body[..body.len() - suffix.len()];
            if head.ends_with(char::is_whitespace) || head.ends_with([',', '，']) {
                let name = head.trim().trim_end_matches([',', '，', ':', '：']).trim();
                if !name.is_empty() {
                    let orig = body[body.len() - suffix.len()..].trim();
                    return Some((name.to_string(), orig.to_string()));
                }
            }
        }
    }
    for suffix in CN_QUALITATIVE {
        if let Some(head) = body.strip_suffix(suffix) {
            let name = head.trim().trim_end_matches([':', '：', ',', '，']).trim();
            if !name.is_empty() && !has_embedded_digit(name) {
                return Some((name.to_string(), (*suffix).to_string()));
            }
        }
    }
    None
}

fn has_embedded_digit(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_ascii_digit() || unicode_fraction(c).is_some())
}

fn split_colon_pair(s: &str) -> Option<(&str, &str)> {
    for sep in ['：', ':'] {
        if let Some((a, b)) = s.split_once(sep) {
            let at = a.trim();
            let bt = b.trim();
            if !at.is_empty() && !bt.is_empty() {
                return Some((at, bt));
            }
        }
    }
    None
}
