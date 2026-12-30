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
