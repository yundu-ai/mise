//! Cooking units, qualitative phrases, fraction/decimal/Chinese-numeral parsing, and formatting.

use crate::MiseError;

pub(super) const KNOWN_UNITS: &[&str] = &[
    "tablespoons",
    "tablespoon",
    "teaspoons",
    "teaspoon",
    "kilograms",
    "kilogram",
    "milliliters",
    "milliliter",
    "millilitres",
    "millilitre",
    "grams",
    "gram",
    "liters",
    "liter",
    "litres",
    "litre",
    "cloves",
    "clove",
    "slices",
    "slice",
    "stalks",
    "stalk",
    "sprigs",
    "sprig",
    "bunches",
    "bunch",
    "heads",
    "head",
    "pieces",
    "piece",
    "sticks",
    "stick",
    "fillets",
    "fillet",
    "bottles",
    "bottle",
    "packs",
    "pack",
    "boxes",
    "box",
    "pints",
    "pint",
    "quarts",
    "quart",
    "tbsp",
    "cups",
    "cup",
    "tsp",
    "lbs",
    "lb",
    "pcs",
    "pc",
    "pkg",
    "cans",
    "can",
    "bags",
    "bag",
    "jars",
    "jar",
    "oz",
    "kg",
    "mg",
    "ml",
    "dl",
    "cl",
    "pt",
    "qt",
    "gal",
    "g",
    "l",
    "千克",
    "公斤",
    "毫升",
    "大勺",
    "小勺",
    "汤匙",
    "茶匙",
    "大匙",
    "小匙",
    "调羹",
    "瓷勺",
    "饭勺",
    "克",
    "斤",
    "两",
    "升",
    "勺",
    "匙",
    "杯",
    "碗",
    "个",
    "只",
    "根",
    "条",
    "片",
    "块",
    "瓣",
    "颗",
    "粒",
    "段",
    "朵",
    "棵",
    "捆",
    "把",
    "束",
    "头",
    "张",
    "盒",
    "袋",
    "包",
    "瓶",
    "罐",
    "听",
    "支",
    "枚",
    "尾",
    "副",
    "盘",
    "份",
    "滴",
];

pub(super) const CN_QUALITATIVE: &[&str] = &[
    "现磨少许",
    "现磨适量",
    "一小撮",
    "一点点",
    "少许",
    "适量",
    "少量",
    "酌量",
    "若干",
    "按需",
    "一撮",
    "几滴",
    "一点",
    "一丢丢",
];

pub(super) const EN_TRAILING_QUALITATIVE: &[&str] = &[
    "grated to taste",
    "freshly ground, to taste",
    "freshly ground to taste",
    "a few drops",
    "for garnish",
    "for serving",
    "to taste",
    "as needed",
    "a pinch",
    "pinch",
    "optional",
];

pub(super) const EN_LEADING_QUALITATIVE: &[&str] = &[
    "a few drops of ",
    "a pinch of ",
    "a dash of ",
    "a splash of ",
    "a handful of ",
    "pinch of ",
    "dash of ",
    "splash of ",
    "handful of ",
];

pub(super) fn parse_number_prefix(s: &str) -> Result<Option<(f64, &str)>, MiseError> {
    let Some((q, rest)) = parse_number_prefix_allowing_zero(s)? else {
        return Ok(None);
    };
    if q <= 0.0 {
        return Err(MiseError::InvalidInput(
            "ingredient quantity must be positive and finite".into(),
        ));
    }
    Ok(Some((q, rest)))
}

pub(super) fn parse_number_prefix_allowing_zero(s: &str) -> Result<Option<(f64, &str)>, MiseError> {
    let Some(first) = s.chars().next() else {
        return Ok(None);
    };
    if let Some(frac) = unicode_fraction(first) {
        return Ok(Some((frac, &s[first.len_utf8()..])));
    }
    if !first.is_ascii_digit() {
        return Ok(None);
    }

    let mut end = 0;
    let mut saw_dot = false;
    for (i, ch) in s.char_indices() {
        if ch.is_ascii_digit() {
            end = i + 1;
        } else if ch == '.'
            && !saw_dot
            && s[i + 1..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        {
            saw_dot = true;
            end = i + 1;
        } else {
            break;
        }
    }
    let base: f64 = s[..end]
        .parse()
        .map_err(|_| MiseError::InvalidInput(format!("invalid number `{}`", &s[..end])))?;
    let after_base = &s[end..];

    // ASCII fraction: "1/2"
    if !saw_dot && let Some(rest) = after_base.strip_prefix('/') {
        if let Some((denom, tail)) = parse_uint_prefix(rest) {
            if denom == 0 {
                return Err(MiseError::InvalidInput(
                    "fraction denominator must be positive".into(),
                ));
            }
            return Ok(Some((base / (denom as f64), tail)));
        }
    }

    // Attached unicode fraction: "1½"
    if !saw_dot && let Some(c) = after_base.chars().next() {
        if let Some(frac) = unicode_fraction(c) {
            return Ok(Some((base + frac, &after_base[c.len_utf8()..])));
        }
    }

    // Mixed fraction with space: "1 1/2" or "1 ½"
    if !saw_dot && after_base.starts_with(char::is_whitespace) {
        let trimmed = after_base.trim_start();
        if let Some(c) = trimmed.chars().next()
            && let Some(frac) = unicode_fraction(c)
        {
            return Ok(Some((base + frac, &trimmed[c.len_utf8()..])));
        }
        if let Some((num, after_num)) = parse_uint_prefix(trimmed)
            && let Some(after_slash) = after_num.strip_prefix('/')
            && let Some((denom, rest)) = parse_uint_prefix(after_slash)
        {
            if denom == 0 {
                return Err(MiseError::InvalidInput(
                    "fraction denominator must be positive".into(),
                ));
            }
            return Ok(Some((base + (num as f64) / (denom as f64), rest)));
        }
    }

    Ok(Some((base, after_base)))
}

fn parse_uint_prefix(s: &str) -> Option<(u64, &str)> {
    let end = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if end == 0 {
        return None;
    }
    Some((s[..end].parse::<u64>().ok()?, &s[end..]))
}

pub(super) fn consume_numeric_range(s: &str) -> Option<(usize, &str)> {
    let (_, after_first) = parse_number_prefix_allowing_zero(s).ok()??;
    let first_len = s.len() - after_first.len();
    let sep_rest = strip_range_separator(after_first)?;
    let (_, after_second) = parse_number_prefix_allowing_zero(sep_rest).ok()??;
    let total = s.len() - after_second.len();
    (total > first_len).then_some((total, after_second))
}

pub(super) fn is_range_continuation(after_first: &str) -> bool {
    strip_range_separator(after_first).is_some_and(|rest| {
        rest.chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || unicode_fraction(c).is_some())
    })
}

fn strip_range_separator(s: &str) -> Option<&str> {
    let t = s.trim_start();
    for sep in ["-", "~", "～", "—", "–", "到", "至"] {
        if let Some(rest) = t.strip_prefix(sep) {
            return Some(rest.trim_start());
        }
    }
    if s.starts_with(char::is_whitespace) {
        let lower = t.to_ascii_lowercase();
        for word in ["to ", "or "] {
            if lower.starts_with(word) {
                return Some(t[word.len()..].trim_start());
            }
        }
    }
    None
}

pub(super) fn match_unit_prefix(after_num: &str) -> (Option<String>, &str) {
    if !after_num.starts_with(char::is_whitespace) {
        if let Some((u, rest)) = match_attached_unit(after_num) {
            return (Some(u), rest);
        }
        return (None, after_num);
    }
    let trimmed = after_num.trim_start();
    if let Some((u, rest)) = match_known_unit_token(trimmed)
        && !rest.is_empty()
    {
        return (Some(u), rest);
    }
    (None, trimmed)
}

pub(super) fn match_after_name_unit(after_num: &str) -> (Option<String>, &str) {
    if !after_num.starts_with(char::is_whitespace) {
        if let Some((u, rest)) = match_attached_unit(after_num) {
            return (Some(u), rest);
        }
        let tok_end = after_num
            .find(|c: char| c.is_whitespace() || matches!(c, ',' | '，' | ';' | '；'))
            .unwrap_or(after_num.len());
        if tok_end > 0 {
            let tok = &after_num[..tok_end];
            if !tok.chars().any(|c| c.is_ascii_digit()) {
                return (Some(tok.to_string()), &after_num[tok_end..]);
            }
        }
        return (None, after_num);
    }
    let trimmed = after_num.trim_start();
    if let Some((u, rest)) = match_known_unit_token(trimmed) {
        return (Some(u), rest);
    }
    (None, trimmed)
}

fn match_attached_unit(s: &str) -> Option<(String, &str)> {
    let lower = s.to_ascii_lowercase();
    for &unit in KNOWN_UNITS {
        if unit.is_ascii() {
            if lower.starts_with(unit) {
                let after = &s[unit.len()..];
                let boundary = after.is_empty()
                    || after.starts_with(|c: char| {
                        c.is_whitespace()
                            || matches!(c, ',' | '，' | ';' | '；' | '(' | '（')
                            || !c.is_ascii()
                    });
                if boundary {
                    return Some((s[..unit.len()].to_string(), after));
                }
            }
        } else if let Some(after) = s.strip_prefix(unit) {
            return Some((unit.to_string(), after));
        }
    }
    None
}

pub(super) fn match_known_unit_token(s: &str) -> Option<(String, &str)> {
    let tok_end = s
        .find(|c: char| c.is_whitespace() || matches!(c, ',' | '，' | ';' | '；'))
        .unwrap_or(s.len());
    if tok_end == 0 {
        return None;
    }
    let stripped = s[..tok_end].trim_end_matches('.');
    is_known_unit(stripped).then(|| (stripped.to_string(), s[tok_end..].trim_start()))
}

pub(super) fn parse_leading_cn_numeral_amount(s: &str) -> Option<(f64, String, &str)> {
    let first = s.chars().next()?;
    let qty = cn_numeral(first)?;
    let after_num = &s[first.len_utf8()..];
    if after_num.chars().next().and_then(cn_numeral).is_some() {
        return None;
    }
    let after_ws = after_num.trim_start();
    for &unit in KNOWN_UNITS {
        if !unit.is_ascii()
            && let Some(rest) = after_ws.strip_prefix(unit)
        {
            return Some((qty, unit.to_string(), rest));
        }
    }
    None
}

pub(super) fn parse_cn_range_prefix(s: &str) -> Option<(String, &str)> {
    let mut chars = s.chars();
    let c1 = chars.next()?;
    let c2 = chars.next()?;
    cn_numeral(c1)?;
    cn_numeral(c2)?;
    let after_nums = &s[c1.len_utf8() + c2.len_utf8()..];
    for &unit in KNOWN_UNITS {
        if !unit.is_ascii()
            && let Some(rest) = after_nums.strip_prefix(unit)
        {
            return Some((s[..s.len() - rest.len()].to_string(), rest));
        }
    }
    None
}

pub(super) fn is_known_unit(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    KNOWN_UNITS.contains(&lower.as_str())
}

pub(super) fn is_compact_unit(unit: &str) -> bool {
    matches!(unit, "g" | "kg" | "mg" | "ml" | "l" | "L")
        || (!unit.is_ascii() && unit.chars().count() == 1 && is_known_unit(unit))
}

pub(super) fn is_bare_qualitative_note(note: &str) -> bool {
    let lower = note.to_ascii_lowercase();
    CN_QUALITATIVE.contains(&note)
        || matches!(
            lower.as_str(),
            "to taste" | "as needed" | "a pinch" | "pinch" | "a few drops" | "optional"
        )
}

pub(super) fn format_qty(q: f64) -> String {
    if q > 0.0 && q < 0.000001 {
        q.to_string()
    } else {
        format!("{q:.6}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

pub(super) fn unicode_fraction(c: char) -> Option<f64> {
    match c {
        '¼' => Some(0.25),
        '½' => Some(0.5),
        '¾' => Some(0.75),
        '⅓' => Some(1.0 / 3.0),
        '⅔' => Some(2.0 / 3.0),
        '⅕' => Some(0.2),
        '⅖' => Some(0.4),
        '⅗' => Some(0.6),
        '⅘' => Some(0.8),
        '⅙' => Some(1.0 / 6.0),
        '⅚' => Some(5.0 / 6.0),
        '⅛' => Some(0.125),
        '⅜' => Some(0.375),
        '⅝' => Some(0.625),
        '⅞' => Some(0.875),
        _ => None,
    }
}

pub(super) fn cn_numeral(c: char) -> Option<f64> {
    match c {
        '半' => Some(0.5),
        '一' => Some(1.0),
        '二' | '两' => Some(2.0),
        '三' => Some(3.0),
        '四' => Some(4.0),
        '五' => Some(5.0),
        '六' => Some(6.0),
        '七' => Some(7.0),
        '八' => Some(8.0),
        '九' => Some(9.0),
        '十' => Some(10.0),
        _ => None,
    }
}

pub(super) fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF)
}
