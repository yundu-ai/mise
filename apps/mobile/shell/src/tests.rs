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

#[test]
fn mobile_draft_action_rail_opens_inside_the_card_on_tap() {
    use ironside_core::geometry::{Point, Size};
    use ironside_core::scene::DrawCall;
    use ironside_widget::UiTestHarness;

    let app = MobileApp::with_demo_viewport(366.0, MiseScreen::DraftReview, ThemeAppearance::Light);
    let anim = app.anim_signal();
    anim.update(|a| {
        a.generation_done = true;
        a.generation_progress = 1.0;
        a.generation_reveal = 1.0;
    });
    let mut harness = UiTestHarness::mount(app, Size::new(366.0, 813.0));
    assert!(!harness.rendered_texts().iter().any(|t| t == "重播"));

    let _ = harness
        .click_at(Point::new(136.0, 236.0))
        .expect("tap on the done generation card");
    harness.update();
    assert!(
        harness.rendered_texts().iter().any(|t| t == "重播"),
        "tapping the done card inside the mobile scroll viewport should reveal its action rail"
    );

    let circle = harness
        .scene()
        .draw_calls
        .iter()
        .find_map(|dc| match dc {
            DrawCall::Rectangle { rect, .. }
                if (rect.width - 32.0).abs() < 0.5 && (rect.height - 32.0).abs() < 0.5 =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("replay button circle is drawn");
    // On the 366pt mobile layout the generation card occupies ~x 16..256, y 125..347.
    assert!(
        circle.x >= 16.0
            && circle.y >= 125.0
            && circle.x + circle.width <= 256.0
            && circle.y + circle.height <= 347.0,
        "action rail drifted outside the generation card: {circle:?}"
    );

    let center = Point::new(
        circle.x + circle.width / 2.0,
        circle.y + circle.height / 2.0,
    );
    let _ = harness.click_at(center).expect("tap on the replay button");
    harness.update();
    assert!(
        !harness.rendered_texts().iter().any(|t| t == "重播"),
        "tapping replay should restart generation and collapse the rail"
    );
}
