//! Headless UI state tests verifying Mise 1.0 onboarding, progressive disclosure,
//! and strict native ad-free guardrails (`CookSession` & `Pro` tier).

use mise_core::{EntitlementTier, NativeAdPlacement, NoopPlatformBridge};

use crate::{MiseScreen, MiseUiState};

#[test]
fn free_tier_shows_native_in_feed_ad_only_on_allowed_screens_and_never_in_cook_session() {
    let mut bridge = NoopPlatformBridge {
        entitlement: EntitlementTier::Free,
        enable_sample_ads: true,
        ..Default::default()
    };
    let mut state = MiseUiState {
        entitlement: EntitlementTier::Free,
        ..MiseUiState::default()
    };

    state.navigate(MiseScreen::Library, &mut bridge);
    let feed_ad = state
        .visible_native_ad(NativeAdPlacement::RecipeFeed, &bridge)
        .expect("free library feed ad");
    assert_eq!(feed_ad.badge_label, "推广");

    state.set_locale_preference(mise_i18n::LocalePreference::Explicit(
        mise_i18n::AppLocale::EnUs,
    ));
    let en_ad = state
        .visible_native_ad(NativeAdPlacement::RecipeFeed, &bridge)
        .expect("free library feed ad in en-US");
    assert_eq!(en_ad.badge_label, "Sponsored");

    state.navigate(MiseScreen::RecipeDetail, &mut bridge);
    assert!(
        state
            .visible_native_ad(NativeAdPlacement::CookLogTimeline, &bridge)
            .is_some()
    );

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
fn library_search_filters_by_title_and_ingredient() {
    let mut state = crate::demo::build_demo_state();
    let total = state.library_recipes().len();
    assert!(total >= 2);

    state.set_search_query("三文鱼");
    let matched = state.library_recipes();
    assert!(!matched.is_empty());
    assert!(matched.len() < total);

    state.set_search_query("nonexistent_dish_xyz");
    assert!(state.library_recipes().is_empty());

    state.set_search_query("");
    assert_eq!(state.library_recipes().len(), total);
}

#[test]
fn inbox_capture_validates_empty_and_submits_draft() {
    let mut state = crate::demo::build_demo_state();
    state.screen = MiseScreen::InboxSync;

    state.submit_inbox_capture("   ");
    assert_eq!(state.screen, MiseScreen::InboxSync);
    assert!(state.status_banner.is_some());

    state.submit_inbox_capture("https://example.com/recipes/tomato-egg");
    assert_eq!(state.screen, MiseScreen::DraftReview);
    assert!(state.inbox_draft_input.is_empty());
}
