//! Windows desktop `PlatformCapabilities` slice.
//!
//! Uses Win32 `SetThreadExecutionState` for keep-awake management (automatically reset on `Drop`)
//! and a lightweight non-blocking background scheduler that delivers timer completion alerts via
//! Win32 `MessageBeep` without spawning external shell processes.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use mise_core::{
    CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement,
    PlatformCapabilities, ScheduledNotification,
};

// Win32 `SetThreadExecutionState` bitflags (winbase.h).
const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
const ES_CONTINUOUS: u32 = 0x8000_0000;

// Win32 `MessageBeep` sound constant (`MB_ICONASTERISK`, winuser.h).
const MB_ICONASTERISK: u32 = 0x0000_0040;

#[allow(unsafe_code)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

#[allow(unsafe_code)]
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBeep(u_type: u32) -> i32;
}

/// Execution state flags used to prevent display and system idle sleep during active cooking.
pub(super) const KEEP_AWAKE_FLAGS: u32 = ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED;

/// Execution state flag used to restore normal system sleep behavior.
pub(super) const RESTORE_AWAKE_FLAGS: u32 = ES_CONTINUOUS;

/// Seam isolating Win32 FFI calls for deterministic headless unit testing.
pub(super) trait WindowsOsBackend: Send + Sync + 'static {
    fn set_execution_state(&self, flags: u32) -> u32;
    fn emit_timer_alert(&self, title: &str);
}

struct Win32OsBackend;

impl WindowsOsBackend for Win32OsBackend {
    #[allow(unsafe_code)]
    fn set_execution_state(&self, flags: u32) -> u32 {
        // SAFETY: `SetThreadExecutionState` is a thread-safe Win32 kernel32 call taking a plain
        // `EXECUTION_STATE` (`u32`) bitmask with no pointer arguments or memory preconditions.
        unsafe { SetThreadExecutionState(flags) }
    }

    #[allow(unsafe_code)]
    fn emit_timer_alert(&self, _title: &str) {
        // SAFETY: `MessageBeep` is an asynchronous, non-blocking Win32 user32 call taking a plain
        // `MESSAGEBOX_STYLE` (`u32`) constant with no pointer arguments.
        unsafe {
            let _ = MessageBeep(MB_ICONASTERISK);
        }
    }
}

#[derive(Debug, Clone)]
struct ScheduledTimerEntry {
    notification: ScheduledNotification,
    fire_at: Instant,
}

#[derive(Default)]
struct SchedulerState {
    pending: HashMap<CookingTimerId, ScheduledTimerEntry>,
    shutdown: bool,
}

pub struct WindowsPlatformCapabilities {
    keep_awake: bool,
    entitlement: EntitlementTier,
    backend: Arc<dyn WindowsOsBackend>,
    scheduler: Arc<(Mutex<SchedulerState>, Condvar)>,
    worker: Option<JoinHandle<()>>,
}

impl fmt::Debug for WindowsPlatformCapabilities {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WindowsPlatformCapabilities")
            .field("keep_awake", &self.keep_awake)
            .field("entitlement", &self.entitlement)
            .field("worker_active", &self.worker.is_some())
            .finish()
    }
}

impl Default for WindowsPlatformCapabilities {
    fn default() -> Self {
        Self::new_with_backend(Arc::new(Win32OsBackend))
    }
}

impl WindowsPlatformCapabilities {
    fn new_with_backend(backend: Arc<dyn WindowsOsBackend>) -> Self {
        Self {
            keep_awake: false,
            entitlement: EntitlementTier::Free,
            backend,
            scheduler: Arc::new((Mutex::new(SchedulerState::default()), Condvar::new())),
            worker: None,
        }
    }

    #[cfg(test)]
    pub(super) fn with_backend<B: WindowsOsBackend>(backend: Arc<B>) -> Self {
        Self::new_with_backend(backend)
    }

    fn ensure_worker_started(&mut self) -> Result<(), MiseError> {
        if self.worker.is_some() {
            return Ok(());
        }
        let state = Arc::clone(&self.scheduler);
        let backend = Arc::clone(&self.backend);
        let handle = thread::Builder::new()
            .name("mise-win-timer-notify".into())
            .spawn(move || run_notification_worker(state, backend))
            .map_err(|err| {
                MiseError::Storage(format!(
                    "failed to spawn Windows timer notification worker: {err}"
                ))
            })?;
        self.worker = Some(handle);
        Ok(())
    }

    pub(super) fn schedule_timer_notification_after(
        &mut self,
        notification: ScheduledNotification,
        delay: Duration,
    ) -> Result<(), MiseError> {
        self.ensure_worker_started()?;
        let fire_at = Instant::now() + delay;
        let (lock, cvar) = &*self.scheduler;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.pending.insert(
            notification.timer_id,
            ScheduledTimerEntry {
                notification,
                fire_at,
            },
        );
        cvar.notify_one();
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn is_keep_awake(&self) -> bool {
        self.keep_awake
    }

    #[cfg(test)]
    pub(super) fn pending_notification_count(&self) -> usize {
        let (lock, _) = &*self.scheduler;
        match lock.lock() {
            Ok(g) => g.pending.len(),
            Err(poisoned) => poisoned.into_inner().pending.len(),
        }
    }

    #[cfg(test)]
    pub(super) fn has_pending_notification(&self, timer_id: CookingTimerId) -> bool {
        let (lock, _) = &*self.scheduler;
        match lock.lock() {
            Ok(g) => g.pending.contains_key(&timer_id),
            Err(poisoned) => poisoned.into_inner().pending.contains_key(&timer_id),
        }
    }
}

impl Drop for WindowsPlatformCapabilities {
    fn drop(&mut self) {
        if self.keep_awake {
            let _ = self.backend.set_execution_state(RESTORE_AWAKE_FLAGS);
            self.keep_awake = false;
        }
        let (lock, cvar) = &*self.scheduler;
        {
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.shutdown = true;
            guard.pending.clear();
            cvar.notify_all();
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl PlatformCapabilities for WindowsPlatformCapabilities {
    fn set_screen_keep_awake(&mut self, enabled: bool) {
        if self.keep_awake == enabled {
            return;
        }
        let flags = if enabled {
            KEEP_AWAKE_FLAGS
        } else {
            RESTORE_AWAKE_FLAGS
        };
        let _ = self.backend.set_execution_state(flags);
        self.keep_awake = enabled;
    }

    fn schedule_timer_notification(
        &mut self,
        notification: ScheduledNotification,
    ) -> Result<(), MiseError> {
        let delay = Duration::from_secs(notification.fire_after_secs);
        self.schedule_timer_notification_after(notification, delay)
    }

    fn cancel_timer_notification(&mut self, timer_id: CookingTimerId) {
        let (lock, cvar) = &*self.scheduler;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        if guard.pending.remove(&timer_id).is_some() {
            cvar.notify_one();
        }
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
        sys_locale::get_locales().collect()
    }
}

fn run_notification_worker(
    state: Arc<(Mutex<SchedulerState>, Condvar)>,
    backend: Arc<dyn WindowsOsBackend>,
) {
    let (lock, cvar) = &*state;
    loop {
        let due: Vec<ScheduledNotification> = {
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            loop {
                if guard.shutdown {
                    return;
                }
                let now = Instant::now();
                let mut ready_ids = Vec::new();
                let mut next_deadline: Option<Instant> = None;
                for (&id, entry) in &guard.pending {
                    if entry.fire_at <= now {
                        ready_ids.push(id);
                    } else {
                        next_deadline = Some(match next_deadline {
                            Some(cur) => cur.min(entry.fire_at),
                            None => entry.fire_at,
                        });
                    }
                }
                if !ready_ids.is_empty() {
                    break ready_ids
                        .into_iter()
                        .filter_map(|id| guard.pending.remove(&id).map(|entry| entry.notification))
                        .collect();
                }
                guard = match next_deadline {
                    Some(deadline) => {
                        let wait = deadline.saturating_duration_since(now);
                        let (g, _) = match cvar.wait_timeout(guard, wait) {
                            Ok(res) => res,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        g
                    }
                    None => match cvar.wait(guard) {
                        Ok(g) => g,
                        Err(poisoned) => poisoned.into_inner(),
                    },
                };
            }
        };

        for notification in due {
            backend.emit_timer_alert(&notification.title);
        }
    }
}
