use ironside_core::widget::{WidgetKind, WidgetTree};
use ironside_engine::runtime::Runtime;
use mise_features::{MiseScreen, ThemeAppearance};

use crate::DesktopApp;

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

fn contains_semantic_key(tree: &WidgetTree, key: &str) -> bool {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, key: &str) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if w.semantics().is_some_and(|s| s.key.as_str() == key) {
            return true;
        }
        w.children().iter().any(|&c| walk(tree, c, key))
    }
    walk(tree, tree.root_id(), key)
}

#[test]
fn desktop_shell_mounts_persistent_sidebar_grid_and_master_detail_split() {
    let app = DesktopApp::with_demo_viewport(1280.0, MiseScreen::Library, ThemeAppearance::Light);
    let sig = app.state_signal();
    let mut rt = Runtime::new();
    rt.mount(app);

    let grid_tree = rt.widget_tree().expect("desktop grid tree");
    assert!(contains_semantic_key(grid_tree, "mise/desktop/sidebar"));
    assert!(contains_text(grid_tree, "升级 Mise Pro"));
    assert!(contains_text(grid_tree, "新建菜谱"));
    assert!(contains_text(grid_tree, "姜葱捞面"));

    // Master-Detail split renders both recipe list and active detail side-by-side.
    sig.update(|st| st.screen = MiseScreen::RecipeDetail);
    rt.update();
    let split_tree = rt.widget_tree().expect("desktop split tree");
    assert!(contains_semantic_key(split_tree, "mise/desktop/sidebar"));
    assert!(contains_text(split_tree, "清炖白萝卜牛腩"));
    assert!(contains_text(split_tree, "食材清单"));
    assert!(contains_text(split_tree, "烹饪步骤"));

    // Entering CookSession hides desktop sidebar & guarantees zero ads.
    sig.update(|st| st.screen = MiseScreen::Cooking);
    rt.update();
    let cook_tree = rt.widget_tree().expect("desktop cooking tree");
    assert!(!contains_semantic_key(cook_tree, "mise/desktop/sidebar"));
    assert!(!contains_text(cook_tree, "推广"));
    assert!(contains_text(cook_tree, "退出"));
}

#[test]
fn desktop_english_locale_renders_zero_leaked_chinese_copy() {
    for screen in MiseScreen::ALL {
        let app = DesktopApp::with_demo_viewport_locale(
            1280.0,
            screen,
            ThemeAppearance::Light,
            mise_i18n::AppLocale::EnUs,
        );
        let mut rt = Runtime::new();
        rt.mount(app);
        let tree = rt.widget_tree().expect("desktop en tree");
        let leaked = collect_cjk_texts(tree);
        assert!(
            leaked.is_empty(),
            "leaked CJK text on desktop screen {screen:?} (en-US): {leaked:?}"
        );
    }
}

fn collect_cjk_texts(tree: &WidgetTree) -> Vec<String> {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, out: &mut Vec<String>) {
        let Some(w) = tree.get(id) else {
            return;
        };
        if let WidgetKind::Text(ref t) = *w.kind() {
            // Exclude the native endonym "简体中文" shown intentionally in the language picker.
            if t != "简体中文" && t.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)) {
                out.push(t.clone());
            }
        }
        for &c in w.children() {
            walk(tree, c, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, tree.root_id(), &mut out);
    out
}

#[test]
fn desktop_edit_recipe_exposes_seven_native_controls_in_top_to_bottom_order_and_syncs_appearance() {
    use ironside_core::geometry::Size;
    use ironside_ui::DesktopApp as HostApp;

    for (appearance, expected_dark) in [
        (ThemeAppearance::Light, false),
        (ThemeAppearance::WarmCharcoalDark, true),
    ] {
        let app = DesktopApp::with_demo_viewport(1200.0, MiseScreen::EditRecipe, appearance);
        let host = HostApp::new(app, Size::new(1200.0, 1200.0), 2.0);
        let controls = host.collect_native_controls();
        let kinds: Vec<&str> = controls
            .iter()
            .map(|c| c.descriptor.kind.discriminant_name())
            .collect();
        assert_eq!(
            kinds,
            vec![
                "text_input",
                "number_input",
                "text_area",
                "text_area",
                "text_area",
                "select",
                "switch",
            ]
        );
        for pair in controls.windows(2) {
            assert!(
                pair[0].y < pair[1].y,
                "controls must be ordered top-to-bottom: {:?} vs {:?}",
                pair[0].y,
                pair[1].y
            );
        }
        for c in &controls {
            assert!(c.visible, "control {} should be visible", c.id);
            assert_eq!(c.descriptor.is_dark, expected_dark);
        }
    }
}

#[test]
fn wide_library_pages_and_searches_beyond_the_first_batch() {
    let app = DesktopApp::with_demo_library();
    let state = app.state_signal();
    state.update(|s| {
        let sample = s.recipes[0].clone();
        s.recipes = (0..24)
            .map(|i| {
                let mut recipe = sample.clone();
                recipe.id = mise_core::RecipeId::new();
                recipe.title = format!("Dinner {i:02}");
                if i == 23 {
                    recipe.ingredients[0].name = "coriander".into();
                }
                recipe
            })
            .collect();
    });
    let mut runtime = Runtime::new();
    runtime.mount(app);
    let tree = runtime.widget_tree().unwrap();
    assert!(contains_text(tree, "Dinner 09"));
    assert!(!contains_text(tree, "Dinner 23"));
    assert!(contains_text(tree, "查看更多菜谱"));
    state.update(|s| s.set_search_query("CORIANDER"));
    runtime.update();
    let tree = runtime.widget_tree().unwrap();
    assert!(contains_text(tree, "Dinner 23"));
    assert!(!contains_text(tree, "Dinner 09"));
    state.update(|s| {
        s.set_search_query("");
        s.library_limit = 30;
    });
    runtime.update();
    let tree = runtime.widget_tree().unwrap();
    for i in 0..24 {
        assert!(contains_text(tree, &format!("Dinner {i:02}")));
    }
}

#[test]
fn keyboard_plans_dinner_and_returns_to_the_filtered_library() {
    use ironside_core::component::{Key, Modifiers};
    fn press(rt: &mut Runtime, key: Key) {
        assert!(
            rt.dispatch_keyboard(key.clone(), Modifiers::default())
                .unwrap(),
            "no focus for {key:?}"
        );
        rt.update();
    }
    fn tab_to(rt: &mut Runtime, label: &str) {
        use ironside_core::types::WidgetId;
        fn find(tree: &WidgetTree, id: WidgetId, label: &str) -> Option<WidgetId> {
            let w = tree.get(id)?;
            if w.semantics().is_some_and(|s| {
                s.key.as_str() == label || s.label.as_deref().is_some_and(|l| l.contains(label))
            }) {
                return Some(id);
            }
            w.children()
                .iter()
                .find_map(|&child| find(tree, child, label))
        }
        for _ in 0..rt.widget_tree().unwrap().len() {
            press(rt, Key::Tab);
            let tree = rt.widget_tree().unwrap();
            let widget =
                find(tree, tree.root_id(), label).unwrap_or_else(|| panic!("missing {label}"));
            if rt.focused_widget() == Some(rt.nearest_focusable(widget).expect("focusable control"))
            {
                return;
            }
        }
        panic!("unreachable {label}");
    }
    let path = std::env::temp_dir().join(format!("mise-keys-{}", mise_core::RecipeId::new()));
    let open = || DesktopApp::open_persistent(&path, 1200., ThemeAppearance::Light).unwrap();
    {
        let app = open();
        let sig = app.state_signal();
        sig.update(|s| s.skip_onboarding());
        let (tx, rx) = std::sync::mpsc::channel();
        app.navigation_focus().connect(move || tx.send(()).unwrap());
        let initial = sig.get_untracked();
        let recipe = &initial.recipes[1];
        let mut rt = Runtime::new();
        rt.mount(app);
        tab_to(&mut rt, &initial.i18n.t("desktop-nav-library"));
        press(&mut rt, Key::Enter);
        assert_eq!(sig.get_untracked().screen, MiseScreen::Library);
        if rx.try_recv().is_ok() {
            super::NavigationFocus::restore(&mut rt);
        }
        tab_to(&mut rt, "mise/library/search");
        // macOS sends text edits as native control events to the focused search field.
        let widget_id = rt.focused_widget().unwrap();
        rt.dispatch_event(ironside_core::component::Event::NativeControl(
            ironside_core::native_control::NativeControlEvent::TextChanged {
                widget_id,
                value: recipe.title.clone(),
                revision: 1,
            },
        ))
        .unwrap();
        rt.update();
        assert_eq!(sig.get_untracked().search_query, recipe.title);
        tab_to(&mut rt, &recipe.title);
        press(&mut rt, Key::Enter);
        assert_eq!(sig.get_untracked().screen, MiseScreen::RecipeDetail);
        rx.try_recv().expect("recipe navigation");
        super::NavigationFocus::restore(&mut rt);
        assert_eq!(sig.get_untracked().selected_recipe_id, Some(recipe.id));
        tab_to(&mut rt, &initial.i18n.t("meal-schedule"));
        press(&mut rt, Key::Enter);
        assert!(sig.get_untracked().plan_open);
        tab_to(&mut rt, &initial.i18n.t("servings-increase"));
        let servings = sig.get_untracked().detail_servings + 1.;
        press(&mut rt, Key::Space);
        assert_eq!(sig.get_untracked().detail_servings, servings);
        tab_to(&mut rt, &initial.i18n.t("meal-save"));
        press(&mut rt, Key::Enter);
        assert_eq!(sig.get_untracked().screen, MiseScreen::MealPlan);
        rx.try_recv().expect("meal plan navigation");
        super::NavigationFocus::restore(&mut rt);
        press(&mut rt, Key::Escape);
        let state = sig.get_untracked();
        assert_eq!(state.screen, MiseScreen::Library);
        assert_eq!(state.search_query, recipe.title);
        assert_eq!(state.selected_recipe_id, Some(recipe.id));
        assert!(contains_text(rt.widget_tree().unwrap(), &recipe.title));
        let saved = open().state_signal().get_untracked();
        assert_eq!(saved.meal_plan.len(), 1);
        assert_eq!(saved.meal_plan[0].servings, servings);
        assert_eq!(saved.meal_plan[0].recipe_id, recipe.id);
    }
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn desktop_weekly_board_shortcuts_and_no_duplicate_collection_chips() {
    use ironside_core::component::{Key, Modifiers};

    let app = DesktopApp::with_demo_viewport(1200.0, MiseScreen::MealPlan, ThemeAppearance::Light);
    let sig = app.state_signal();
    let mut rt = Runtime::new();
    rt.mount(app);

    let meal_tree = rt.widget_tree().expect("desktop meal plan tree");
    assert!(contains_text(meal_tree, "本周晚餐排期"));
    assert!(contains_text(meal_tree, "当前排期已汇总"));
    assert!(contains_text(meal_tree, "味噌烤三文鱼"));
    assert!(contains_text(meal_tree, "清炖白萝卜牛腩"));

    // Adjust servings on a planned dinner and undo via Cmd+Z.
    let entry = sig.get_untracked().meal_plan[0].clone();
    sig.update(|s| {
        assert!(s.revise_meal_servings(
            entry.id,
            &entry.date,
            entry.recipe_id,
            entry.servings + 2.0
        ));
    });
    assert_eq!(
        sig.get_untracked().meal_plan[0].servings,
        entry.servings + 2.0
    );
    rt.update();
    let _ = rt.dispatch_keyboard(Key::Tab, Modifiers::default());
    rt.update();
    let cmd = Modifiers {
        meta: true,
        ..Modifiers::default()
    };
    let _ = rt.dispatch_keyboard(Key::Character("z".into()), cmd);
    rt.update();
    assert_eq!(sig.get_untracked().meal_plan[0].servings, entry.servings);

    // Cmd+F jumps to Library, where wide desktop omits duplicate collection chips (sidebar owns them).
    let _ = rt.dispatch_keyboard(Key::Character("f".into()), cmd);
    rt.update();
    assert_eq!(sig.get_untracked().screen, MiseScreen::Library);
    let lib_tree = rt.widget_tree().expect("desktop library tree");
    assert!(!contains_text(lib_tree, "全部 4"));
    assert!(contains_text(lib_tree, "全部菜谱 (4)"));

    // Cmd+N opens a clean new recipe editor.
    let _ = rt.dispatch_keyboard(Key::Character("n".into()), cmd);
    rt.update();
    let after_new = sig.get_untracked();
    assert_eq!(after_new.screen, MiseScreen::EditRecipe);
    assert!(after_new.selected_recipe_id.is_none());

    // Cooking screen hides duplicate Start Timer when current step's timer is already running,
    // and binds step 1 to scallions/ginger instead of noodles.
    sig.update(|s| {
        let first_id = s.recipes[0].id;
        s.select_recipe(first_id);
        s.screen = MiseScreen::Cooking;
    });
    rt.update();
    let cook_tree = rt.widget_tree().expect("desktop cooking tree");
    assert!(contains_text(cook_tree, "小葱段"));
    assert!(!contains_text(cook_tree, "手擀细面"));
    assert!(!contains_text(cook_tree, "启动 5 分钟计时"));
    assert!(!contains_text(cook_tree, "回到这一步"));
}
