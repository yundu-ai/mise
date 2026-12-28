//! macOS desktop `PlatformCapabilities` slice (ready to bind into `MiseAppleKit` `.app` bundles).

use mise_core::{
    CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement,
    PlatformCapabilities, ScheduledNotification,
};

#[derive(Debug, Default)]
pub struct MacOsPlatformCapabilities {
    keep_awake: bool,
    entitlement: EntitlementTier,
}

impl PlatformCapabilities for MacOsPlatformCapabilities {
    fn set_screen_keep_awake(&mut self, enabled: bool) {
        self.keep_awake = enabled;
    }

    fn schedule_timer_notification(
        &mut self,
        _notification: ScheduledNotification,
    ) -> Result<(), MiseError> {
        Ok(())
    }

    fn cancel_timer_notification(&mut self, _timer_id: CookingTimerId) {}

    fn entitlement_tier(&self) -> EntitlementTier {
        self.entitlement
    }

    fn set_entitlement_tier(&mut self, tier: EntitlementTier) {
        self.entitlement = tier;
    }

    fn fetch_native_ad(&self, placement: NativeAdPlacement) -> Option<NativeAdCard> {
        (!self.entitlement.is_pro()).then(|| NativeAdCard::sponsored_sample(placement))
    }

    fn preferred_locales(&self) -> Vec<String> {
        sys_locale::get_locales().collect()
    }
}
