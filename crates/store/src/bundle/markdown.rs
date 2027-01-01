//! Human-readable Markdown bidirectional export and import for `Recipe`.

use mise_core::{CookStep, IngredientLine, MiseError, Recipe, RecipeOrigin, position_between};

/// Exports a `Recipe` to clean structured Markdown preserving dual-state `IngredientLine`s
/// (numeric amounts and non-numeric notes) and optional `CookStep` suggested durations.
pub fn export_recipe_markdown(recipe: &Recipe) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", recipe.title));
    if let Some(ref sub) = recipe.subtitle {
        out.push_str(&format!("> {sub}\n\n"));
    }
    out.push_str(&format!("Servings: {}\n\n", recipe.base_servings));

    out.push_str("## Ingredients\n\n");
    let mut current_group: Option<&str> = None;
    for line in &recipe.ingredients {
        let g = line.group.as_deref();
        if g != current_group {
            current_group = g;
            if let Some(group_name) = g {
                out.push_str(&format!("### {group_name}\n"));
            } else {
                out.push_str("\n## Ingredients (continued)\n\n");
            }
        }
        out.push_str("- ");
        if let Some(qty) = line.quantity {
            out.push_str(&format!("{qty}"));
            if let Some(ref unit) = line.unit {
                out.push(' ');
                out.push_str(unit);
            }
            out.push(' ');
        }
        out.push_str(&line.name);
        if let Some(ref note) = line.note {
            out.push_str(&format!(" ({note})"));
        }
        out.push('\n');
    }

    out.push_str("\n## Steps\n\n");
    for (idx, step) in recipe.steps.iter().enumerate() {
        out.push_str(&format!("{}. {}", idx + 1, step.instruction));
        if let Some(secs) = step.suggested_duration_secs {
            out.push_str(&format!(" [duration: {secs}s]"));
        }
        out.push('\n');
    }
    out
}

/// Parses structured Markdown into an independently owned `Recipe` with `RecipeOrigin::Imported`.
pub fn import_recipe_markdown(
    markdown: &str,
    source_label: impl Into<String>,
    now_ms: i64,
) -> Result<Recipe, MiseError> {
    enum Section {
        Header,
        Ingredients,
        Steps,
    }

    let mut section = Section::Header;
    let mut title: Option<String> = None;
    let mut subtitle: Option<String> = None;
    let mut base_servings: f64 = 1.0;
    let mut current_group: Option<String> = None;
    let mut ingredients: Vec<IngredientLine> = Vec::new();
    let mut steps: Vec<CookStep> = Vec::new();

    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("# ") {
            if title.is_none() {
                title = Some(rest.trim().to_string());
                continue;
            }
        }
        if let Some(rest) = line.strip_prefix("## ") {
            let heading = rest.trim().to_lowercase();
            if heading.contains("ingredient") || heading.contains("食材") {
                section = Section::Ingredients;
                current_group = None;
                continue;
            }
            if heading.contains("step") || heading.contains("步骤") {
                section = Section::Steps;
                continue;
            }
        }

        match section {
            Section::Header => {
                if let Some(rest) = line.strip_prefix("> ") {
                    subtitle = Some(rest.trim().to_string());
                } else if let Some(rest) = line
                    .strip_prefix("Servings:")
                    .or_else(|| line.strip_prefix("份量:"))
                {
                    if let Ok(v) = rest.trim().parse::<f64>() {
                        if v.is_finite() && v > 0.0 {
                            base_servings = v;
                        }
                    }
                }
            }
            Section::Ingredients => {
                if let Some(rest) = line.strip_prefix("### ") {
                    current_group = Some(rest.trim().to_string());
                    continue;
                }
                if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
                    let prev_pos = ingredients.last().map(|i| i.position);
                    let parsed = parse_ingredient_item(
                        item,
                        current_group.as_deref(),
                        position_between(prev_pos, None),
                    )?;
                    ingredients.push(parsed);
                }
            }
            Section::Steps => {
                if let Some(rest) = strip_ordered_prefix(line) {
                    let prev_pos = steps.last().map(|s| s.position);
                    let (instruction, duration) = extract_duration_tag(rest);
                    let mut step = CookStep::new(instruction, position_between(prev_pos, None))?;
                    if let Some(secs) = duration {
                        step = step.with_duration_secs(secs)?;
                    }
                    steps.push(step);
                }
            }
        }
    }

    let title =
        title.ok_or_else(|| MiseError::InvalidInput("missing `# Title` in markdown".into()))?;
    let mut recipe = Recipe::new(title, base_servings, now_ms)?;
    recipe.subtitle = subtitle;
    recipe.ingredients = ingredients;
    recipe.steps = steps;
    let fingerprint = recipe.content_fingerprint();
    recipe.origin = RecipeOrigin::Imported {
        source_label: source_label.into(),
        source_recipe_id: None,
        source_content_hash: Some(fingerprint),
    };
    Ok(recipe)
}

fn parse_ingredient_item(
    raw: &str,
    group: Option<&str>,
    position: f64,
) -> Result<IngredientLine, MiseError> {
    // Extract optional trailing `(note)`
    let (body, note) = if let Some(open) = raw.rfind(" (") {
        if raw.ends_with(')') {
            (&raw[..open], Some(raw[open + 2..raw.len() - 1].trim()))
        } else {
            (raw, None)
        }
    } else {
        (raw, None)
    };

    let tokens: Vec<&str> = body.split_whitespace().collect();
    let (quantity, unit, name) = if let Some(first) = tokens.first() {
        if let Ok(qty) = first.parse::<f64>() {
            if qty.is_finite() && qty > 0.0 && tokens.len() >= 3 {
                (
                    Some(qty),
                    Some(tokens[1].to_string()),
                    tokens[2..].join(" "),
                )
            } else if qty.is_finite() && qty > 0.0 && tokens.len() == 2 {
                (Some(qty), None, tokens[1].to_string())
            } else {
                (None, None, body.trim().to_string())
            }
        } else {
            (None, None, body.trim().to_string())
        }
    } else {
        (None, None, body.trim().to_string())
    };

    let mut line = IngredientLine::new(name, position)?;
    if let Some(g) = group {
        line = line.with_group(g);
    }
    if let Some(q) = quantity {
        line = line.with_amount(q, unit.unwrap_or_default())?;
    }
    if let Some(n) = note {
        line = line.with_note(n);
    }
    Ok(line)
}

fn strip_ordered_prefix(line: &str) -> Option<&str> {
    let dot = line.find(". ")?;
    if line[..dot].bytes().all(|b| b.is_ascii_digit()) && dot > 0 {
        Some(line[dot + 2..].trim())
    } else {
        None
    }
}

fn extract_duration_tag(text: &str) -> (&str, Option<u32>) {
    if let Some(idx) = text.rfind("[duration:") {
        if let Some(end) = text[idx..].find(']') {
            let inner = text[idx + "[duration:".len()..idx + end].trim();
            let secs = inner
                .strip_suffix('s')
                .unwrap_or(inner)
                .trim()
                .parse::<u32>()
                .ok();
            return (text[..idx].trim(), secs);
        }
    }
    (text, None)
}
