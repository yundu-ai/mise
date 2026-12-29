//! Deterministic Markdown parser for `CookLikeHOC` recipe documents.

use std::sync::OnceLock;

use mise_core::{CookStep, IngredientLine, MiseError, NutritionProfile};
use regex::Regex;

/// Structured fields extracted from a single `CookLikeHOC` Markdown recipe file.
#[derive(Debug, Clone)]
pub(super) struct ParsedDish {
    pub title: String,
    pub subtitle: Option<String>,
    pub base_servings: f64,
    pub cover_image: Option<String>,
    pub step_images: Vec<(usize, String)>,
    pub ingredients: Vec<IngredientLine>,
    pub steps: Vec<CookStep>,
    pub nutrition: Option<NutritionProfile>,
    pub cook_duration_secs: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Intro,
    Ingredients,
    Steps,
    Nutrition,
    Other,
}

fn image_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"!\[[^\]]*\]\(([^)\s]+)(?:\s+[^)]*)?\)").expect("valid regex"))
}

fn paren_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[（(]([^）)]+)[）)]").expect("valid regex"))
}

fn amount_suffix_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(.+?)(?:[:：\s]+)(\d+(?:\.\d+)?)\s*([a-zA-Z\p{Han}%/]+)?$")
            .expect("valid regex")
    })
}

fn duration_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(\d+(?:\.\d+)?)\s*(小时|个小时|时|hours?|hrs?|h|分钟|分|minutes?|mins?|min|秒钟|秒|seconds?|secs?|s)",
        )
        .expect("valid regex")
    })
}

fn number_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d+(?:\.\d+)?)").expect("valid regex"))
}

fn list_prefix_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(?:[-*+•]\s+|\d+[.、)）]\s*)").expect("valid regex"))
}

/// Parses a `CookLikeHOC` Markdown document into normalized culinary structures.
pub(super) fn parse_dish_markdown(
    markdown: &str,
    fallback_title: &str,
) -> Result<ParsedDish, MiseError> {
    let mut title: Option<String> = None;
    let mut subtitle: Option<String> = None;
    let mut section = Section::Intro;
    let mut ingredient_group: Option<String> = None;
    let mut cover_image: Option<String> = None;
    let mut step_images: Vec<(usize, String)> = Vec::new();
    let mut ingredients: Vec<IngredientLine> = Vec::new();
    let mut steps: Vec<CookStep> = Vec::new();
    let mut nutrition_rows: Vec<String> = Vec::new();

    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(h1) = line.strip_prefix("# ") {
            if title.is_none() {
                let candidate = h1.trim();
                if !candidate.is_empty() {
                    title = Some(candidate.to_string());
                }
            }
            continue;
        }

        if let Some(h2) = line.strip_prefix("## ") {
            section = classify_heading(h2.trim());
            ingredient_group = None;
            continue;
        }

        if let Some(h3) = line.strip_prefix("### ") {
            let heading = h3.trim();
            let classified = classify_heading(heading);
            if section == Section::Ingredients
                || matches!(heading, "主料" | "辅料" | "调料" | "料汁" | "腌料" | "蘸料")
            {
                section = Section::Ingredients;
                ingredient_group = Some(heading.to_string());
            } else if classified != Section::Other {
                section = classified;
                ingredient_group = None;
            }
            continue;
        }

        let extracted_images: Vec<String> = image_regex()
            .captures_iter(line)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect();
        if cover_image.is_none() {
            if let Some(first) = extracted_images.first() {
                cover_image = Some(first.clone());
            }
        }

        // Pure image lines do not become text steps or ingredients.
        let without_images = image_regex().replace_all(line, "").trim().to_string();
        if without_images.is_empty() {
            if section == Section::Steps && !steps.is_empty() {
                if let Some(img) = extracted_images.first() {
                    step_images.push((steps.len() - 1, img.clone()));
                }
            }
            continue;
        }

        match section {
            Section::Intro => {
                if subtitle.is_none() && !without_images.starts_with('>') {
                    subtitle = Some(without_images);
                }
            }
            Section::Ingredients => {
                if is_markdown_table_row(&without_images) {
                    continue;
                }
                if let Some(ing) = parse_ingredient_line(
                    &without_images,
                    ingredient_group.as_deref(),
                    (ingredients.len() + 1) as f64 * 10.0,
                )? {
                    ingredients.push(ing);
                }
            }
            Section::Steps => {
                if let Some(step) =
                    parse_step_line(&without_images, (steps.len() + 1) as f64 * 10.0)?
                {
                    if let Some(img) = extracted_images.first() {
                        step_images.push((steps.len(), img.clone()));
                    }
                    steps.push(step);
                }
            }
            Section::Nutrition => {
                if is_markdown_table_row(&without_images) {
                    nutrition_rows.push(without_images);
                }
            }
            Section::Other => {}
        }
    }

    let resolved_title = title.unwrap_or_else(|| fallback_title.trim().to_string());
    let nutrition = parse_nutrition_table(&nutrition_rows)?;
    let total_step_secs: u32 = steps
        .iter()
        .filter_map(|s| s.suggested_duration_secs)
        .fold(0_u32, u32::saturating_add);
    let cook_duration_secs = (total_step_secs > 0).then_some(total_step_secs);

    Ok(ParsedDish {
        title: resolved_title,
        subtitle,
        base_servings: 1.0,
        cover_image,
        step_images,
        ingredients,
        steps,
        nutrition,
        cook_duration_secs,
    })
}

fn classify_heading(heading: &str) -> Section {
    let lower = heading.to_ascii_lowercase();
    if heading.contains("配料")
        || heading.contains("原料")
        || heading.contains("食材")
        || heading.contains("主料")
        || heading.contains("辅料")
        || heading.contains("调料")
        || heading.contains("用料")
        || lower.contains("ingredient")
    {
        Section::Ingredients
    } else if heading.contains("步骤")
        || heading.contains("做法")
        || heading.contains("制作")
        || heading.contains("操作")
        || heading.contains("烹调")
        || heading.contains("流程")
        || lower.contains("step")
        || lower.contains("instruction")
    {
        Section::Steps
    } else if heading.contains("营养") || lower.contains("nutrition") {
        Section::Nutrition
    } else {
        Section::Other
    }
}

fn is_markdown_table_row(line: &str) -> bool {
    line.starts_with('|') && line.contains('|')
}

fn parse_ingredient_line(
    raw: &str,
    group: Option<&str>,
    position: f64,
) -> Result<Option<IngredientLine>, MiseError> {
    let cleaned = list_prefix_regex().replace(raw, "").trim().to_string();
    if cleaned.is_empty() {
        return Ok(None);
    }

    let mut notes: Vec<String> = paren_regex()
        .captures_iter(&cleaned)
        .filter_map(|cap| cap.get(1).map(|m| m.as_str().trim().to_string()))
        .filter(|s| !s.is_empty())
        .collect();

    let body = paren_regex()
        .replace_all(&cleaned, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let body = body.trim();
    if body.is_empty() {
        return Ok(None);
    }

    let (name, quantity, unit) = if let Some(cap) = amount_suffix_regex().captures(body) {
        let name_part = cap.get(1).map_or("", |m| m.as_str()).trim();
        let qty_part = cap.get(2).and_then(|m| m.as_str().parse::<f64>().ok());
        let unit_part = cap
            .get(3)
            .map(|m| m.as_str().trim().to_string())
            .filter(|s| !s.is_empty());
        if !name_part.is_empty() && qty_part.is_some_and(|q| q.is_finite() && q > 0.0) {
            (name_part.to_string(), qty_part, unit_part)
        } else {
            (body.to_string(), None, None)
        }
    } else {
        extract_non_numeric_qualifier(body, &mut notes)
    };

    let mut line = IngredientLine::new(name, position)?;
    if let Some(g) = group {
        line = line.with_group(g);
    }
    if let Some(q) = quantity {
        line = line.with_amount(q, unit.unwrap_or_default())?;
    }
    if !notes.is_empty() {
        line = line.with_note(notes.join("；"));
    }
    Ok(Some(line))
}

fn extract_non_numeric_qualifier(
    body: &str,
    notes: &mut Vec<String>,
) -> (String, Option<f64>, Option<String>) {
    const QUALIFIERS: &[&str] = &["适量", "少许", "若干", "按需", "酌情", "一点"];
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.len() >= 2 {
        if let Some(&last) = tokens.last() {
            if QUALIFIERS.contains(&last) {
                let name = tokens[..tokens.len() - 1].join(" ");
                if !name.is_empty() {
                    notes.insert(0, last.to_string());
                    return (name, None, None);
                }
            }
        }
    }
    (body.to_string(), None, None)
}

fn parse_step_line(raw: &str, position: f64) -> Result<Option<CookStep>, MiseError> {
    let instruction = list_prefix_regex().replace(raw, "").trim().to_string();
    if instruction.is_empty() {
        return Ok(None);
    }
    let mut step = CookStep::new(&instruction, position)?;
    if let Some(secs) = extract_duration_secs(&instruction) {
        step = step.with_duration_secs(secs)?;
    }
    Ok(Some(step))
}

/// Extracts total cooking duration in seconds from natural Chinese/English step text.
pub(super) fn extract_duration_secs(text: &str) -> Option<u32> {
    let mut total: f64 = 0.0;
    let mut found = false;
    for cap in duration_regex().captures_iter(text) {
        let Some(val) = cap.get(1).and_then(|m| m.as_str().parse::<f64>().ok()) else {
            continue;
        };
        let unit = cap.get(2).map_or("", |m| m.as_str()).to_ascii_lowercase();
        let factor = match unit.as_str() {
            "小时" | "个小时" | "时" | "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
            "分钟" | "分" | "min" | "mins" | "minute" | "minutes" => 60.0,
            "秒钟" | "秒" | "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
            _ => continue,
        };
        if val.is_finite() && val > 0.0 {
            total += val * factor;
            found = true;
        }
    }
    if !found {
        return None;
    }
    let secs = total.round() as u32;
    (secs > 0).then_some(secs)
}

fn parse_nutrition_table(rows: &[String]) -> Result<Option<NutritionProfile>, MiseError> {
    if rows.is_empty() {
        return Ok(None);
    }
    let mut profile = NutritionProfile::default();
    let mut header_seen = false;

    for row in rows {
        let cells: Vec<&str> = row
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 2 {
            continue;
        }
        if cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
        {
            continue;
        }
        if !header_seen {
            header_seen = true;
            let second = cells[1].trim();
            if !second.is_empty() && !second.contains("数值") && !second.contains("含量") {
                profile.serving_size = Some(second.to_string());
            }
            continue;
        }

        let key = cells[0].to_ascii_lowercase();
        let val_cell = cells[1];
        let Some(num) = number_regex()
            .captures(val_cell)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<f64>().ok())
        else {
            continue;
        };
        let val_lower = val_cell.to_ascii_lowercase();

        if key.contains("热量")
            || key.contains("能量")
            || key.contains("卡路里")
            || key.contains("calorie")
        {
            let kcal = if val_lower.contains("kj") || val_cell.contains("千焦") {
                ((num / 4.184) * 10.0).round() / 10.0
            } else {
                num
            };
            profile.calories_kcal = Some(kcal);
        } else if key.contains("蛋白") || key.contains("protein") {
            profile.protein_g = Some(num);
        } else if key.contains("脂肪") || key.contains("fat") {
            profile.fat_g = Some(num);
        } else if key.contains("碳水") || key.contains("carb") {
            profile.carbohydrate_g = Some(num);
        } else if key.contains("钠") || key.contains("sodium") {
            let mg = if val_lower.contains("mg") || val_cell.contains("毫克") {
                num
            } else if val_lower.ends_with('g') || val_cell.ends_with('克') {
                num * 1000.0
            } else {
                num
            };
            profile.sodium_mg = Some(mg);
        }
    }

    if profile.is_empty() {
        Ok(None)
    } else {
        profile.validate()?;
        Ok(Some(profile))
    }
}
