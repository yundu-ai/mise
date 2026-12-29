//! Rich bilingual demo state shared across desktop, mobile fallback, and visual audit fixtures.

mod en;
mod zh;

use mise_core::{
    Collection, CookSession, CookingTimer, KitchenProfile, MealPlanEntry, MealSlot, Recipe,
    RecipeDraft,
};
use mise_i18n::{AppLocale, I18nContext, LocalePreference};
use mise_plugins::localize_sample_ui_slot;
use mise_runtime::MiseRuntime;

use crate::state::{EditRecipeForm, MiseScreen, MiseUiState};
use crate::theme::ThemeAppearance;

pub(super) type DemoTuple = (
    Vec<Collection>,
    Vec<Recipe>,
    CookSession,
    CookingTimer,
    RecipeDraft,
    &'static str,
);

pub fn build_demo_state() -> MiseUiState {
    build_demo_state_for(AppLocale::ZhCn)
}

pub fn build_demo_state_for(locale: AppLocale) -> MiseUiState {
    let i18n = I18nContext::new(locale);
    let (collections, recipes, session, timer, draft, edit_notes) = match locale {
        AppLocale::ZhCn => zh::build_fixtures(),
        AppLocale::EnUs => en::build_fixtures(),
    };

    let meal_entries = vec![
        MealPlanEntry::new(
            "2026-12-28",
            MealSlot::Dinner,
            recipes[1].id,
            2.0,
            1024.0,
            1_250,
        )
        .expect("meal 1"),
        MealPlanEntry::new(
            "2026-12-29",
            MealSlot::Dinner,
            recipes[2].id,
            4.0,
            2048.0,
            1_260,
        )
        .expect("meal 2"),
        MealPlanEntry::new(
            "2026-12-30",
            MealSlot::Dinner,
            recipes[0].id,
            2.0,
            3072.0,
            1_270,
        )
        .expect("meal 3"),
    ];

    let selected_id = recipes[0].id;
    let base_servings = recipes[0].base_servings;
    let edit_form = EditRecipeForm {
        title: recipes[0].title.clone(),
        servings: base_servings,
        notes: edit_notes.into(),
        visibility: recipes[0].visibility,
        ..EditRecipeForm::from_recipe(&recipes[0], true)
    };

    let demo_runtime = MiseRuntime::open_demo();
    let _ = demo_runtime.set_locale_preference(LocalePreference::Explicit(locale));
    let demo_slots = demo_runtime.snapshot();
    MiseUiState {
        screen: MiseScreen::Library,
        appearance: ThemeAppearance::Light,
        locale_preference: LocalePreference::Explicit(locale),
        i18n: i18n.clone(),
        viewport_width: 1040.0,
        safe_area_top: 0.0,
        safe_area_bottom: 0.0,
        runtime: Some(demo_runtime),
        kitchen_profile: KitchenProfile {
            onboarding_completed: true,
            ..KitchenProfile::default()
        },
        shopping_list: mise_core::build_shopping_list(
            &meal_entries
                .iter()
                .filter_map(|e| {
                    recipes
                        .iter()
                        .find(|r| r.id == e.recipe_id)
                        .map(|r| (r.clone(), e.servings))
                })
                .collect::<Vec<_>>(),
            &[],
            0,
        ),
        recipes,
        collections,
        selected_recipe_id: Some(selected_id),
        active_sessions: vec![session],
        tray_timers: vec![timer],
        pending_drafts: vec![draft],
        meal_plan: meal_entries,
        edit_form,
        detail_servings: base_servings,
        logged_days: vec![
            (2026, 12, 3),
            (2026, 12, 6),
            (2026, 12, 9),
            (2026, 12, 12),
            (2026, 12, 15),
            (2026, 12, 19),
            (2026, 12, 22),
            (2026, 12, 25),
            (2026, 12, 26),
        ],
        detail_footer_slots: demo_slots
            .detail_footer_slots
            .into_iter()
            .map(|s| localize_sample_ui_slot(s, &i18n))
            .collect(),
        library_sidebar_slots: demo_slots
            .library_sidebar_slots
            .into_iter()
            .map(|s| localize_sample_ui_slot(s, &i18n))
            .collect(),
        cook_overlay_slots: demo_slots
            .cook_overlay_slots
            .into_iter()
            .map(|s| localize_sample_ui_slot(s, &i18n))
            .collect(),
        ..MiseUiState::default()
    }
}

pub fn build_demo_viewport(
    viewport_width: f32,
    screen: MiseScreen,
    appearance: ThemeAppearance,
) -> MiseUiState {
    build_demo_viewport_locale(viewport_width, screen, appearance, AppLocale::ZhCn)
}

pub fn build_demo_viewport_locale(
    viewport_width: f32,
    screen: MiseScreen,
    appearance: ThemeAppearance,
    locale: AppLocale,
) -> MiseUiState {
    let mut state = build_demo_state_for(locale);
    state.viewport_width = viewport_width;
    state.screen = screen;
    state.appearance = appearance;
    state
}
