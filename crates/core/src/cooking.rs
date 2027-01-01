//! Ephemeral multi-dish `CookSession` and concurrent `CookingTimer` state machine.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    CookSessionId, CookStepId, CookingTimerId, IngredientLineId, MiseError, Recipe, RecipeId,
};

/// Active cooking runtime for a single dish. Multiple `CookSession`s can run concurrently.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CookSession {
    pub id: CookSessionId,
    pub recipe_id: RecipeId,
    pub recipe_title: String,
    pub target_servings: f64,
    #[serde(default)]
    pub checked_ingredients: BTreeSet<IngredientLineId>,
    #[serde(default)]
    pub completed_steps: BTreeSet<CookStepId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_step_id: Option<CookStepId>,
    pub started_at_ms: i64,
}

impl CookSession {
    pub fn start(recipe: &Recipe, target_servings: f64, now_ms: i64) -> Result<Self, MiseError> {
        if !target_servings.is_finite() || target_servings <= 0.0 {
            return Err(MiseError::InvalidInput(
                "target_servings must be positive and finite".into(),
            ));
        }
        Ok(Self {
            id: CookSessionId::new(),
            recipe_id: recipe.id,
            recipe_title: recipe.title.clone(),
            target_servings,
            checked_ingredients: BTreeSet::new(),
            completed_steps: BTreeSet::new(),
            active_step_id: recipe.steps.first().map(|s| s.id),
            started_at_ms: now_ms,
        })
    }

    pub fn toggle_ingredient(&mut self, id: IngredientLineId) -> bool {
        if self.checked_ingredients.contains(&id) {
            self.checked_ingredients.remove(&id);
            false
        } else {
            self.checked_ingredients.insert(id);
            true
        }
    }

    pub fn toggle_step(&mut self, id: CookStepId) -> bool {
        if self.completed_steps.contains(&id) {
            self.completed_steps.remove(&id);
            false
        } else {
            self.completed_steps.insert(id);
            true
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimerStatus {
    Running,
    Paused,
    Completed,
    Cancelled,
}

/// Independent countdown timer attached to a `CookSession` (or standalone) and surfaced in the global tray.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CookingTimer {
    pub id: CookingTimerId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<CookSessionId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_id: Option<CookStepId>,
    pub label: String,
    pub total_duration_ms: u64,
    pub remaining_ms: u64,
    pub status: TimerStatus,
    pub last_tick_ms: i64,
}

impl CookingTimer {
    pub fn start(
        label: impl Into<String>,
        duration_secs: u32,
        session_id: Option<CookSessionId>,
        step_id: Option<CookStepId>,
        now_ms: i64,
    ) -> Result<Self, MiseError> {
        if duration_secs == 0 {
            return Err(MiseError::InvalidInput(
                "timer duration_secs must be greater than zero".into(),
            ));
        }
        let label = label.into().trim().to_string();
        if label.is_empty() {
            return Err(MiseError::InvalidInput(
                "timer label must not be empty".into(),
            ));
        }
        let duration_ms = u64::from(duration_secs) * 1_000;
        Ok(Self {
            id: CookingTimerId::new(),
            session_id,
            step_id,
            label,
            total_duration_ms: duration_ms,
            remaining_ms: duration_ms,
            status: TimerStatus::Running,
            last_tick_ms: now_ms,
        })
    }

    /// Advances the timer to `now_ms`. Returns `true` if it just transitioned into `Completed`.
    pub fn advance_to(&mut self, now_ms: i64) -> bool {
        if now_ms <= self.last_tick_ms {
            return false;
        }
        if self.status != TimerStatus::Running {
            self.last_tick_ms = now_ms;
            return false;
        }
        let elapsed = (now_ms - self.last_tick_ms) as u64;
        self.last_tick_ms = now_ms;
        if elapsed >= self.remaining_ms {
            self.remaining_ms = 0;
            self.status = TimerStatus::Completed;
            true
        } else {
            self.remaining_ms -= elapsed;
            false
        }
    }

    pub fn pause(&mut self, now_ms: i64) {
        if self.status == TimerStatus::Running {
            let expired = self.advance_to(now_ms);
            if !expired {
                self.status = TimerStatus::Paused;
            }
        }
    }

    pub fn resume(&mut self, now_ms: i64) {
        if self.status == TimerStatus::Paused && self.remaining_ms > 0 {
            self.last_tick_ms = now_ms;
            self.status = TimerStatus::Running;
        }
    }

    pub fn adjust_secs(&mut self, delta_secs: i64, now_ms: i64) {
        if self.status == TimerStatus::Running {
            self.advance_to(now_ms);
        }
        if matches!(self.status, TimerStatus::Running | TimerStatus::Paused) {
            let delta_ms = delta_secs.saturating_mul(1_000);
            if delta_ms >= 0 {
                let add = delta_ms as u64;
                self.remaining_ms = self.remaining_ms.saturating_add(add);
                self.total_duration_ms = self.total_duration_ms.max(self.remaining_ms);
            } else {
                let sub = delta_ms.unsigned_abs();
                self.remaining_ms = self.remaining_ms.saturating_sub(sub);
                if self.remaining_ms == 0 {
                    self.status = TimerStatus::Completed;
                }
            }
        }
    }

    pub fn reset(&mut self, now_ms: i64) {
        self.remaining_ms = self.total_duration_ms;
        self.last_tick_ms = now_ms;
        self.status = TimerStatus::Paused;
    }

    pub fn cancel(&mut self) {
        self.status = TimerStatus::Cancelled;
    }

    pub fn is_running(&self) -> bool {
        self.status == TimerStatus::Running && self.remaining_ms > 0
    }

    pub fn is_visible_in_tray(&self) -> bool {
        matches!(
            self.status,
            TimerStatus::Running | TimerStatus::Paused | TimerStatus::Completed
        )
    }
}
