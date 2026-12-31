//! Deterministic zero-AI plain-text, social-media, and OCR recipe extractor for `RecipeInbox`.

use mise_core::{
    CookStep, InboxSourceKind, IngredientLine, MiseError, Recipe, RecipeOrigin,
    parse_natural_ingredient_line,
};

use super::heuristics::{
    Section, clean_title, detect_section, extract_inline_servings, extract_pure_servings_line,
    extract_step_duration_secs, is_noise_line, looks_like_prep_note, looks_like_step,
    strip_explicit_step_marker, strip_step_prefix,
};

pub(super) struct PlainTextParseResult {
    pub recipe: Recipe,
    pub extracted_url: Option<String>,
    /// True only when the text contains explicit section structure or both ingredients and steps.
    pub structured: bool,
}

pub(super) fn is_bare_url(text: &str) -> bool {
    !text.contains(char::is_whitespace)
        && ["https://", "http://"].iter().any(|scheme| {
            text.get(..scheme.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
        })
}

pub(super) fn parse_plain_text_recipe(
    raw_payload: &str,
    source_kind: InboxSourceKind,
    source_url: Option<&str>,
    default_servings: f64,
    now_ms: i64,
) -> Result<PlainTextParseResult, MiseError> {
    let mut extracted_url: Option<String> = None;
    let mut cleaned_lines: Vec<String> = Vec::new();
    for raw_line in raw_payload.lines() {
        let line = raw_line.replace('\u{3000}', " ");
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if is_bare_url(t) {
            if extracted_url.is_none() {
                extracted_url = Some(t.to_string());
            }
            continue;
        }
        if is_noise_line(t) {
            continue;
        }
        cleaned_lines.push(t.to_string());
    }

    let first_non_empty = raw_payload
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or_default();
    if cleaned_lines.is_empty() {
        let recipe = Recipe::new(first_non_empty, default_servings, now_ms)?;
        return Ok(PlainTextParseResult {
            recipe,
            extracted_url,
            structured: false,
        });
    }

    let mut idx = 0usize;
    let mut title = String::new();
    let mut servings = default_servings;
    while idx < cleaned_lines.len() {
        let line = &cleaned_lines[idx];
        if detect_section(line).is_some() {
            break;
        }
        if let Some(s) = extract_pure_servings_line(line) {
            servings = s;
            idx += 1;
            continue;
        }
        if let Some(s) = extract_inline_servings(line) {
            servings = s;
        }
        title = clean_title(line);
        idx += 1;
        break;
    }
    if title.is_empty() {
        title = clean_title(first_non_empty);
    }

    let mut section = Section::Auto;
    let mut saw_explicit_section = false;
    let mut current_group: Option<String> = None;
    let mut subtitle: Option<String> = None;
    let mut ingredients: Vec<IngredientLine> = Vec::new();
    let mut steps: Vec<CookStep> = Vec::new();

    for line in &cleaned_lines[idx..] {
        if let Some((next_sec, group_opt, inline_body)) = detect_section(line) {
            saw_explicit_section = true;
            section = next_sec;
            current_group = if next_sec == Section::Ingredients {
                group_opt
            } else {
                None
            };
            if let Some(body) = inline_body {
                match next_sec {
                    Section::Ingredients => {
                        push_ingredient_candidates(body, current_group.as_deref(), &mut ingredients)
                    }
                    Section::Steps => push_step(body, &mut steps),
                    Section::Tips if subtitle.is_none() => subtitle = Some(body.to_string()),
                    _ => {}
                }
            }
            continue;
        }

        if let Some(s) = extract_pure_servings_line(line) {
            servings = s;
            continue;
        }

        match section {
            Section::Ingredients => {
                if strip_explicit_step_marker(line).is_some() {
                    section = Section::Steps;
                    current_group = None;
                    push_step(line, &mut steps);
                } else {
                    push_ingredient_candidates(line, current_group.as_deref(), &mut ingredients);
                }
            }
            Section::Steps => push_step(line, &mut steps),
            Section::Tips => {
                if subtitle.is_none() {
                    subtitle = Some(line.clone());
                }
            }
            Section::Auto => {
                classify_auto_line(
                    line,
                    &mut servings,
                    &mut subtitle,
                    &mut ingredients,
                    &mut steps,
                );
            }
        }
    }

    let structured = (!ingredients.is_empty() && !steps.is_empty())
        || (saw_explicit_section && (!ingredients.is_empty() || !steps.is_empty()));

    let mut recipe = Recipe::new(title, servings, now_ms)?;
    recipe.subtitle = subtitle;
    recipe.ingredients = ingredients;
    recipe.steps = steps;

    let effective_url = source_url.map(ToOwned::to_owned).or(extracted_url.clone());
    let fingerprint = structured.then(|| recipe.content_fingerprint());
    recipe.origin = RecipeOrigin::Imported {
        source_label: format!("recipe-inbox:{}", source_kind.as_str()),
        source_recipe_id: effective_url,
        source_content_hash: fingerprint,
    };

    Ok(PlainTextParseResult {
        recipe,
        extracted_url,
        structured,
    })
}

fn classify_auto_line(
    line: &str,
    servings: &mut f64,
    subtitle: &mut Option<String>,
    ingredients: &mut Vec<IngredientLine>,
    steps: &mut Vec<CookStep>,
) {
    if let Some(s) = extract_inline_servings(line)
        && ingredients.is_empty()
        && steps.is_empty()
        && !looks_like_step(line)
    {
        *servings = s;
        if subtitle.is_none() {
            *subtitle = Some(line.to_string());
        }
        return;
    }

    if strip_explicit_step_marker(line).is_some() || looks_like_step(line) {
        push_step(line, steps);
        return;
    }

    let is_bullet = matches!(
        line.chars().next(),
        Some('-' | '*' | '•' | '·' | '▪' | '▸' | '○' | '●')
    );
    if is_bullet {
        push_ingredient_candidates(line, None, ingredients);
        return;
    }

    if line.chars().count() <= 40
        && let Ok(parsed) = parse_natural_ingredient_line(line, 100.0)
        && parsed.has_amount()
    {
        push_ingredient_candidates(line, None, ingredients);
        return;
    }

    if !ingredients.is_empty() && !looks_like_ingredient_only(line) {
        push_step(line, steps);
    } else if line.chars().count() <= 24 {
        push_ingredient_candidates(line, None, ingredients);
    } else {
        push_step(line, steps);
    }
}

fn looks_like_ingredient_only(line: &str) -> bool {
    line.chars().count() <= 18
        && !line.contains(['。', '！', '!', '.', '，', ','])
        && !looks_like_step(line)
}

fn push_ingredient_candidates(
    raw: &str,
    group: Option<&str>,
    ingredients: &mut Vec<IngredientLine>,
) {
    for part in split_multi_ingredients(raw) {
        let pos = (ingredients.len() as f64 + 1.0) * 100.0;
        if let Ok(mut line) = parse_natural_ingredient_line(part, pos) {
            if line.group.is_none()
                && let Some(g) = group
            {
                line = line.with_group(g);
            }
            ingredients.push(line);
        }
    }
}

fn split_multi_ingredients(raw: &str) -> Vec<&str> {
    if raw.contains(['、', '；', ';']) {
        let segs: Vec<&str> = raw
            .split(['、', '；', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if segs.len() >= 2
            && segs.iter().all(|s| {
                s.chars().count() <= 24
                    && parse_natural_ingredient_line(s, 100.0)
                        .is_ok_and(|l| l.has_amount() || !looks_like_prep_note(s))
            })
        {
            return segs;
        }
    }
    if raw.contains(['，', ',']) {
        let segs: Vec<&str> = raw
            .split(['，', ','])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if segs.len() >= 2
            && segs
                .iter()
                .all(|s| parse_natural_ingredient_line(s, 100.0).is_ok_and(|l| l.has_amount()))
        {
            return segs;
        }
    }
    vec![raw]
}

fn push_step(raw: &str, steps: &mut Vec<CookStep>) {
    let text = strip_step_prefix(raw);
    if text.is_empty() {
        return;
    }
    let pos = (steps.len() as f64 + 1.0) * 100.0;
    if let Ok(mut step) = CookStep::new(text, pos) {
        if let Some(secs) = extract_step_duration_secs(text)
            && let Ok(with_dur) = step.clone().with_duration_secs(secs)
        {
            step = with_dur;
        }
        steps.push(step);
    }
}
