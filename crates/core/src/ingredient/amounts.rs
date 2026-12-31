//! Numeric, fractional, range, and after-name amount extraction for natural ingredient lines.

use super::units::{
    cn_numeral, consume_numeric_range, is_cjk, is_range_continuation, match_after_name_unit,
    match_known_unit_token, match_unit_prefix, parse_cn_range_prefix,
    parse_leading_cn_numeral_amount, parse_number_prefix_allowing_zero, unicode_fraction,
};
use crate::MiseError;

pub(super) struct ParsedAmountLine {
    pub name: String,
    pub qty: Option<f64>,
    pub unit: Option<String>,
    pub note: Option<String>,
}

pub(super) struct LeadingQtyLine {
    pub name: String,
    pub qty: f64,
    pub unit: Option<String>,
    pub note: Option<String>,
}

pub(super) fn parse_leading_range(body: &str) -> Option<(String, String)> {
    if let Some(rest) = body.strip_prefix('约')
        && rest
            .trim_start()
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || unicode_fraction(c).is_some())
    {
        let mut parts = body.splitn(2, char::is_whitespace);
        let first = parts.next()?;
        let tail = parts.next()?.trim();
        if !tail.is_empty() {
            if let Some((_, after_u)) = match_known_unit_token(tail)
                && !after_u.is_empty()
            {
                let offset = body.len() - after_u.len();
                return Some((body[..offset].trim().to_string(), after_u.to_string()));
            }
            return Some((first.to_string(), tail.to_string()));
        }
    }
    let first = body.chars().next()?;
    if !first.is_ascii_digit() && unicode_fraction(first).is_none() {
        return None;
    }
    let (range_end, after_range) = consume_numeric_range(body)?;
    let (unit_opt, remainder) = match_unit_prefix(after_range);
    let name = remainder.trim();
    if name.is_empty() {
        return None;
    }
    let consumed = if let Some(u) = unit_opt {
        let lead_ws = after_range.len() - after_range.trim_start().len();
        range_end + lead_ws + u.len()
    } else {
        range_end
    };
    Some((body[..consumed].trim().to_string(), name.to_string()))
}

pub(super) fn parse_leading_quantity_line(body: &str) -> Result<Option<LeadingQtyLine>, MiseError> {
    if let Some(stripped) = body.strip_prefix('-')
        && stripped.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return Err(MiseError::InvalidInput(
            "ingredient quantity must be positive and finite".into(),
        ));
    }

    if let Some((qty, after_num)) = parse_number_prefix_allowing_zero(body)? {
        if is_range_continuation(after_num) {
            return Ok(None);
        }
        let (unit, rest) = match_unit_prefix(after_num);
        if qty <= 0.0 {
            if unit.is_some() || after_num.starts_with(char::is_whitespace) {
                return Err(MiseError::InvalidInput(
                    "ingredient quantity must be positive and finite".into(),
                ));
            }
            return Ok(None);
        }
        if unit.is_none() && !after_num.starts_with(char::is_whitespace) {
            return Ok(None);
        }
        let rest = rest.trim();
        if !rest.is_empty() {
            let (name, note) = split_name_and_note(rest);
            if !name.is_empty() {
                return Ok(Some(LeadingQtyLine {
                    name,
                    qty,
                    unit,
                    note,
                }));
            }
        }
    }

    if let Some((qty, unit, rest)) = parse_leading_cn_numeral_amount(body) {
        let rest = rest.trim();
        if !rest.is_empty() {
            let (name, note) = split_name_and_note(rest);
            if !name.is_empty() {
                return Ok(Some(LeadingQtyLine {
                    name,
                    qty,
                    unit: Some(unit),
                    note,
                }));
            }
        }
    }

    Ok(None)
}

pub(super) fn parse_after_name_amount(body: &str) -> Result<Option<ParsedAmountLine>, MiseError> {
    let mut prev_char: Option<char> = None;
    for (idx, ch) in body.char_indices() {
        let at_sep = matches!(prev_char, Some(c) if c.is_whitespace() || matches!(c, ':' | '：'));
        let cjk_to_digit = prev_char.is_some_and(is_cjk)
            && (ch.is_ascii_digit() || unicode_fraction(ch).is_some());

        if idx > 0 && (at_sep || cjk_to_digit) {
            let slice = &body[idx..];
            let name_raw = body[..idx]
                .trim()
                .trim_end_matches([':', '：', ',', '，'])
                .trim();
            if !name_raw.is_empty()
                && let Some(found) = try_parse_amount_tail(name_raw, slice, at_sep)?
            {
                return Ok(Some(found));
            }
        }

        if idx > 0 && prev_char.is_some_and(|c| is_cjk(c) && cn_numeral(c).is_none()) {
            let slice = &body[idx..];
            let name_raw = body[..idx].trim();
            if !name_raw.is_empty()
                && let Some(found) = try_parse_attached_cn_tail(name_raw, slice)
            {
                return Ok(Some(found));
            }
        }
        prev_char = Some(ch);
    }
    Ok(None)
}

fn try_parse_amount_tail(
    name: &str,
    slice: &str,
    at_sep: bool,
) -> Result<Option<ParsedAmountLine>, MiseError> {
    if slice.starts_with('约')
        && slice['约'.len_utf8()..]
            .trim_start()
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || unicode_fraction(c).is_some())
    {
        return Ok(Some(ParsedAmountLine {
            name: name.to_string(),
            qty: None,
            unit: None,
            note: Some(slice.trim().to_string()),
        }));
    }
    if let Some(stripped) = slice.strip_prefix('-')
        && stripped.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return Err(MiseError::InvalidInput(
            "ingredient quantity must be positive and finite".into(),
        ));
    }
    if consume_numeric_range(slice).is_some() {
        return Ok(Some(ParsedAmountLine {
            name: name.to_string(),
            qty: None,
            unit: None,
            note: Some(slice.trim().to_string()),
        }));
    }
    if let Some((qty, after_num)) = parse_number_prefix_allowing_zero(slice)? {
        if qty <= 0.0 {
            return Err(MiseError::InvalidInput(
                "ingredient quantity must be positive and finite".into(),
            ));
        }
        let (unit, rest) = match_after_name_unit(after_num);
        return Ok(Some(ParsedAmountLine {
            name: name.to_string(),
            qty: Some(qty),
            unit,
            note: clean_trailing_note(rest),
        }));
    }
    if at_sep {
        if let Some((range_note, rest)) = parse_cn_range_prefix(slice) {
            return Ok(Some(ParsedAmountLine {
                name: name.to_string(),
                qty: None,
                unit: None,
                note: combine_notes(Some(range_note), clean_trailing_note(rest)),
            }));
        }
        if let Some((qty, unit, rest)) = parse_leading_cn_numeral_amount(slice) {
            return Ok(Some(ParsedAmountLine {
                name: name.to_string(),
                qty: Some(qty),
                unit: Some(unit),
                note: clean_trailing_note(rest),
            }));
        }
    }
    Ok(None)
}

fn try_parse_attached_cn_tail(name: &str, slice: &str) -> Option<ParsedAmountLine> {
    if let Some((range_note, rest)) = parse_cn_range_prefix(slice)
        && (rest.is_empty()
            || rest.starts_with(char::is_whitespace)
            || rest.starts_with([',', '，']))
    {
        return Some(ParsedAmountLine {
            name: name.to_string(),
            qty: None,
            unit: None,
            note: combine_notes(Some(range_note), clean_trailing_note(rest)),
        });
    }
    if let Some((qty, unit, rest)) = parse_leading_cn_numeral_amount(slice)
        && (rest.is_empty()
            || rest.starts_with(char::is_whitespace)
            || rest.starts_with([',', '，']))
    {
        return Some(ParsedAmountLine {
            name: name.to_string(),
            qty: Some(qty),
            unit: Some(unit),
            note: clean_trailing_note(rest),
        });
    }
    None
}

fn split_name_and_note(s: &str) -> (String, Option<String>) {
    for sep in [',', '，'] {
        if let Some((head, tail)) = s.split_once(sep) {
            let h = head.trim();
            let t = tail.trim();
            if !h.is_empty() && !t.is_empty() {
                return (h.to_string(), Some(t.to_string()));
            }
        }
    }
    if s.chars().next().is_some_and(is_cjk)
        && let Some((head, tail)) = s.split_once(char::is_whitespace)
    {
        let h = head.trim();
        let t = tail.trim();
        if !h.is_empty() && !t.is_empty() {
            return (h.to_string(), Some(t.to_string()));
        }
    }
    (s.trim().to_string(), None)
}

pub(super) fn clean_trailing_note(s: &str) -> Option<String> {
    let trimmed = s
        .trim()
        .trim_start_matches([',', '，', ';', '；', '/', '、'])
        .trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

pub(super) fn combine_notes(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (Some(x), Some(y)) if !x.is_empty() && !y.is_empty() => Some(format!("{x} {y}")),
        (Some(x), _) if !x.is_empty() => Some(x),
        (_, Some(y)) if !y.is_empty() => Some(y),
        _ => None,
    }
}
