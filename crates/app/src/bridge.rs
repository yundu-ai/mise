//! Platform capability bridge for keep-awake, local timer notifications, and photo picking.

use mise_core::{CookingTimerId, MiseError};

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
}

/// Recording test double for headless verification of keep-awake and background notifications.
#[derive(Debug, Default)]
pub struct NoopPlatformBridge {
    pub keep_awake_enabled: bool,
    pub scheduled: Vec<ScheduledNotification>,
    pub cancelled: Vec<CookingTimerId>,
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
}
