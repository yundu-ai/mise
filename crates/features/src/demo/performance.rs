use std::path::Path;

use mise_core::{CookStep, IngredientLine, MealSlot, PlatformCapabilities, Recipe};

use crate::{MiseUiState, ThemeAppearance};

/// Creates an isolated library via normal editor actions before either platform starts timing.
pub fn seed_performance_tier(
    dir: &Path,
    count: u32,
    viewport_width: f32,
    capabilities: Box<dyn PlatformCapabilities>,
) -> bool {
    if !matches!(count, 4 | 340 | 3000) {
        return false;
    }
    if !dir.join(".performance").is_file() || dir.join("mise.db").symlink_metadata().is_ok() {
        return false;
    }
    let Ok(mut state) = MiseUiState::open_persistent_with_capabilities(
        dir,
        viewport_width,
        ThemeAppearance::Light,
        capabilities,
    ) else {
        return false;
    };
    if state.recipes.len() != 4 {
        return false;
    }
    state.skip_onboarding();
    let first_id = state.recipes[0].id;
    if !state.add_meal_plan("2026-12-30", MealSlot::Dinner, first_id, 2.0) {
        return false;
    }
    let Some(runtime) = state.runtime.as_ref() else {
        return false;
    };
    // No list is visible during setup. Avoid projecting every previously created
    // recipe into the semantic tree on every save. Trials reopen without filters.
    if count > 4
        && runtime
            .dispatch_human(
                "mise.search_recipes",
                serde_json::json!({"text": "__mise_seed__"}),
            )
            .is_err()
    {
        return false;
    }
    for i in 4..count {
        let Ok(mut recipe) = Recipe::new(format!("测试菜 {i:04}"), 2., i64::from(i)) else {
            return false;
        };
        let Ok(line) = IngredientLine::new("青菜", 1.).and_then(|line| line.with_amount(200., "g"))
        else {
            return false;
        };
        let Ok(step) = CookStep::new("煮熟", 1.) else {
            return false;
        };
        recipe.ingredients.push(line);
        recipe.steps.push(step);
        if !runtime.save_editor(&recipe, true, None).applied {
            return false;
        }
    }
    if count > 4
        && runtime
            .dispatch_human("mise.search_recipes", serde_json::json!({"text": null}))
            .is_err()
    {
        return false;
    }
    let snapshot = runtime.library_snapshot();
    snapshot.recipes.len() == count as usize && !snapshot.shopping_list.is_empty()
}
