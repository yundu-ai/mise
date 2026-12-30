use super::{EditRecipeForm, MiseScreen, MiseUiState};
use mise_core::{CookStep, IngredientLine, Recipe, RecipeDraftId};

impl EditRecipeForm {
    pub(crate) fn from_recipe(r: &Recipe, keep_awake: bool) -> Self {
        let ingredients = r
            .ingredients
            .iter()
            .map(|i| {
                let mut line = i.name.clone();
                if let Some(q) = i.quantity {
                    line.push_str(&format!(" | {q} {}", i.unit.as_deref().unwrap_or("")));
                }
                if let Some(note) = &i.note {
                    if i.quantity.is_none() {
                        line.push_str(" |");
                    }
                    line.push_str(&format!(" | {note}"));
                }
                line
            })
            .collect::<Vec<_>>()
            .join("\n");
        let steps = r
            .steps
            .iter()
            .map(|s| s.instruction.clone())
            .collect::<Vec<_>>()
            .join("\n");
        Self {
            title: r.title.clone(),
            notes: r.subtitle.clone().unwrap_or_default(),
            servings: r.base_servings,
            visibility: r.visibility,
            keep_awake,
            ingredients,
            steps,
            draft: None,
        }
    }

    pub(crate) fn preview(&self, mut r: Recipe) -> Option<Recipe> {
        let original = Self::from_recipe(&r, self.keep_awake);
        r.title = self.title.trim().to_owned();
        r.subtitle = (!self.notes.trim().is_empty()).then(|| self.notes.trim().to_owned());
        r.base_servings = self.servings;
        r.visibility = self.visibility;
        if original.ingredients != self.ingredients {
            let mut old = std::mem::take(&mut r.ingredients);
            for line in self
                .ingredients
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
            {
                let mut parts = line.splitn(3, ['|', '｜']).map(str::trim);
                let name = parts.next()?;
                let pos = (r.ingredients.len() + 1) as f64 * 1024.;
                let mut ing = IngredientLine::new(name, pos).ok()?;
                if let Some(idx) = old.iter().position(|i| i.name == name) {
                    let prev = old.remove(idx);
                    ing.id = prev.id;
                    ing.group = prev.group;
                }
                if let Some(amount) = parts.next().filter(|s| !s.is_empty()) {
                    let end = amount
                        .find(|c: char| !c.is_ascii_digit() && c != '.')
                        .unwrap_or(amount.len());
                    if end == 0 {
                        if amount.starts_with('-') {
                            return None;
                        }
                        ing = ing.with_note(amount);
                    } else {
                        let unit = amount[end..].trim();
                        if unit.starts_with('/') || unit.starts_with(',') || unit.starts_with('-') {
                            return None;
                        }
                        ing = ing.with_amount(amount[..end].parse().ok()?, unit).ok()?;
                    }
                }
                if let Some(note) = parts.next() {
                    if ing.note.is_some() {
                        return None;
                    }
                    ing = ing.with_note(note);
                }
                r.ingredients.push(ing);
            }
        }
        if original.steps != self.steps {
            let mut old = std::mem::take(&mut r.steps);
            for line in self.steps.lines().map(str::trim).filter(|l| !l.is_empty()) {
                let pos = (r.steps.len() + 1) as f64 * 1024.;
                let mut step = if let Some(idx) = old.iter().position(|s| s.instruction == line) {
                    old.remove(idx)
                } else {
                    CookStep::new(line, pos).ok()?
                };
                step.position = pos;
                r.steps.push(step);
            }
        }
        for step in &mut r.steps {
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
