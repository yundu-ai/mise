use super::{EditRecipeForm, MiseScreen, MiseUiState};
use mise_core::{
    CookStep, IngredientLine, IngredientLineId, Recipe, RecipeDraftId,
    format_natural_ingredient_line, parse_natural_ingredient_line,
};

fn format_ingredient_rows(rows: &[IngredientLine]) -> String {
    rows.iter()
        .map(format_natural_ingredient_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_step_rows(rows: &[CookStep]) -> String {
    rows.iter()
        .map(|s| s.instruction.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

fn parse_ingredients_preserving(
    text: &str,
    existing: &[IngredientLine],
) -> Option<Vec<IngredientLine>> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut used = vec![false; existing.len()];
    let mut out = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let pos = (idx + 1) as f64 * 1024.0;
        let mut ing = parse_natural_ingredient_line(line, pos).ok()?;
        let matched = existing
            .iter()
            .enumerate()
            .find(|(i, old)| !used[*i] && old.name == ing.name)
            .map(|(i, _)| i)
            .or_else(|| (idx < existing.len() && !used[idx]).then_some(idx));
        if let Some(i) = matched {
            used[i] = true;
            ing.id = existing[i].id;
            ing.group = existing[i].group.clone();
        }
        out.push(ing);
    }
    Some(out)
}

/// Parses multiline step text while preserving `id`, `suggested_duration_secs`, `ingredient_ids`,
/// and `media_id` on edited steps (exact instruction match first, then positional fallback).
fn parse_steps_preserving(text: &str, existing: &[CookStep]) -> Option<Vec<CookStep>> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut used = vec![false; existing.len()];
    let mut exact_match: Vec<Option<usize>> = vec![None; lines.len()];
    for (idx, line) in lines.iter().enumerate() {
        if let Some((i, _)) = existing
            .iter()
            .enumerate()
            .find(|(i, old)| !used[*i] && old.instruction == *line)
        {
            used[i] = true;
            exact_match[idx] = Some(i);
        }
    }
    let mut out = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let pos = (idx + 1) as f64 * 1024.0;
        let matched = exact_match[idx].or_else(|| {
            if idx < existing.len() && !used[idx] {
                used[idx] = true;
                Some(idx)
            } else {
                None
            }
        });
        let mut step = if let Some(i) = matched {
            let mut prev = existing[i].clone();
            prev.instruction = (*line).to_owned();
            prev
        } else {
            CookStep::new(*line, pos).ok()?
        };
        step.position = pos;
        out.push(step);
    }
    Some(out)
}

impl EditRecipeForm {
    pub(crate) fn from_recipe(r: &Recipe, keep_awake: bool) -> Self {
        let ingredient_rows = r.ingredients.clone();
        let step_rows = r.steps.clone();
        let ingredients = format_ingredient_rows(&ingredient_rows);
        let steps = format_step_rows(&step_rows);
        Self {
            title: r.title.clone(),
            notes: r.subtitle.clone().unwrap_or_default(),
            servings: r.base_servings,
            visibility: r.visibility,
            keep_awake,
            ingredients,
            steps,
            ingredient_rows,
            step_rows,
            draft: None,
        }
    }

    /// Syncs structured `ingredient_rows` from natural-language multiline text while preserving IDs.
    pub fn set_ingredients_text(&mut self, text: String) {
        if let Some(parsed) = parse_ingredients_preserving(&text, &self.ingredient_rows) {
            self.ingredient_rows = parsed;
            for step in &mut self.step_rows {
                step.ingredient_ids
                    .retain(|id| self.ingredient_rows.iter().any(|i| i.id == *id));
            }
        }
        self.ingredients = text;
    }

    /// Syncs structured `step_rows` from multiline step text while preserving timers & ingredient links.
    pub fn set_steps_text(&mut self, text: String) {
        if let Some(parsed) = parse_steps_preserving(&text, &self.step_rows) {
            self.step_rows = parsed;
        }
        self.steps = text;
    }

    pub fn add_ingredient_row(
        &mut self,
        name: &str,
        quantity: Option<f64>,
        unit: Option<&str>,
        note: Option<&str>,
    ) {
        let pos = (self.ingredient_rows.len() + 1) as f64 * 1024.0;
        let Ok(mut line) = IngredientLine::new(name, pos) else {
            return;
        };
        if let Some(q) = quantity
            && let Ok(updated) = line.clone().with_amount(q, unit.unwrap_or(""))
        {
            line = updated;
        }
        if let Some(n) = note.map(str::trim).filter(|s| !s.is_empty()) {
            line = line.with_note(n);
        }
        self.ingredient_rows.push(line);
        self.ingredients = format_ingredient_rows(&self.ingredient_rows);
    }

    pub fn remove_ingredient_row(&mut self, index: usize) {
        if index >= self.ingredient_rows.len() {
            return;
        }
        let removed = self.ingredient_rows.remove(index);
        for step in &mut self.step_rows {
            step.ingredient_ids.retain(|id| *id != removed.id);
        }
        self.ingredients = format_ingredient_rows(&self.ingredient_rows);
    }

    pub fn update_ingredient_row(
        &mut self,
        index: usize,
        name: &str,
        quantity: Option<f64>,
        unit: Option<&str>,
        note: Option<&str>,
    ) {
        let Some(row) = self.ingredient_rows.get_mut(index) else {
            return;
        };
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            row.name = trimmed.to_owned();
        }
        row.quantity = quantity.filter(|q| q.is_finite() && *q > 0.0);
        row.unit = row.quantity.and_then(|_| {
            unit.map(str::trim)
                .filter(|u| !u.is_empty())
                .map(str::to_owned)
        });
        row.note = note
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_owned);
        self.ingredients = format_ingredient_rows(&self.ingredient_rows);
    }

    pub fn adjust_ingredient_quantity(&mut self, index: usize, delta: f64) {
        let Some(row) = self.ingredient_rows.get_mut(index) else {
            return;
        };
        let current = row.quantity.unwrap_or(0.0);
        let next = (current + delta).max(0.5);
        row.quantity = Some((next * 100.0).round() / 100.0);
        if row.unit.is_none() {
            row.unit = Some("g".into());
        }
        self.ingredients = format_ingredient_rows(&self.ingredient_rows);
    }

    pub fn add_step_row(&mut self, instruction: &str, duration_secs: Option<u32>) {
        let pos = (self.step_rows.len() + 1) as f64 * 1024.0;
        let Ok(mut step) = CookStep::new(instruction, pos) else {
            return;
        };
        if let Some(secs) = duration_secs.filter(|&s| s > 0)
            && let Ok(updated) = step.clone().with_duration_secs(secs)
        {
            step = updated;
        }
        self.step_rows.push(step);
        self.steps = format_step_rows(&self.step_rows);
    }

    pub fn remove_step_row(&mut self, index: usize) {
        if index >= self.step_rows.len() {
            return;
        }
        self.step_rows.remove(index);
        self.steps = format_step_rows(&self.step_rows);
    }

    pub fn adjust_step_duration(&mut self, index: usize, delta_secs: i32) {
        let Some(step) = self.step_rows.get_mut(index) else {
            return;
        };
        let current = step.suggested_duration_secs.unwrap_or(0) as i32;
        let next = (current + delta_secs).max(0);
        step.suggested_duration_secs = (next > 0).then_some(next as u32);
    }

    pub fn toggle_step_ingredient(&mut self, step_index: usize, ingredient_id: IngredientLineId) {
        let Some(step) = self.step_rows.get_mut(step_index) else {
            return;
        };
        if let Some(pos) = step
            .ingredient_ids
            .iter()
            .position(|id| *id == ingredient_id)
        {
            step.ingredient_ids.remove(pos);
        } else if self.ingredient_rows.iter().any(|i| i.id == ingredient_id) {
            step.ingredient_ids.push(ingredient_id);
        }
    }

    pub(crate) fn preview(&self, mut r: Recipe) -> Option<Recipe> {
        let original = Self::from_recipe(&r, self.keep_awake);
        r.title = self.title.trim().to_owned();
        r.subtitle = (!self.notes.trim().is_empty()).then(|| self.notes.trim().to_owned());
        r.base_servings = self.servings;
        r.visibility = self.visibility;

        if !self.ingredient_rows.is_empty()
            && format_ingredient_rows(&self.ingredient_rows) == self.ingredients
        {
            r.ingredients = self.ingredient_rows.clone();
        } else if original.ingredients != self.ingredients {
            let base = if !self.ingredient_rows.is_empty() {
                &self.ingredient_rows
            } else {
                &r.ingredients
            };
            r.ingredients = parse_ingredients_preserving(&self.ingredients, base)?;
        }

        if !self.step_rows.is_empty() && format_step_rows(&self.step_rows) == self.steps {
            r.steps = self.step_rows.clone();
        } else if original.steps != self.steps {
            let base = if !self.step_rows.is_empty() {
                &self.step_rows
            } else {
                &r.steps
            };
            r.steps = parse_steps_preserving(&self.steps, base)?;
        }

        for (idx, ing) in r.ingredients.iter_mut().enumerate() {
            ing.position = (idx + 1) as f64 * 1024.0;
        }
        for (idx, step) in r.steps.iter_mut().enumerate() {
            step.position = (idx + 1) as f64 * 1024.0;
            step.ingredient_ids
                .retain(|id| r.ingredients.iter().any(|i| i.id == *id));
        }
        Some(r)
    }
}

impl MiseUiState {
    fn remember_review(&mut self) {
        if let Some(id) = self.edit_form.draft {
            self.draft_edits.insert(id, self.edit_form.clone());
        }
    }

    pub(crate) fn update_editor(&mut self, change: impl FnOnce(&mut EditRecipeForm)) {
        change(&mut self.edit_form);
        self.remember_review();
    }

    pub fn pause_review(&mut self) {
        self.remember_review();
        self.screen = MiseScreen::DraftReview;
    }

    pub fn review(&mut self, id: RecipeDraftId) {
        self.remember_review();
        if let Some(d) = self.pending_drafts.iter().find(|d| d.id == id) {
            self.edit_form = self.draft_edits.get(&id).cloned().unwrap_or_else(|| {
                let mut form =
                    EditRecipeForm::from_recipe(&d.proposed_recipe, self.edit_form.keep_awake);
                if d.proposed_by == "recipe-inbox:manual"
                    && self
                        .sources
                        .get(&id)
                        .is_some_and(|s| s == &form.title && s.split_once("://").is_some())
                {
                    form.title.clear();
                }
                form.draft = Some(id);
                form
            });
            self.selected_recipe_id = d.target_recipe_id;
            self.status_banner = None;
            self.screen = MiseScreen::EditRecipe;
        }
    }

    pub fn save_edit_form(&mut self) {
        let form = &self.edit_form;
        if form.title.trim().is_empty() {
            self.status_banner = Some(self.i18n.t("status-recipe-title-empty"));
            return;
        }
        let original = if let Some(id) = form.draft {
            self.pending_drafts
                .iter()
                .find(|d| d.id == id)
                .map(|d| d.proposed_recipe.clone())
        } else if self.selected_recipe_id.is_some() {
            self.selected_recipe().cloned()
        } else {
            Recipe::new(&form.title, form.servings, 0).ok()
        };
        let Some(recipe) = original
            .and_then(|r| form.preview(r))
            .filter(|r| !r.ingredients.is_empty() && !r.steps.is_empty())
        else {
            self.status_banner = Some(self.i18n.t("editor-check-content"));
            return;
        };
        let Some(rt) = self.runtime.clone() else {
            self.status_banner = Some(self.i18n.t("status-demo-mode"));
            return;
        };
        let draft = form.draft;
        let receipt = rt.save_editor(&recipe, self.selected_recipe_id.is_none(), form.draft);
        let rid = receipt
            .output
            .as_ref()
            .and_then(|v| v.pointer("/recipe/id"))
            .and_then(|v| serde_json::from_value(v.clone()).ok());
        if self.apply(receipt) {
            if let Some(id) = draft {
                self.draft_edits.remove(&id);
            }
            if let Some(id) = rid {
                self.select_recipe(id);
            }
            self.screen = MiseScreen::RecipeDetail;
        }
    }
}
