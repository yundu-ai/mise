//! Platform-agnostic OS capability port (`PlatformCapabilities`) and recording test double.
//!
//! Sits alongside [`crate::SyncTransport`] and [`crate::AiProvider`] as a core hexagonal port
//! implemented by native platform hosts (Apple `MiseAppleKit`, Desktop OS slices, Android/HarmonyOS).

use crate::{CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledNotification {
    pub timer_id: CookingTimerId,
    pub title: String,
    pub fire_after_secs: u64,
}

/// Abstract OS capabilities injected by platform hosts (macOS, iOS, future targets) or test doubles.
pub trait PlatformCapabilities: Send {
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
        Err(MiseError::PermissionDenied("Reminders unavailable".into()))
    }

    /// Host file export. The mise archive is base64, md and jsonld are UTF-8 text.
    fn export_recipe(&mut self, _format: &str, _data: &str) -> bool {
        false
    }

    /// Forward a background preparation failure to the platform event loop.
    fn recipe_export_failed(&mut self) {}

    fn share_text(&mut self, _text: &str) -> Result<(), MiseError> {
        Err(MiseError::PermissionDenied("Sharing unavailable".into()))
    }

    /// Queries current StoreKit 2 / platform entitlement tier (Free vs Mise Pro).
    fn entitlement_tier(&self) -> EntitlementTier {
        EntitlementTier::Free
    }

    /// Updates the cached entitlement tier when pushed from a native StoreKit 2 / billing bridge.
    fn set_entitlement_tier(&mut self, _tier: EntitlementTier) {}

    /// Fetches a pure-native sponsored card for an allowed Free-tier placement.
    fn fetch_native_ad(&self, _placement: NativeAdPlacement) -> Option<NativeAdCard> {
        None
    }

    /// Returns ordered OS preferred BCP-47 locale tags (e.g. `["zh-Hans-CN", "en-US"]`).
    ///
    /// Device-local and never synced through `KitchenProfile`.
    fn preferred_locales(&self) -> Vec<String> {
        Vec::new()
    }

    /// Triggers subtle OS tactile feedback (`"light"`, `"selection"`, `"success"`, `"warning"`).
    fn trigger_haptic(&mut self, _style: &str) {}

    /// Requests the native billing host (e.g. StoreKit 2) to start purchasing a Pro product ID.
    fn request_pro_purchase(&mut self, _product_id: &str) {}

    /// Requests the native billing host (e.g. StoreKit 2 `AppStore.sync()`) to restore purchases.
    fn request_restore_purchases(&mut self) {}

    /// Requests the native host to present a photo/camera picker (`"images"` / `"camera_or_photos"`).
    fn request_pairing(&mut self) -> bool {
        false
    }

    /// Offers a serialized field batch to the same-account private database.
    fn request_cloud_sync(&mut self, _batch: &str) -> bool {
        false
    }

    fn request_media_picker(&mut self, _accept: &str) {}
}

/// Recording test double for headless verification of keep-awake, notifications, and monetization.
#[derive(Debug, Default)]
pub struct NoopPlatformBridge {
    pub keep_awake_enabled: bool,
    pub scheduled: Vec<ScheduledNotification>,
    pub cancelled: Vec<CookingTimerId>,
    pub exported_reminders: Vec<(String, Vec<String>)>,
    pub entitlement: EntitlementTier,
    pub enable_sample_ads: bool,
    pub preferred_locales: Vec<String>,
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

    fn set_entitlement_tier(&mut self, tier: EntitlementTier) {
        self.entitlement = tier;
    }

    fn fetch_native_ad(&self, placement: NativeAdPlacement) -> Option<NativeAdCard> {
        if self.enable_sample_ads && !self.entitlement.is_pro() {
            Some(NativeAdCard::sponsored_sample(placement))
        } else {
            None
        }
    }

    fn preferred_locales(&self) -> Vec<String> {
        self.preferred_locales.clone()
    }
}
