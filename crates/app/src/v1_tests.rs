//! Headless UI state tests verifying Mise 1.0 onboarding, progressive disclosure,
//! and strict native ad-free guardrails (`CookSession` & `Pro` tier).

use mise_core::{EntitlementTier, NativeAdPlacement};

use crate::bridge::NoopPlatformBridge;
use crate::state::{MiseScreen, MiseUiState};

#[test]
fn free_tier_shows_native_in_feed_ad_only_on_allowed_screens_and_never_in_cook_session() {
    let mut bridge = NoopPlatformBridge {
        entitlement: EntitlementTier::Free,
        enable_sample_ads: true,
        ..Default::default()
    };
    let mut state = MiseUiState::default();
    state.entitlement = EntitlementTier::Free;

    // Library feed -> allowed, displays clear "推广" badge.
    state.navigate(MiseScreen::Library, &mut bridge);
    let feed_ad = state
        .visible_native_ad(NativeAdPlacement::RecipeFeed, &bridge)
        .expect("free library feed ad");
    assert_eq!(feed_ad.badge_label, "推广");

    // RecipeDetail CookLog timeline -> allowed.
    state.navigate(MiseScreen::RecipeDetail, &mut bridge);
    assert!(
        state
            .visible_native_ad(NativeAdPlacement::CookLogTimeline, &bridge)
            .is_some()
    );

    // Entering CookSession -> 100% ad-free for EVERY placement and screen keep-awake enabled.
    state.navigate(MiseScreen::Cooking, &mut bridge);
    assert!(bridge.keep_awake_enabled);
    for placement in [
        NativeAdPlacement::RecipeFeed,
        NativeAdPlacement::CookLogTimeline,
        NativeAdPlacement::ShoppingListFooter,
        NativeAdPlacement::AiQuotaExhausted,
    ] {
        assert!(state.visible_native_ad(placement, &bridge).is_none());
    }

    // Upgrading to Mise Pro -> zero ads globally even back on Library.
    state.entitlement = EntitlementTier::Pro {
        family_shared: true,
    };
    bridge.entitlement = state.entitlement;
    state.navigate(MiseScreen::Library, &mut bridge);
    assert!(
        state
            .visible_native_ad(NativeAdPlacement::RecipeFeed, &bridge)
            .is_none()
    );
}

#[test]
fn meal_plan_and_inbox_sync_screens_build_across_compact_and_expanded_viewports() {
    use crate::{MiseApp, ThemeAppearance};
    use ironside_core::widget::{WidgetKind, WidgetTree};
    use ironside_engine::runtime::Runtime;

    fn has_text(tree: &WidgetTree, needle: &str) -> bool {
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

    for width in [390.0_f32, 768.0, 1280.0] {
        let mut rt_plan = Runtime::new();
        rt_plan.mount(MiseApp::with_demo_viewport(
            width,
            MiseScreen::MealPlan,
            ThemeAppearance::Light,
        ));
        let plan_tree = rt_plan.widget_tree().expect("meal plan tree");
        assert!(has_text(plan_tree, "今晚吃什么"));
        assert!(has_text(plan_tree, "本周晚餐安排"));

        let mut rt_shop = Runtime::new();
        rt_shop.mount(MiseApp::with_demo_viewport(
            width,
            MiseScreen::Shopping,
            ThemeAppearance::Light,
        ));
        let shop_tree = rt_shop.widget_tree().expect("shopping tree");
        assert!(has_text(shop_tree, "导出提醒事项"));

        let mut rt_inbox = Runtime::new();
        rt_inbox.mount(MiseApp::with_demo_viewport(
            width,
            MiseScreen::InboxSync,
            ThemeAppearance::WarmCharcoalDark,
        ));
        let inbox_tree = rt_inbox.widget_tree().expect("inbox tree");
        assert!(has_text(inbox_tree, "极速菜谱收件箱"));
        assert!(has_text(inbox_tree, "跨设备扫码同步"));

        // CookSession must NEVER render ads or onboarding card.
        let mut rt_cook = Runtime::new();
        rt_cook.mount(MiseApp::with_demo_viewport(
            width,
            MiseScreen::Cooking,
            ThemeAppearance::Light,
        ));
        let cook_tree = rt_cook.widget_tree().expect("cook tree");
        assert!(!has_text(cook_tree, "推广"));
        assert!(!has_text(cook_tree, "先告诉 Mise 你家的做饭习惯"));
    }
}
