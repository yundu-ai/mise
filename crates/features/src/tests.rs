use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::widget::{WidgetKind, WidgetTree};
use ironside_engine::runtime::Runtime;
use ironside_reactivity::Signal;
use mise_core::{CookSession, CookingTimer, IngredientLine, NoopPlatformBridge, Recipe};

use crate::{
    EditorialPalette, IMG_BEEF_RADISH, IMG_GINGER_NOODLES, IMG_MISO_SALMON, IMG_STEAMED_EGG,
    MiseScreen, MiseUiState, ThemeAppearance, build_builtin_bitmap_registry, demo,
    segment_after_key, views,
};

struct TestFeatureHost {
    state: Signal<MiseUiState>,
    allow_master_detail: bool,
}

impl TestFeatureHost {
    fn new(state: Signal<MiseUiState>, allow_master_detail: bool) -> Self {
        Self {
            state,
            allow_master_detail,
        }
    }
}

impl Component for TestFeatureHost {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.state.get();
        crate::sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();
        let body = views::render_screen_content(
            self.state,
            &snap,
            palette,
            layout,
            self.allow_master_detail,
        );
        let mut children = vec![body];
        if !snap.tray_timers.is_empty() && snap.screen != MiseScreen::Cooking {
            children.push(views::global_timer_tray(self.state, &snap, palette));
        }
        WidgetNode::container(children)
    }
}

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
fn builtin_bitmap_registry_matches_expected_dish_image_ids() {
    let reg = build_builtin_bitmap_registry();
    assert_eq!(reg.len(), 4);
    assert!(reg.get(IMG_GINGER_NOODLES).is_some());
    assert!(reg.get(IMG_MISO_SALMON).is_some());
    assert!(reg.get(IMG_BEEF_RADISH).is_some());
    assert!(reg.get(IMG_STEAMED_EGG).is_some());
}

#[test]
fn feature_views_render_native_form_and_persistent_timer_tray() {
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

    ui_state.navigate(MiseScreen::Cooking, &mut bridge);
    assert!(bridge.keep_awake_enabled);
    ui_state.navigate(MiseScreen::EditRecipe, &mut bridge);
    assert!(!bridge.keep_awake_enabled);

    let sig = Signal::new(ui_state);
    let mut runtime = Runtime::new();
    let _root = runtime.mount(TestFeatureHost::new(sig, true));
    let tree = runtime.widget_tree().expect("mounted widget tree");

    assert_eq!(count_native_placeholders(tree), 7);
    assert!(contains_text(tree, "07:00 · Broil salmon"));

    sig.update(|s| {
        s.appearance = ThemeAppearance::WarmCharcoalDark;
        s.screen = MiseScreen::Cooking;
    });
    runtime.update();
    let dark_tree = runtime.widget_tree().expect("updated tree");
    assert!(contains_text(dark_tree, "退出"));
    assert!(contains_text(dark_tree, "07:00"));
}

#[test]
fn adaptive_grid_and_master_detail_split_render_across_compact_and_wide_viewports() {
    for &(screen, expected) in &[
        (MiseScreen::MealPlan, "今晚吃什么"),
        (MiseScreen::Shopping, "导出提醒事项"),
        (MiseScreen::Library, "姜葱捞面"),
        (MiseScreen::RecipeDetail, "食材清单"),
        (MiseScreen::Cooking, "退出"),
        (MiseScreen::DraftReview, "核对并编辑"),
    ] {
        let sig = Signal::new(demo::build_demo_viewport(
            390.0,
            screen,
            ThemeAppearance::Light,
        ));
        let mut rt = Runtime::new();
        rt.mount(TestFeatureHost::new(sig, true));
        let tree = rt.widget_tree().expect("mobile tree");
        if expected.starts_with("mise/") {
            assert!(contains_semantic_key(tree, expected));
        } else {
            assert!(contains_text(tree, expected));
        }
    }

    // Wide iPad/Desktop Master-Detail shows BOTH the recipe list AND the selected detail side-by-side.
    let mut wide_state =
        demo::build_demo_viewport(1040.0, MiseScreen::Library, ThemeAppearance::Light);
    wide_state.desktop_split_library = true;
    let wide_sig = Signal::new(wide_state);
    let mut wide_rt = Runtime::new();
    wide_rt.mount(TestFeatureHost::new(wide_sig, true));
    let wide_tree = wide_rt.widget_tree().expect("wide split tree");
    assert!(contains_text(wide_tree, "清炖白萝卜牛腩"));
    assert!(contains_text(wide_tree, "食材清单"));
    assert!(contains_text(wide_tree, "烹饪步骤"));
}

#[test]
fn tick_timers_and_segmented_pills_key_navigation_work() {
    let mut state = MiseUiState::default();
    let timer = CookingTimer::start("Simmer", 10, None, None, 1_000).unwrap();
    state.tray_timers.push(timer);
    assert!(state.tick_timers(1_000));
    assert_eq!(state.tray_timers[0].remaining_ms, 9_000);

    use ironside_core::component::Key;
    assert_eq!(segment_after_key(0, 4, &Key::ArrowRight), Some(1));
    assert_eq!(segment_after_key(0, 4, &Key::ArrowLeft), Some(0));
    assert_eq!(segment_after_key(1, 4, &Key::End), Some(3));
    assert_eq!(segment_after_key(3, 4, &Key::Home), Some(0));
    assert_eq!(segment_after_key(0, 0, &Key::ArrowRight), None);
}

#[test]
fn natural_ingredient_editor_round_trips_without_pipes_across_reopen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("natural-editor");
    let rid = {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
        st.selected_recipe_id = None;
        st.edit_form = crate::EditRecipeForm {
            title: "家常萝卜炖牛腩".into(),
            servings: 2.0,
            ingredients: "200g 面粉\n白萝卜 400g 滚刀切块\n生抽 1.5 勺\n盐 少许".into(),
            steps: "焯水后小火慢炖 40 分钟\n加入白萝卜再炖 15 分钟".into(),
            ..Default::default()
        };
        st.save_edit_form();
        assert_eq!(st.screen, MiseScreen::RecipeDetail);
        assert!(
            !st.edit_form.ingredients.contains('|'),
            "natural editor formatting must not emit pipe syntax"
        );
        st.selected_recipe_id.expect("saved recipe id")
    };

    let mut reopened =
        MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
    reopened.select_recipe(rid);
    let recipe = reopened.selected_recipe().expect("reopened recipe").clone();
    assert_eq!(recipe.ingredients.len(), 4);
    assert_eq!(recipe.ingredients[0].name, "面粉");
    assert_eq!(recipe.ingredients[0].quantity, Some(200.0));
    assert_eq!(recipe.ingredients[0].unit.as_deref(), Some("g"));
    assert_eq!(recipe.ingredients[1].name, "白萝卜");
    assert_eq!(recipe.ingredients[1].quantity, Some(400.0));
    assert_eq!(recipe.ingredients[1].note.as_deref(), Some("滚刀切块"));
    assert_eq!(recipe.ingredients[2].quantity, Some(1.5));
    assert_eq!(recipe.ingredients[3].quantity, None);
    assert_eq!(recipe.ingredients[3].note.as_deref(), Some("少许"));

    assert!(reopened.add_meal_plan(
        &mise_runtime::local_day(0),
        mise_core::MealSlot::Dinner,
        rid,
        4.0
    ));
    let radish = reopened
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "白萝卜")
        .expect("scaled radish in shopping list");
    assert_eq!(radish.amounts[0].quantity, Some(800.0));
}

#[test]
fn persistent_state_routes_all_mutations_through_runtime_and_survives_restart() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("mise-features-data");

    let initial_count = {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
        assert!(st.recipes.len() >= 4);
        assert!(st.collections.len() >= 3);
        let initial_count = st.recipes.len();

        st.complete_onboarding();
        assert!(st.kitchen_profile.onboarding_completed);
        assert!(st.meal_plan.is_empty());
        assert!(st.shopping_list.is_empty());

        st.edit_form.title = "Edited Persistent Starter Dish".into();
        st.save_edit_form();
        assert!(
            st.recipes
                .iter()
                .any(|r| r.title == "Edited Persistent Starter Dish")
        );
        initial_count
    };

    {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
        assert!(st.kitchen_profile.onboarding_completed);
        assert!(st.meal_plan.is_empty());
        assert!(st.shopping_list.is_empty());
        let ids: Vec<_> = st.recipes.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), initial_count);
        assert!(
            st.recipes
                .iter()
                .any(|r| r.title == "Edited Persistent Starter Dish")
        );
        for rid in ids {
            st.delete_recipe(rid);
        }
        assert!(st.recipes.is_empty());
    }

    {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 390.0, ThemeAppearance::WarmCharcoalDark)
                .unwrap();
        assert!(st.recipes.is_empty());

        let bundle_file = dir.path().join("custom.mise");
        let starter_bytes = mise_store::build_starter_pack_bundle_bytes().unwrap();
        std::fs::write(&bundle_file, starter_bytes).unwrap();
        st.import_bundle(Some(bundle_file.to_str().unwrap()));
        assert_eq!(st.recipes.len(), initial_count);

        let drop_id = st.recipes[0].id;
        st.delete_recipe(drop_id);
        assert_eq!(st.recipes.len(), initial_count - 1);

        st.reload_starter_pack();
        assert_eq!(st.recipes.len(), initial_count);
    }
}

#[test]
fn declarative_ui_plugin_slots_render_dispatch_gated_actions_and_clear_on_unload() {
    let dir = tempfile::tempdir().expect("tempdir");
    let st =
        MiseUiState::open_persistent(dir.path().join("slot-db"), 1040.0, ThemeAppearance::Light)
            .expect("open persistent state");
    let sig = Signal::new(st);
    let mut runtime = Runtime::new();
    let _root = runtime.mount(TestFeatureHost::new(sig, false));

    sig.update(|s| s.kitchen_profile.onboarding_completed = true);
    runtime.update();
    assert!(!contains_text(
        runtime.widget_tree().unwrap(),
        "Cookbook Toolbox"
    ));

    sig.update(|s| s.kitchen_profile.developer_mode_enabled = true);
    runtime.update();
    let lib_tree = runtime.widget_tree().unwrap();
    assert!(contains_semantic_key(
        lib_tree,
        "mise/plugin_slot/library_sidebar_tab"
    ));
    assert!(contains_text(lib_tree, "Cookbook Toolbox"));

    sig.update(|s| s.screen = MiseScreen::RecipeDetail);
    runtime.update();
    let det_tree = runtime.widget_tree().unwrap();
    assert!(contains_semantic_key(
        det_tree,
        "mise/plugin_slot/recipe_detail_footer"
    ));
    assert!(contains_text(det_tree, "Nutrition & Balance Lens"));

    sig.update(|s| s.screen = MiseScreen::Cooking);
    runtime.update();
    let cook_tree = runtime.widget_tree().unwrap();
    assert!(contains_semantic_key(
        cook_tree,
        "mise/plugin_slot/cook_session_overlay"
    ));
    assert!(contains_semantic_key(
        cook_tree,
        "mise/island/kitchen_copilot"
    ));

    let mut authorized_ok = false;
    let mut unauthorized_ok = true;
    sig.update(|s| {
        authorized_ok = s.dispatch_plugin_slot_action(
            mise_plugins::SAMPLE_NUTRITION_PLUGIN_ID,
            "mise.search_recipes",
            serde_json::json!({ "text": null }),
        );
        unauthorized_ok = s.dispatch_plugin_slot_action(
            mise_plugins::SAMPLE_NUTRITION_PLUGIN_ID,
            "mise.delete_recipe",
            serde_json::json!({ "recipe_id": "00000000-0000-0000-0000-000000000000" }),
        );
    });
    assert!(authorized_ok);
    assert!(!unauthorized_ok);

    let (p_nut, p_side, p_cook) = {
        let s = sig.get_untracked();
        let host_arc = s.runtime.as_ref().unwrap().plugin_host_handle();
        let host = host_arc.lock().unwrap();
        (
            host.find_plugin_by_key(mise_plugins::SAMPLE_NUTRITION_PLUGIN_ID)
                .unwrap(),
            host.find_plugin_by_key(mise_plugins::SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID)
                .unwrap(),
            host.find_plugin_by_key(mise_plugins::SAMPLE_KITCHEN_ASSIST_PLUGIN_ID)
                .unwrap(),
        )
    };

    sig.update(|s| s.fail_plugin(p_cook, "simulated crash"));
    runtime.update();
    assert!(!contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/cook_session_overlay"
    ));

    sig.update(|s| {
        s.deactivate_plugin(p_nut);
        s.screen = MiseScreen::RecipeDetail;
    });
    runtime.update();
    assert!(!contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/recipe_detail_footer"
    ));

    sig.update(|s| {
        s.unload_plugin(p_side);
        s.screen = MiseScreen::Library;
    });
    runtime.update();
    assert!(!contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/library_sidebar_tab"
    ));
}

#[test]
fn starter_pack_persistent_recipes_always_resolve_builtin_cover_images() {
    let dir = tempfile::tempdir().expect("temp dir");
    let state = MiseUiState::open_persistent(dir.path(), 390.0, ThemeAppearance::Light)
        .expect("open persistent starter pack");
    assert!(
        !state.recipes.is_empty(),
        "StarterPack should seed built-in recipes on first launch"
    );
    for recipe in &state.recipes {
        assert!(
            state.library_cover(recipe).is_some(),
            "StarterPack recipe '{}' ({:?}) must resolve a bundled dish cover photo",
            recipe.title,
            recipe.origin
        );
    }
}

mod household;
