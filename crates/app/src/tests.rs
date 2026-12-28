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
    assert!(contains_text(dark_tree, "沉浸式做菜"));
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
            // Editorial recipe cards + direct meal-planning CTA replace decorative dashboard charts.
            assert!(contains_text(tree, "川味麻婆豆腐"));
            assert!(contains_text(tree, "排入今晚"));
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

#[test]
fn persistent_app_seeds_once_persists_edits_never_reseeds_deleted_and_supports_import_and_reload() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("mise-app-data");

    // 1. First launch on empty dir seeds StarterPack once and mounts toolbar controls.
    let initial_count = {
        let app = MiseApp::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light)
            .expect("first persistent open");
        let sig = app.state_signal();
        let snap = sig.get_untracked();
        assert!(snap.recipes.len() >= 4);
        assert!(snap.collections.len() >= 3);
        let initial_count = snap.recipes.len();

        // Mount InboxSync screen and assert 导入菜谱包 + 重载预置菜谱 controls live cleanly off the main feed.
        let sig = app.state_signal();
        sig.update(|st| {
            st.kitchen_profile.onboarding_completed = true;
            st.screen = MiseScreen::InboxSync;
        });
        let mut runtime = Runtime::new();
        let _root = runtime.mount(app);
        let tree = runtime.widget_tree().expect("mounted tree");
        assert!(contains_text(tree, "导入菜谱包"));
        assert!(contains_text(tree, "重载预置菜谱"));

        // Edit the first recipe via UI form save -> persisted to SQLite.
        sig.update(|st| {
            st.edit_form.title = "Edited Persistent Starter Dish".into();
            crate::save_edit_form_in_state(st);
        });
        assert!(
            sig.get_untracked()
                .recipes
                .iter()
                .any(|r| r.title == "Edited Persistent Starter Dish")
        );
        initial_count
    };

    // 2. Second launch preserves the edit, then deletes ALL recipes.
    {
        let app = MiseApp::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light)
            .expect("second persistent open");
        let sig = app.state_signal();
        let ids: Vec<_> = sig.get_untracked().recipes.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), initial_count);
        assert!(
            sig.get_untracked()
                .recipes
                .iter()
                .any(|r| r.title == "Edited Persistent Starter Dish")
        );
        for rid in ids {
            sig.update(|st| crate::delete_recipe_in_state(st, rid));
        }
        assert!(sig.get_untracked().recipes.is_empty());
    }

    // 3. Third launch after deleting everything: must NOT re-seed StarterPack!
    {
        let app = MiseApp::open_persistent(&data_dir, 390.0, ThemeAppearance::WarmCharcoalDark)
            .expect("third persistent open");
        let sig = app.state_signal();
        assert!(
            sig.get_untracked().recipes.is_empty(),
            "deleting all starter recipes must never trigger automatic re-seeding"
        );

        // Manual local .mise bundle import succeeds and persists.
        let bundle_file = dir.path().join("custom.mise");
        let starter_bytes = mise_store::build_starter_pack_bundle_bytes().unwrap();
        std::fs::write(&bundle_file, starter_bytes).unwrap();
        sig.update(|st| {
            crate::import_bundle_in_state(st, Some(bundle_file.to_str().unwrap()));
        });
        assert_eq!(sig.get_untracked().recipes.len(), initial_count);

        // Delete one recipe and explicitly reload StarterPack on demand.
        let drop_id = sig.get_untracked().recipes[0].id;
        sig.update(|st| crate::delete_recipe_in_state(st, drop_id));
        assert_eq!(sig.get_untracked().recipes.len(), initial_count - 1);

        sig.update(crate::reload_starter_pack_in_state);
        assert_eq!(sig.get_untracked().recipes.len(), initial_count);
    }
}

#[test]
fn declarative_ui_plugin_slots_render_dispatch_gated_actions_and_clear_immediately_on_unload() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = MiseApp::open_persistent(dir.path().join("slot-db"), 1040.0, ThemeAppearance::Light)
        .expect("open persistent app with plugins");
    let sig = app.state_signal();
    let mut runtime = Runtime::new();
    let _root = runtime.mount(app);

    // 1. Library screen hides developer plugin toolbox for C1 default, and shows it in developer mode.
    sig.update(|st| st.kitchen_profile.onboarding_completed = true);
    runtime.update();
    let c1_tree = runtime.widget_tree().expect("c1 library tree");
    assert!(!contains_text(c1_tree, "Cookbook Toolbox"));
    sig.update(|st| st.kitchen_profile.developer_mode_enabled = true);
    runtime.update();
    let lib_tree = runtime.widget_tree().expect("library tree");
    assert!(contains_semantic_key(
        lib_tree,
        "mise/plugin_slot/library_sidebar_tab"
    ));
    assert!(contains_text(lib_tree, "Cookbook Toolbox"));

    // 2. RecipeDetail renders `recipe_detail_footer` plugin slot cleanly.
    sig.update(|st| st.screen = MiseScreen::RecipeDetail);
    runtime.update();
    let det_tree = runtime.widget_tree().expect("detail tree");
    assert!(contains_semantic_key(
        det_tree,
        "mise/plugin_slot/recipe_detail_footer"
    ));
    assert!(contains_text(det_tree, "Nutrition & Balance Lens"));

    // 3. Cooking screen renders `cook_session_overlay` AND authorized native view island.
    sig.update(|st| st.screen = MiseScreen::Cooking);
    runtime.update();
    let cook_tree = runtime.widget_tree().expect("cooking tree");
    assert!(contains_semantic_key(
        cook_tree,
        "mise/plugin_slot/cook_session_overlay"
    ));
    assert!(contains_semantic_key(
        cook_tree,
        "mise/island/kitchen_copilot"
    ));
    assert!(contains_text(cook_tree, "Kitchen Copilot Overlay"));

    // 4. Capability-gated dispatch: authorized action succeeds, unauthorized destructive action blocked.
    let mut authorized_ok = false;
    let mut unauthorized_ok = true;
    sig.update(|st| {
        authorized_ok = crate::dispatch_plugin_slot_action_in_state(
            st,
            mise_plugins::SAMPLE_NUTRITION_PLUGIN_ID,
            "mise.search_recipes",
            serde_json::json!({ "text": null }),
        );
        unauthorized_ok = crate::dispatch_plugin_slot_action_in_state(
            st,
            mise_plugins::SAMPLE_NUTRITION_PLUGIN_ID,
            "mise.delete_recipe",
            serde_json::json!({ "recipe_id": "00000000-0000-0000-0000-000000000000" }),
        );
    });
    assert!(
        authorized_ok,
        "authorized plugin button dispatch must succeed"
    );
    assert!(
        !unauthorized_ok,
        "unauthorized destructive plugin button dispatch must be blocked"
    );

    // 5. Deactivate, fail, and unload plugins -> UI slot nodes vanish immediately from mounted tree!
    let (p_nut, p_side, p_cook) = {
        let st = sig.get_untracked();
        let host = st.plugin_host.as_ref().unwrap().0.lock().unwrap();
        (
            host.find_plugin_by_key(mise_plugins::SAMPLE_NUTRITION_PLUGIN_ID)
                .unwrap(),
            host.find_plugin_by_key(mise_plugins::SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID)
                .unwrap(),
            host.find_plugin_by_key(mise_plugins::SAMPLE_KITCHEN_ASSIST_PLUGIN_ID)
                .unwrap(),
        )
    };

    sig.update(|st| crate::fail_plugin_in_state(st, p_cook, "simulated plugin crash"));
    runtime.update();
    let cook_after = runtime.widget_tree().expect("cooking tree after failure");
    assert!(!contains_semantic_key(
        cook_after,
        "mise/plugin_slot/cook_session_overlay"
    ));
    assert!(!contains_semantic_key(
        cook_after,
        "mise/island/kitchen_copilot"
    ));

    sig.update(|st| {
        crate::deactivate_plugin_in_state(st, p_nut);
        st.screen = MiseScreen::RecipeDetail;
    });
    runtime.update();
    let det_after = runtime.widget_tree().expect("detail tree after deactivate");
    assert!(!contains_semantic_key(
        det_after,
        "mise/plugin_slot/recipe_detail_footer"
    ));

    sig.update(|st| {
        crate::unload_plugin_in_state(st, p_side);
        st.screen = MiseScreen::Library;
    });
    runtime.update();
    let lib_after = runtime.widget_tree().expect("library tree after unload");
    assert!(!contains_semantic_key(
        lib_after,
        "mise/plugin_slot/library_sidebar_tab"
    ));
}
