// Thin native ad host adapter for Ironside's `NativeAdSlot::new(placement).native()` island.
// Enforces Mise's zero-WebView, Pro-zero-init, and deterministic House-Ad fallback invariants.

import Foundation

/// Placement identifiers matching Rust `NativeAdSlot::new(placement_id)`.
public enum MiseNativeAdPlacement: String, Sendable {
    case recipeFeed = "recipe_feed"
    case shoppingListFooter = "shopping_list_footer"
    case cookLogTimeline = "cook_log_timeline"
    case aiQuotaExhausted = "ai_quota_exhausted"
}

/// Renderable native ad payload returned by an external ad SDK (e.g. AdMob Native Advanced)
/// when filled; `nil` signals the Rust `NativeAdSlot` to keep displaying its editorial House-Ad fallback.
public struct MiseFilledNativeAd: Sendable {
    public let placement: MiseNativeAdPlacement
    public let headline: String
    public let body: String
    public let callToAction: String
    public let advertiser: String?

    public init(
        placement: MiseNativeAdPlacement,
        headline: String,
        body: String,
        callToAction: String,
        advertiser: String? = nil
    ) {
        self.placement = placement
        self.headline = headline
        self.body = body
        self.callToAction = callToAction
        self.advertiser = advertiser
    }
}

/// Pluggable ad network adapter implemented by the thin app shell (keeps SDK binaries out of MiseAppleKit).
public protocol MiseNativeAdProvider: Sendable {
    func loadNativeAd(for placement: MiseNativeAdPlacement) async -> MiseFilledNativeAd?
}

/// Coordinates ATT privacy posture, Pro entitlement kill-switch, and House-Ad fallback.
public final class MiseNativeAdHost: @unchecked Sendable {
    private var provider: MiseNativeAdProvider?
    private var isPro: Bool = false

    public init(provider: MiseNativeAdProvider? = nil) {
        self.provider = provider
    }

    /// Updates Pro entitlement. When `true`, ad requests are short-circuited and no SDK calls fire.
    public func setProEntitlement(_ isPro: Bool) {
        self.isPro = isPro
    }

    /// Requests a filled native ad for `placement`, returning `nil` to fall back to Rust House-Ad UI.
    public func requestAd(for placement: MiseNativeAdPlacement) async -> MiseFilledNativeAd? {
        guard !isPro, let provider else {
            return nil
        }
        return await provider.loadNativeAd(for: placement)
    }
}
