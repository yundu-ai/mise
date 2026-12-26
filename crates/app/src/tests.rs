use ironside_core::widget::{WidgetKind, WidgetTree};
use ironside_engine::runtime::Runtime;
use ironside_reactivity::Signal;
use mise_core::{CookSession, CookingTimer, IngredientLine, Recipe};

use crate::{
    EditorialPalette, MiseApp, MiseScreen, MiseUiState, NoopPlatformBridge, ThemeAppearance,
};

fn count_native_placeholders(tree: &WidgetTree) -> usize {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId) -> usize {
        let Some(w) = tree.get(id) else {
            return 0;
        };
        let is_native = matches!(w.kind(), WidgetKind::Placeholder { .. })
            || w.semantics().is_some_and(|s| s.native_control.is_some());
        let children: usize = w.children().iter().map(|&c| walk(tree, c)).sum();
        usize::from(is_native) + children
    }
    walk(tree, tree.root_id())
}

fn contains_text(tree: &WidgetTree, needle: &str) -> bool {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, needle: &str) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if let WidgetKind::Text(ref t) = *w.kind() {
            if t.contains(needle) {
                return true;
            }
        }
        w.children().iter().any(|&c| walk(tree, c, needle))
    }
    walk(tree, tree.root_id(), needle)
}

#[test]
fn editorial_shell_renders_all_screens_native_form_and_persistent_timer_tray() {
    let mut recipe = Recipe::new("Miso Butter Salmon", 2.0, 1_000).unwrap();
    recipe.ingredients.push(
        IngredientLine::new("Salmon Fillet", 1024.0)
            .unwrap()
            .with_amount(320.0, "g")
            .unwrap(),
    );
    let session = CookSession::start(&recipe, 2.0, 1_100).unwrap();
    let timer = CookingTimer::start("Broil salmon", 420, Some(session.id), None, 1_200).unwrap();

    let mut ui_state = MiseUiState::with_sample_recipe(recipe);
    ui_state.active_sessions.push(session);
    let mut bridge = NoopPlatformBridge::default();
    ui_state.attach_timer(timer, &mut bridge);
    assert_eq!(bridge.scheduled.len(), 1);
    assert_eq!(bridge.scheduled[0].fire_after_secs, 420);

    // Navigating to Cooking enables keep-awake; leaving disables it.
    ui_state.navigate(MiseScreen::Cooking, &mut bridge);
    assert!(bridge.keep_awake_enabled);
    ui_state.navigate(MiseScreen::EditRecipe, &mut bridge);
    assert!(!bridge.keep_awake_enabled);

    // Verify adaptive Light & Warm Charcoal Dark palettes differ meaningfully.
    let light = EditorialPalette::for_appearance(ThemeAppearance::Light);
    let dark = EditorialPalette::for_appearance(ThemeAppearance::WarmCharcoalDark);
    assert_ne!(light.canvas, dark.canvas);

    // Mount full component tree through Ironside Runtime on EditRecipe screen.
    let sig = Signal::new(ui_state);
    let mut runtime = Runtime::new();
    let _root_id = runtime.mount(MiseApp::new(sig.clone()));
    let tree = runtime.widget_tree().expect("mounted widget tree");

    // Verify all 6 unified `.native()` controls AND the persistent global timer tray are mounted.
    assert_eq!(
        count_native_placeholders(tree),
        6,
        "expected all 6 unified .native() controls in EditRecipe form"
    );
    assert!(contains_text(tree, "Broil salmon · 07:00"));

    // Switch to Warm Charcoal Dark + Cooking screen and verify timer tray stays visible.
    sig.update(|s| {
        s.appearance = ThemeAppearance::WarmCharcoalDark;
        s.screen = MiseScreen::Cooking;
    });
    runtime.update();
    let dark_tree = runtime.widget_tree().expect("updated widget tree");
    assert!(contains_text(dark_tree, "IMMERSIVE COOK SESSION"));
    assert!(contains_text(dark_tree, "Broil salmon · 07:00"));
}

fn contains_semantic_key(tree: &WidgetTree, key_str: &str) -> bool {
    let prefix = format!("{key_str}/");
    fn walk(
        tree: &WidgetTree,
        id: ironside_core::types::WidgetId,
        key_str: &str,
        prefix: &str,
    ) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if w.semantics()
            .is_some_and(|s| s.key.as_str() == key_str || s.key.as_str().starts_with(prefix))
        {
            return true;
        }
        w.children().iter().any(|&c| walk(tree, c, key_str, prefix))
    }
    walk(tree, tree.root_id(), key_str, &prefix)
}

#[test]
fn all_twenty_mise_ui_controls_mount_across_mise_screens() {
    let checks: &[(MiseScreen, &[&str])] = &[
        (
            MiseScreen::Library,
            &[
                "mise/shell/action_fan",
                "mise/shell/nav_pills",
                "mise/shell/floating_dock",
                "mise/library/weekly_bars",
                "mise/library/rhythm_tile",
                "mise/library/prep_dots",
                "mise/library/meal_tile",
                "mise/library/cuisine_bubbles",
                "mise/library/cook_calendar",
            ],
        ),
        (
            MiseScreen::RecipeDetail,
            &[
                "mise/detail/servings_stepper",
                "mise/detail/ingredients_receipt",
                "mise/detail/steps_stack",
                "mise/detail/flavor_tiles",
            ],
        ),
        (
            MiseScreen::Cooking,
            &[
                "mise/cooking/step_gauge",
                "mise/cooking/timer_gauge",
                "mise/cooking/step_pager",
                "mise/cooking/timer_dial",
            ],
        ),
        (
            MiseScreen::DraftReview,
            &[
                "mise/drafts/generation_card",
                "mise/drafts/scan_frame",
                "mise/drafts/verification_sheet",
            ],
        ),
    ];

    for &(screen, expected_keys) in checks {
        let app = MiseApp::with_demo_viewport(1040.0, screen, ThemeAppearance::Light);
        let mut runtime = Runtime::new();
        let _root = runtime.mount(app);
        let tree = runtime.widget_tree().expect("mounted widget tree");
        for &key in expected_keys {
            assert!(
                contains_semantic_key(tree, key),
                "expected semantic key `{key}` to be mounted on screen {screen:?}"
            );
        }
        if screen == MiseScreen::Library {
            // PlateGrid + SpiralBinder are mounted alongside the keyed dashboard controls.
            assert!(contains_text(tree, "川味麻婆豆腐"));
            assert!(contains_text(tree, "COOK LOG JOURNAL"));
        }
    }
}

#[test]
fn tick_timers_and_anim_clock_advance_independently() {
    let mut state = MiseUiState::default();
    let timer = CookingTimer::start("Simmer", 10, None, None, 1_000).unwrap();
    state.tray_timers.push(timer);
    assert!(state.tick_timers(1_000));
    assert_eq!(state.tray_timers[0].remaining_ms, 9_000);

    let mut clock = crate::AnimClockState::default();
    let initial_scan = clock.scan_progress;
    let initial_secs = clock.clock_secs;
    clock.advance(50);
    assert!(clock.clock_secs > initial_secs);
    assert_ne!(clock.scan_progress, initial_scan);
}
