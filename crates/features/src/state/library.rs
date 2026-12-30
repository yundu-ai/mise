use super::{EditRecipeForm, MiseScreen, MiseUiState, Recipe, RecipeId};

impl MiseUiState {
    /// Re-projects every domain slice from the authoritative `MiseRuntime`.
    pub fn sync_from_runtime(&mut self) {
        let Some(runtime) = self.runtime.as_ref() else {
            return;
        };
        let snap = runtime.library_snapshot();
        self.locale_preference = runtime.locale_preference();
        self.i18n = runtime.i18n_context();
        self.kitchen_profile = snap.kitchen_profile;
        self.recipes = snap.recipes;
        self.collections = snap.collections;
        self.meal_plan = snap.meal_plan;
        self.shopping_list = snap.shopping_list;
        self.active_sessions = snap.active_sessions;
        self.tray_timers = snap.tray_timers;
        self.sources = snap.sources;
        self.pending_drafts = snap.pending_drafts;
        self.entitlement = snap.entitlement;
        self.detail_footer_slots = snap.detail_footer_slots;
        self.library_sidebar_slots = snap.library_sidebar_slots;
        self.cook_overlay_slots = snap.cook_overlay_slots;

        let current_valid = self
            .selected_recipe_id
            .is_some_and(|id| self.recipes.iter().any(|r| r.id == id));
        if !current_valid {
            if let Some(first) = self.recipes.first().map(|r| r.id) {
                self.select_recipe(first);
            } else {
                self.selected_recipe_id = None;
            }
        } else if let Some(id) = self.selected_recipe_id {
            self.load_detail(id);
            if self.screen == MiseScreen::EditRecipe {
                return;
            }
            if let Some(rec) = self.selected_recipe() {
                self.edit_form = EditRecipeForm::from_recipe(rec, self.edit_form.keep_awake);
            }
        }
    }

    pub fn selected_recipe(&self) -> Option<&Recipe> {
        let id = self.selected_recipe_id?;
        self.recipes.iter().find(|r| r.id == id)
    }

    fn load_detail(&mut self, rid: RecipeId) -> bool {
        let Some(rt) = self.runtime.as_ref().filter(|rt| !rt.is_demo()) else {
            return true;
        };
        let Some(index) = self.recipes.iter().position(|r| r.id == rid) else {
            return false;
        };
        match rt.recipe_detail(rid) {
            Ok(Some(full)) => {
                if let Some(previous) = self
                    .recipes
                    .iter_mut()
                    .find(|r| Some(r.id) == self.selected_recipe_id)
                {
                    previous.steps = Vec::new();
                }
                self.recipe_source = rt.inbox_source(rid);
                self.recipes[index] = full;
                true
            }
            _ => {
                self.selected_recipe_id = None;
                self.status_banner = Some(self.i18n.t("store-read-error"));
                false
            }
        }
    }

    pub fn select_recipe(&mut self, rid: RecipeId) {
        self.plan_open = false;
        self.editing_meal = None;
        if !self.load_detail(rid) {
            return;
        }
        self.selected_recipe_id = Some(rid);
        if let Some(rec) = self.recipes.iter().find(|item| item.id == rid).cloned() {
            self.detail_servings = if self.kitchen_profile.onboarding_completed {
                self.kitchen_profile.default_servings()
            } else {
                rec.base_servings
            };
            self.edit_form = EditRecipeForm::from_recipe(&rec, self.edit_form.keep_awake);
            self.expanded_step = Some(0);
            self.active_cook_step = 0;
        }
    }
}
