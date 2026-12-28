use crate::{AdScreenContext, EntitlementTier, NativeAdCard, NativeAdPlacement, NativeAdPolicy};

#[test]
fn cook_session_splash_and_pro_tier_are_strictly_ad_free() {
    let all_placements = [
        NativeAdPlacement::RecipeFeed,
        NativeAdPlacement::CookLogTimeline,
        NativeAdPlacement::ShoppingListFooter,
        NativeAdPlacement::AiQuotaExhausted,
    ];

    for placement in all_placements {
        assert!(!NativeAdPolicy::should_render_ad(
            EntitlementTier::Free,
            AdScreenContext::CookSession,
            placement
        ));
        assert!(!NativeAdPolicy::should_render_ad(
            EntitlementTier::Free,
            AdScreenContext::LaunchSplash,
            placement
        ));
        assert!(!NativeAdPolicy::should_render_ad(
            EntitlementTier::Pro {
                family_shared: true
            },
            AdScreenContext::Library,
            placement
        ));
        assert!(!NativeAdPolicy::should_render_ad(
            EntitlementTier::Pro {
                family_shared: false
            },
            AdScreenContext::RecipeDetail,
            placement
        ));
    }

    assert!(NativeAdPolicy::should_render_ad(
        EntitlementTier::Free,
        AdScreenContext::Library,
        NativeAdPlacement::RecipeFeed
    ));
    assert!(NativeAdPolicy::should_render_ad(
        EntitlementTier::Free,
        AdScreenContext::RecipeDetail,
        NativeAdPlacement::CookLogTimeline
    ));

    let card = NativeAdCard::sponsored_sample(NativeAdPlacement::RecipeFeed);
    assert_eq!(card.badge_label, "Sponsored");
    assert_eq!(
        NativeAdPolicy::in_feed_insertion_indices(14, 6),
        vec![6, 12]
    );
}
