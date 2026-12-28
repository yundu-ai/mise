use ironside_core::widget::{WidgetKind, WidgetTree};
use ironside_engine::runtime::Runtime;
use mise_features::{MiseScreen, ThemeAppearance};

use crate::MobileApp;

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
fn phone_viewport_uses_bottom_tab_bar_and_ipad_landscape_activates_master_detail() {
    // 1. iPhone portrait (390pt) -> bottom 4-tab bar, no tablet top bar.
    let phone = MobileApp::with_demo_viewport(390.0, MiseScreen::MealPlan, ThemeAppearance::Light);
    let mut rt_phone = Runtime::new();
    rt_phone.mount(phone);
    let phone_tree = rt_phone.widget_tree().expect("phone tree");
    assert!(contains_semantic_key(
        phone_tree,
        "mise/mobile/bottom_tab_bar"
    ));
    assert!(!contains_semantic_key(phone_tree, "mise/mobile/tablet_nav"));
    assert!(contains_text(phone_tree, "今晚吃什么"));

    // 2. iPad landscape (1024pt) -> top tablet segmented nav + desktop-like two-pane Master-Detail!
    let ipad =
        MobileApp::with_demo_viewport(1024.0, MiseScreen::RecipeDetail, ThemeAppearance::Light);
    let mut rt_ipad = Runtime::new();
    rt_ipad.mount(ipad);
    let ipad_tree = rt_ipad.widget_tree().expect("ipad tree");
    assert!(!contains_semantic_key(
        ipad_tree,
        "mise/mobile/bottom_tab_bar"
    ));
    assert!(contains_semantic_key(ipad_tree, "mise/mobile/tablet_nav"));
    // Both master list items AND active recipe detail render together side-by-side.
    assert!(contains_text(ipad_tree, "清炖白萝卜牛腩"));
    assert!(contains_text(ipad_tree, "食材清单"));
    assert!(contains_text(ipad_tree, "烹饪步骤"));

    // 3. CookSession hides bottom bar & guarantees zero ads.
    let cook = MobileApp::with_demo_viewport(390.0, MiseScreen::Cooking, ThemeAppearance::Light);
    let mut rt_cook = Runtime::new();
    rt_cook.mount(cook);
    let cook_tree = rt_cook.widget_tree().expect("cook tree");
    assert!(!contains_semantic_key(
        cook_tree,
        "mise/mobile/bottom_tab_bar"
    ));
    assert!(!contains_text(cook_tree, "推广"));
}

#[test]
fn mobile_english_locale_renders_zero_leaked_chinese_copy() {
    for width in [390.0, 1024.0] {
        for screen in MiseScreen::ALL {
            let app = MobileApp::with_demo_viewport_locale(
                width,
                screen,
                ThemeAppearance::Light,
                mise_i18n::AppLocale::EnUs,
            );
            let mut rt = Runtime::new();
            rt.mount(app);
            let tree = rt.widget_tree().expect("mobile en tree");
            let leaked = collect_cjk_texts(tree);
            assert!(
                leaked.is_empty(),
                "leaked CJK text on mobile width={width} screen={screen:?} (en-US): {leaked:?}"
            );
        }
    }
}

fn collect_cjk_texts(tree: &WidgetTree) -> Vec<String> {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, out: &mut Vec<String>) {
        let Some(w) = tree.get(id) else {
            return;
        };
        if let WidgetKind::Text(ref t) = *w.kind() {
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
