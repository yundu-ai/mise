use crate::{current_os_preferred_locales, host_actions};
use mise_core::{
    CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement,
    PlatformCapabilities, ScheduledNotification,
};

#[derive(Debug, Default)]
pub(crate) struct MobilePlatformCapabilities {
    entitlement: EntitlementTier,
}

impl PlatformCapabilities for MobilePlatformCapabilities {
    fn set_screen_keep_awake(&mut self, enabled: bool) {
        host_actions::enqueue_keep_awake(enabled);
    }

    fn schedule_timer_notification(
        &mut self,
        notification: ScheduledNotification,
    ) -> Result<(), MiseError> {
        host_actions::enqueue_timer_schedule(
            &notification.timer_id.0.to_string(),
            &notification.title,
            notification.fire_after_secs,
        );
        Ok(())
    }

    fn cancel_timer_notification(&mut self, timer_id: CookingTimerId) {
        host_actions::enqueue_timer_cancel(&timer_id.0.to_string());
    }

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
        current_os_preferred_locales()
    }

    fn trigger_haptic(&mut self, style: &str) {
        host_actions::enqueue_haptic(style);
    }

    fn export_to_reminders(&mut self, title: &str, items: &[String]) -> Result<(), MiseError> {
        host_actions::enqueue(
            serde_json::json!({"action":"reminders","title":title,"items":items}),
        );
        Ok(())
    }
    fn export_recipe(&mut self, format: &str, data: &str) -> bool {
        host_actions::enqueue(
            serde_json::json!({"action":"export_recipe","format":format,"data":data}),
        );
        true
    }
    fn recipe_export_failed(&mut self) {
        host_actions::enqueue(serde_json::json!({"action":"recipe_export_error"}));
    }
    fn share_text(&mut self, text: &str) -> Result<(), MiseError> {
        host_actions::enqueue(serde_json::json!({"action":"share","text":text}));
        Ok(())
    }
    fn request_cloud_sync(&mut self, batch: &str) -> bool {
        host_actions::enqueue(serde_json::json!({"action":"cloud_sync","batch":batch}));
        true
    }

    fn request_pairing(&mut self) -> bool {
        host_actions::enqueue(serde_json::json!({"action":"scan"}));
        true
    }
    fn request_pro_purchase(&mut self, product_id: &str) {
        host_actions::enqueue_pro_purchase(product_id);
    }

    fn request_restore_purchases(&mut self) {
        host_actions::enqueue_restore_purchases();
    }

    fn request_media_picker(&mut self, accept: &str) {
        host_actions::enqueue_media_picker(accept);
    }
}
