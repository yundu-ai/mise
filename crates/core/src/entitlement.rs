//! Monetization entitlements (`Free` vs `Mise Pro`) and type-safe native in-feed ad guardrails
//! (ADR-0008). By construction, `CookSession` and cold launch splash have no ad placement variants.

use serde::{Deserialize, Serialize};

/// Commercial entitlement tier synced from StoreKit 2 (supports Apple Family Sharing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "tier", rename_all = "snake_case")]
pub enum EntitlementTier {
    #[default]
    Free,
    Pro {
        #[serde(default)]
        family_shared: bool,
    },
}

impl EntitlementTier {
    pub fn is_pro(self) -> bool {
        matches!(self, Self::Pro { .. })
    }
}

/// Exhaustive set of allowed native in-feed ad placements for Free tier.
/// `CookSession` and `LaunchSplash` are intentionally unrepresentable here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NativeAdPlacement {
    /// Sparse X/Twitter-style native card interleaved inside the Recipe library feed.
    RecipeFeed,
    /// Sparse lightweight native entry interleaved inside the CookLog timeline.
    CookLogTimeline,
    /// Subtle footer card below the ShoppingList.
    ShoppingListFooter,
    /// Inline card shown when Free AI micro-tool quota is exhausted.
    AiQuotaExhausted,
}

/// Pure-native sponsored card rendered with Mise's editorial design tokens (zero WebView).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeAdCard {
    pub id: String,
    pub placement: NativeAdPlacement,
    /// Mandatory clear disclosure label (e.g. `"推广"` / `"Sponsored"`).
    pub badge_label: String,
    pub headline: String,
    pub subtitle: String,
    pub cta_label: String,
    pub upgrade_cta_label: String,
}

impl NativeAdCard {
    /// Constructs a calm editorial native sponsored card with canonical English disclosure copy.
    ///
    /// User-facing UI layers localize every field via `mise_runtime::localize_native_ad_card`.
    pub fn sponsored_sample(placement: NativeAdPlacement) -> Self {
        Self {
            id: format!("native-ad-{placement:?}"),
            placement,
            badge_label: "Sponsored".into(),
            headline: "Seasonal Produce Box · Next-Day Delivery".into(),
            subtitle: "Pairs with your weekly Mise meal plan with zero grocery lines.".into(),
            cta_label: "Learn more".into(),
            upgrade_cta_label: "Upgrade to Mise Pro to remove ads".into(),
        }
    }
}

/// High-level UI screen context evaluated by `NativeAdPolicy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdScreenContext {
    LaunchSplash,
    Onboarding,
    Library,
    RecipeDetail,
    MealPlan,
    ShoppingList,
    CookSession,
}

/// Enforces the three non-negotiable Mise ad rules (ADR-0008):
/// 1. `CookSession` and `LaunchSplash` are ALWAYS 100% ad-free.
/// 2. Zero modal/interstitial popups — only sparse native in-feed cards.
/// 3. `EntitlementTier::Pro` removes all ads globally.
pub struct NativeAdPolicy;

impl NativeAdPolicy {
    pub const DEFAULT_FEED_STRIDE: usize = 6;

    pub fn should_render_ad(
        tier: EntitlementTier,
        screen: AdScreenContext,
        placement: NativeAdPlacement,
    ) -> bool {
        if tier.is_pro() {
            return false;
        }
        match (screen, placement) {
            (AdScreenContext::CookSession, _)
            | (AdScreenContext::LaunchSplash, _)
            | (AdScreenContext::Onboarding, _) => false,
            (AdScreenContext::Library, NativeAdPlacement::RecipeFeed)
            | (AdScreenContext::RecipeDetail, NativeAdPlacement::CookLogTimeline)
            | (AdScreenContext::ShoppingList, NativeAdPlacement::ShoppingListFooter)
            | (
                AdScreenContext::Library
                | AdScreenContext::RecipeDetail
                | AdScreenContext::MealPlan,
                NativeAdPlacement::AiQuotaExhausted,
            ) => true,
            _ => false,
        }
    }

    /// Computes sparse X/Twitter-style insertion indices inside a feed of `item_count` items.
    pub fn in_feed_insertion_indices(item_count: usize, stride: usize) -> Vec<usize> {
        let step = stride.max(4);
        if item_count < step {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut idx = step;
        while idx <= item_count {
            out.push(idx);
            idx += step;
        }
        out
    }
}
