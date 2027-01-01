use super::{CommandReceipt, MiseRuntime};
use crate::format_timer_notification_title;
use ironside_core::agent::DispatchOutcome;
use mise_core::{
    CookSessionId, CookStepId, CookingTimer, CookingTimerId, RecipeId, ScheduledNotification,
};
use serde_json::json;

impl MiseRuntime {
    pub fn start_cook_session(
        &self,
        recipe_id: RecipeId,
        target_servings: f64,
        keep_awake: bool,
    ) -> CommandReceipt {
        let receipt = self.dispatch_silent(
            "mise.start_cook_session",
            json!({
                "recipe_id": recipe_id.to_string(),
                "target_servings": target_servings.max(0.5),
            }),
            "Start cooking",
        );
        if receipt.applied {
            self.set_screen_keep_awake(keep_awake);
        }
        receipt
    }

    pub fn finish_cooking(&self, id: CookSessionId) -> CommandReceipt {
        self.close_cooking(id, false)
    }

    pub fn close_cooking(&self, id: CookSessionId, abandon: bool) -> CommandReceipt {
        let receipt = self.dispatch_silent(
            "mise.finish_cook_session",
            json!({"session_id":id, "abandon": abandon}),
            "Finish cooking",
        );
        if receipt.applied {
            self.set_screen_keep_awake(false);
            if let Some(ids) = receipt
                .output
                .as_ref()
                .and_then(|o| o["cancelled_timer_ids"].as_array())
                && let Ok(mut cap) = self.capabilities.lock()
            {
                for id in ids {
                    if let Ok(id) = serde_json::from_value(id.clone()) {
                        cap.cancel_timer_notification(id);
                    }
                }
            }
        }
        receipt
    }
    pub fn switch_cooking(&self, id: CookSessionId) -> CommandReceipt {
        self.dispatch_silent(
            "mise.switch_cook_session",
            json!({"session_id":id}),
            "Switch cooking",
        )
    }

    pub fn visible_timers(&self) -> Vec<CookingTimer> {
        self.kernel
            .lock()
            .map(|k| {
                k.app()
                    .timers()
                    .values()
                    .filter(|t| t.is_visible_in_tray())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn start_timer(
        &self,
        label: &str,
        duration_secs: u32,
        session_id: Option<CookSessionId>,
        step_id: Option<CookStepId>,
    ) -> CommandReceipt {
        let params = json!({
            "label": label,
            "duration_secs": duration_secs.max(1),
            "session_id": session_id.map(|id| id.to_string()),
            "step_id": step_id.map(|id| id.to_string()),
        });
        let receipt = self.dispatch_silent("mise.start_timer", params, "Timer start");
        self.sync_timer_notification(&receipt);
        receipt
    }

    fn sync_timer_notification(&self, receipt: &CommandReceipt) {
        if !receipt.applied {
            return;
        }
        let Some(timer) = receipt
            .output
            .as_ref()
            .and_then(|o| o.get("timer"))
            .and_then(|v| serde_json::from_value::<CookingTimer>(v.clone()).ok())
        else {
            return;
        };
        if timer.status != mise_core::TimerStatus::Running {
            if let Ok(mut cap) = self.capabilities.lock() {
                cap.cancel_timer_notification(timer.id);
            }
            return;
        }
        let title = format_timer_notification_title(&timer.label, &self.i18n_context());
        if let Ok(mut cap) = self.capabilities.lock() {
            let _ = cap.schedule_timer_notification(ScheduledNotification {
                timer_id: timer.id,
                title,
                fire_after_secs: timer.remaining_ms.div_ceil(1_000),
            });
        }
    }

    pub fn control_timer(
        &self,
        timer_id: CookingTimerId,
        command: &str,
        delta_secs: Option<i64>,
    ) -> CommandReceipt {
        let mut params = json!({ "timer_id": timer_id.to_string(), "command": command });
        if let Some(delta) = delta_secs {
            params["delta_secs"] = json!(delta);
        }
        let receipt = self.dispatch_silent("mise.control_timer", params, "Timer control");
        self.sync_timer_notification(&receipt);
        receipt
    }

    /// The first host interval may have begun before a timer started or resumed.
    pub fn tick_host_timers(&self, elapsed_ms: u64) -> bool {
        self.tick_host_at(elapsed_ms, std::time::SystemTime::now())
    }

    pub(super) fn tick_host_at(&self, elapsed_ms: u64, now: std::time::SystemTime) -> bool {
        let Ok(mut kernel) = self.kernel.lock() else {
            return false;
        };
        if elapsed_ms == 0 || !kernel.app().timers().values().any(CookingTimer::is_running) {
            return false;
        }
        let Ok(mut starts) = self.timer_starts.lock() else {
            return false;
        };
        let mut params = json!({"elapsed_ms": elapsed_ms});
        for (id, start) in starts.iter() {
            let age = now.duration_since(*start).unwrap_or_default().as_millis();
            if age < u128::from(elapsed_ms) {
                params["elapsed_by_timer_ms"][id.to_string()] = json!(age as u64);
            }
        }
        let result = kernel.dispatch(ironside_core::agent::ActionRequest::new(
            ironside_core::agent::Actor::human(super::HUMAN_ACTOR_ID),
            "mise.tick_timers",
            params,
        ));
        if matches!(result, Ok(DispatchOutcome::Applied(_))) {
            starts.clear();
            return true;
        }
        false
    }

    /// Advances active kernel timers by `elapsed_ms`. Returns `true` when any visible timer changed.
    pub fn tick_timers(&self, elapsed_ms: u64) -> bool {
        if elapsed_ms == 0 {
            return false;
        }
        let has_running = self.kernel.lock().ok().is_some_and(|k| {
            k.app()
                .timers()
                .values()
                .any(mise_core::CookingTimer::is_running)
        });
        if !has_running {
            return false;
        }
        matches!(
            self.dispatch_human("mise.tick_timers", json!({ "elapsed_ms": elapsed_ms })),
            Ok(DispatchOutcome::Applied(_))
        )
    }
}
