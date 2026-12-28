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
    assert!(contains_text(grid_tree, "私房厨房工作台"));
    assert!(contains_text(grid_tree, "双栏视图"));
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
