use mise_core::{EntitlementTier, NativeAdPlacement};

use super::create_platform_capabilities;

#[test]
fn desktop_capabilities_gate_ads_by_entitlement_and_query_locales() {
    let mut caps = create_platform_capabilities();
    assert_eq!(caps.entitlement_tier(), EntitlementTier::Free);
    assert!(
        caps.fetch_native_ad(NativeAdPlacement::RecipeFeed)
            .is_some()
    );

    caps.set_entitlement_tier(EntitlementTier::Pro {
        family_shared: false,
    });
    assert!(caps.entitlement_tier().is_pro());
    assert!(
        caps.fetch_native_ad(NativeAdPlacement::RecipeFeed)
            .is_none()
    );

    let _locales = caps.preferred_locales();
}

#[cfg(target_os = "windows")]
mod windows_tests {
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use mise_core::{
        CookingTimerId, EntitlementTier, NativeAdPlacement, PlatformCapabilities,
        ScheduledNotification,
    };

    use crate::platform::windows::{
        KEEP_AWAKE_FLAGS, RESTORE_AWAKE_FLAGS, WindowsOsBackend, WindowsPlatformCapabilities,
    };

    #[derive(Default)]
    struct RecordingWindowsBackend {
        state_calls: Mutex<Vec<u32>>,
        alerts: Mutex<Vec<String>>,
        alert_signal: Condvar,
    }

    impl RecordingWindowsBackend {
        fn state_calls(&self) -> Vec<u32> {
            self.state_calls.lock().unwrap().clone()
        }

        fn alerts(&self) -> Vec<String> {
            self.alerts.lock().unwrap().clone()
        }

        fn wait_for_alerts(&self, expected: usize, timeout: Duration) -> Vec<String> {
            let deadline = Instant::now() + timeout;
            let mut guard = self.alerts.lock().unwrap();
            while guard.len() < expected {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    break;
                }
                let (next, _) = self.alert_signal.wait_timeout(guard, remaining).unwrap();
                guard = next;
            }
            guard.clone()
        }
    }

    impl WindowsOsBackend for RecordingWindowsBackend {
        fn set_execution_state(&self, flags: u32) -> u32 {
            self.state_calls.lock().unwrap().push(flags);
            flags
        }

        fn emit_timer_alert(&self, title: &str) {
            self.alerts.lock().unwrap().push(title.to_string());
            self.alert_signal.notify_all();
        }
    }

    #[test]
    fn windows_keep_awake_applies_win32_flags_and_resets_on_drop() {
        let backend = Arc::new(RecordingWindowsBackend::default());
        {
            let mut caps = WindowsPlatformCapabilities::with_backend(Arc::clone(&backend));
            assert!(!caps.is_keep_awake());

            // Redundant false does not emit an unnecessary Win32 call.
            caps.set_screen_keep_awake(false);
            assert!(backend.state_calls().is_empty());

            caps.set_screen_keep_awake(true);
            caps.set_screen_keep_awake(true);
            assert!(caps.is_keep_awake());
            assert_eq!(backend.state_calls(), vec![KEEP_AWAKE_FLAGS]);

            caps.set_screen_keep_awake(false);
            assert!(!caps.is_keep_awake());
            assert_eq!(
                backend.state_calls(),
                vec![KEEP_AWAKE_FLAGS, RESTORE_AWAKE_FLAGS]
            );

            // Re-enable before Drop to verify automatic cleanup.
            caps.set_screen_keep_awake(true);
            assert!(caps.is_keep_awake());
        }

        assert_eq!(
            backend.state_calls(),
            vec![
                KEEP_AWAKE_FLAGS,
                RESTORE_AWAKE_FLAGS,
                KEEP_AWAKE_FLAGS,
                RESTORE_AWAKE_FLAGS,
            ]
        );
    }

    #[test]
    fn windows_keep_awake_drop_is_noop_when_already_disabled() {
        let backend = Arc::new(RecordingWindowsBackend::default());
        {
            let mut caps = WindowsPlatformCapabilities::with_backend(Arc::clone(&backend));
            caps.set_screen_keep_awake(true);
            caps.set_screen_keep_awake(false);
        }
        assert_eq!(
            backend.state_calls(),
            vec![KEEP_AWAKE_FLAGS, RESTORE_AWAKE_FLAGS]
        );
    }

    #[test]
    fn windows_timer_notification_schedules_fires_and_respects_cancellation() {
        let backend = Arc::new(RecordingWindowsBackend::default());
        let mut caps = WindowsPlatformCapabilities::with_backend(Arc::clone(&backend));

        let fired_id = CookingTimerId::new();
        let cancelled_id = CookingTimerId::new();

        caps.schedule_timer_notification_after(
            ScheduledNotification {
                timer_id: cancelled_id,
                title: "Cancelled Soup Timer".into(),
                fire_after_secs: 60,
            },
            Duration::from_millis(80),
        )
        .expect("schedule cancelled timer");
        assert!(caps.has_pending_notification(cancelled_id));

        caps.cancel_timer_notification(cancelled_id);
        assert!(!caps.has_pending_notification(cancelled_id));

        // Re-scheduling the same timer_id replaces its pending entry cleanly.
        caps.schedule_timer_notification_after(
            ScheduledNotification {
                timer_id: fired_id,
                title: "Initial Label".into(),
                fire_after_secs: 60,
            },
            Duration::from_secs(30),
        )
        .expect("schedule initial");
        caps.schedule_timer_notification_after(
            ScheduledNotification {
                timer_id: fired_id,
                title: "Broth Ready".into(),
                fire_after_secs: 1,
            },
            Duration::from_millis(25),
        )
        .expect("reschedule faster");
        assert_eq!(caps.pending_notification_count(), 1);

        let alerts = backend.wait_for_alerts(1, Duration::from_secs(2));
        assert_eq!(alerts, vec!["Broth Ready".to_string()]);
        assert_eq!(caps.pending_notification_count(), 0);

        // Give the cancelled timer window time to elapse and confirm it never fires.
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(backend.alerts(), vec!["Broth Ready".to_string()]);
    }

    #[test]
    fn windows_entitlement_and_native_ad_policy() {
        let backend = Arc::new(RecordingWindowsBackend::default());
        let mut caps = WindowsPlatformCapabilities::with_backend(backend);

        assert_eq!(caps.entitlement_tier(), EntitlementTier::Free);
        assert!(
            caps.fetch_native_ad(NativeAdPlacement::CookLogFeed)
                .is_some()
        );

        caps.set_entitlement_tier(EntitlementTier::Pro {
            family_shared: true,
        });
        assert!(caps.entitlement_tier().is_pro());
        assert!(
            caps.fetch_native_ad(NativeAdPlacement::CookLogFeed)
                .is_none()
        );
    }
}
