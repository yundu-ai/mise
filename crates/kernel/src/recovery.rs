//! Device-local cooking recovery. No timer data enters the sync outbox.
use crate::MiseKernelApp;
use mise_core::{CookLog, CookSession, CookSessionId, CookingTimer, MiseError};
use serde::{Deserialize, Serialize};

const KEY: &str = "cooking.recovery.v1";

#[derive(Serialize, Deserialize)]
struct Recovery {
    saved_ms: i64,
    sessions: Vec<CookSession>,
    active: Option<CookSessionId>,
    timers: Vec<CookingTimer>,
}

impl MiseKernelApp {
    pub(crate) fn restore_cooking(&mut self, now_ms: i64) -> Result<(), MiseError> {
        let Some(raw) = self.store.get_app_meta(KEY)? else {
            return Ok(());
        };
        if self.cooking_checkpoint.as_ref() == Some(&raw) {
            return Ok(());
        }
        let state: Recovery =
            serde_json::from_str(&raw).map_err(|e| MiseError::Storage(e.to_string()))?;
        let elapsed = now_ms.saturating_sub(state.saved_ms).max(0);
        self.sessions = state.sessions.into_iter().map(|s| (s.id, s)).collect();
        self.active_session_id = state.active;
        self.timers = state
            .timers
            .into_iter()
            .map(|mut timer| {
                timer.advance_to(timer.last_tick_ms.saturating_add(elapsed));
                timer.last_tick_ms = self.clock_ms;
                (timer.id, timer)
            })
            .collect();
        self.cooking_checkpoint = Some(raw);
        Ok(())
    }

    pub(crate) fn save_cooking(&mut self, log: Option<&CookLog>) -> Result<(), MiseError> {
        let state = Recovery {
            saved_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64,
            sessions: self.sessions.values().cloned().collect(),
            active: self.active_session_id,
            timers: self
                .timers
                .values()
                .filter(|t| t.is_visible_in_tray())
                .cloned()
                .collect(),
        };
        let raw = serde_json::to_string(&state).map_err(|e| MiseError::Storage(e.to_string()))?;
        self.store.atomic(|| {
            // Another process (e.g. an App Intent) may have updated this device's timers.
            if self.store.get_app_meta(KEY)? != self.cooking_checkpoint {
                return Err(MiseError::Storage(
                    "Cooking state changed in another process".into(),
                ));
            }
            if let Some(log) = log {
                let now = log.cooked_at_ms;
                self.store
                    .ensure_synced_recipe(log.recipe_id, &mut self.hlc_clock, now)?;
                self.store
                    .record_cook_log_append(log, &mut self.hlc_clock, now)?;
            }
            self.store.set_app_meta(KEY, &raw)
        })?;
        self.cooking_checkpoint = Some(raw);
        Ok(())
    }
}
