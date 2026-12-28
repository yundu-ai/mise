//! Platform capability bridge for keep-awake, local timer notifications, and photo picking.

use mise_core::{CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledNotification {
    pub timer_id: CookingTimerId,
    pub title: String,
    pub fire_after_secs: u64,
}

/// Abstract OS capabilities wired to Ironside platform hosts (iOS/macOS) or test doubles.
pub trait PlatformCapabilities {
    fn set_screen_keep_awake(&mut self, enabled: bool);
    fn schedule_timer_notification(
        &mut self,
        notification: ScheduledNotification,
    ) -> Result<(), MiseError>;
    fn cancel_timer_notification(&mut self, timer_id: CookingTimerId);
    /// Exports shopping items to OS reminders (e.g. Apple Reminders via EventKit).
    fn export_to_reminders(
        &mut self,
        _list_title: &str,
        _items: &[String],
    ) -> Result<(), MiseError> {
        Ok(())
    }
    /// Queries current StoreKit 2 entitlement tier (Free vs Mise Pro).
    fn entitlement_tier(&self) -> EntitlementTier {
        EntitlementTier::Free
    }
    /// Fetches a pure-native sponsored card for an allowed Free-tier placement.
    fn fetch_native_ad(&self, _placement: NativeAdPlacement) -> Option<NativeAdCard> {
        None
    }
}

/// Recording test double for headless verification of keep-awake and background notifications.
#[derive(Debug, Default)]
pub struct NoopPlatformBridge {
    pub keep_awake_enabled: bool,
    pub scheduled: Vec<ScheduledNotification>,
    pub cancelled: Vec<CookingTimerId>,
    pub exported_reminders: Vec<(String, Vec<String>)>,
    pub entitlement: EntitlementTier,
    pub enable_sample_ads: bool,
}

impl PlatformCapabilities for NoopPlatformBridge {
    fn set_screen_keep_awake(&mut self, enabled: bool) {
        self.keep_awake_enabled = enabled;
    }

    fn schedule_timer_notification(
        &mut self,
        notification: ScheduledNotification,
    ) -> Result<(), MiseError> {
        self.scheduled.push(notification);
        Ok(())
    }

    fn cancel_timer_notification(&mut self, timer_id: CookingTimerId) {
        self.cancelled.push(timer_id);
    }

    fn export_to_reminders(&mut self, list_title: &str, items: &[String]) -> Result<(), MiseError> {
        self.exported_reminders
            .push((list_title.to_string(), items.to_vec()));
        Ok(())
    }

    fn entitlement_tier(&self) -> EntitlementTier {
        self.entitlement
    }

    fn fetch_native_ad(&self, placement: NativeAdPlacement) -> Option<NativeAdCard> {
        if self.enable_sample_ads && !self.entitlement.is_pro() {
            Some(NativeAdCard::sponsored_sample(placement))
        } else {
            None
        }
    }
}
