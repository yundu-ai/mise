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
