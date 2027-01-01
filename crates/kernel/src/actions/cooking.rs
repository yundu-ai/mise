//! Multi-session `CookSession` and concurrent `CookingTimer` actions.

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{
    CookLog, CookSession, CookSessionId, CookStepId, CookingTimer, CookingTimerId, IngredientLineId,
};
use serde_json::{Value, json};

use super::{invalid, object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.start_cook_session",
            "Start Cook Session",
            "Start an independent CookSession for a Recipe at target servings",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "target_servings": { "type": "number", "exclusiveMinimum": 0 }
                }),
                &["recipe_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.toggle_session_ingredient",
            "Toggle Session Ingredient",
            "Check or uncheck an IngredientLine within an active CookSession",
            ActionRisk::Write,
            object_schema(
                json!({
                    "session_id": { "type": "string" },
                    "ingredient_id": { "type": "string" }
                }),
                &["session_id", "ingredient_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.toggle_session_step",
            "Toggle Session Step",
            "Mark a CookStep completed or incomplete within an active CookSession",
            ActionRisk::Write,
            object_schema(
                json!({
                    "session_id": { "type": "string" },
                    "step_id": { "type": "string" }
                }),
                &["session_id", "step_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.switch_cook_session",
            "Switch Cook Session",
            "Switch the focused active CookSession without losing progress in other sessions",
            ActionRisk::Write,
            object_schema(
                json!({ "session_id": { "type": "string" } }),
                &["session_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.finish_cook_session",
            "Finish Cook Session",
            "Close a CookSession and record a meal unless explicitly abandoned",
            ActionRisk::Write,
            object_schema(
                json!({ "session_id": { "type": "string" }, "abandon": {"type":"boolean"} }),
                &["session_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.start_timer",
            "Start Cooking Timer",
            "Start a CookingTimer from a CookStep suggested duration or manually",
            ActionRisk::Write,
            object_schema(
                json!({
                    "label": { "type": "string" },
                    "duration_secs": { "type": "integer", "minimum": 1 },
                    "session_id": { "type": ["string", "null"] },
                    "step_id": { "type": ["string", "null"] }
                }),
                &[],
            ),
        ),
        ActionDescriptor::new(
            "mise.control_timer",
            "Control Cooking Timer",
            "Pause, resume, adjust, reset, or cancel a CookingTimer",
            ActionRisk::Write,
            object_schema(
                json!({
                    "timer_id": { "type": "string" },
                    "command": { "type": "string", "enum": ["pause", "resume", "adjust", "reset", "cancel"] },
                    "delta_secs": { "type": "integer" }
                }),
                &["timer_id", "command"],
            ),
        ),
        ActionDescriptor::new(
            "mise.tick_timers",
            "Advance Timer Clock",
            "Deterministically advance active CookingTimers by elapsed_ms",
            ActionRisk::Write,
            object_schema(
                json!({
                    "elapsed_ms": { "type": "integer", "minimum": 0 },
                    "elapsed_by_timer_ms": {
                        "type": "object",
                        "description": "Time running within this tick, at most elapsed_ms. Omitted timers use the full tick.",
                        "propertyNames": {"format": "uuid"},
                        "additionalProperties": {"type": "integer", "minimum": 0}
                    }
                }),
                &["elapsed_ms"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    let action = match request.action.as_str() {
        "mise.start_cook_session" => start_cook_session,
        "mise.toggle_session_ingredient" => toggle_session_ingredient,
        "mise.toggle_session_step" => toggle_session_step,
        "mise.switch_cook_session" => switch_cook_session,
        "mise.finish_cook_session" => finish_cook_session,
        "mise.start_timer" => start_timer,
        "mise.control_timer" => control_timer,
        // Reconstruct elapsed wall time on launch instead of writing SQLite every frame.
        "mise.tick_timers" => return Some(tick_timers(app, &request.params)),
        _ => return None,
    };
    let previous = (
        app.sessions.clone(),
        app.active_session_id,
        app.timers.clone(),
    );
    let result = action(app, &request.params).and_then(|out| {
        if request.action != "mise.finish_cook_session" {
            app.save_cooking(None).map_err(map_err)?;
        }
        Ok(out)
    });
    if result.is_err() {
        (app.sessions, app.active_session_id, app.timers) = previous;
    }
    Some(result)
}

fn start_cook_session(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let recipe = app
        .store
        .get_recipe(recipe_id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("recipe `{recipe_id}` not found"),
        })?;
    let target_servings = params
        .get("target_servings")
        .and_then(Value::as_f64)
        .unwrap_or(recipe.base_servings);
    let now = app.next_timestamp_ms();
    let session = CookSession::start(&recipe, target_servings, now).map_err(map_err)?;
    let scaled = recipe
        .scaled_ingredients(target_servings)
        .map_err(map_err)?;
    app.active_session_id = Some(session.id);
    app.sessions.insert(session.id, session.clone());
    Ok(json!({ "session": session, "scaled_ingredients": scaled }))
}

fn toggle_session_ingredient(
    app: &mut MiseKernelApp,
    params: &Value,
) -> Result<Value, ActionError> {
    let sid =
        CookSessionId::parse(req_str(params, "session_id")?).map_err(|e| invalid(e.to_string()))?;
    let ing_id = IngredientLineId::parse(req_str(params, "ingredient_id")?)
        .map_err(|e| invalid(e.to_string()))?;
    let session = app
        .sessions
        .get_mut(&sid)
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("cook session `{sid}` not found"),
        })?;
    let checked = session.toggle_ingredient(ing_id);
    Ok(json!({ "session_id": sid, "ingredient_id": ing_id, "checked": checked }))
}

fn toggle_session_step(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let sid =
        CookSessionId::parse(req_str(params, "session_id")?).map_err(|e| invalid(e.to_string()))?;
    let step_id =
        CookStepId::parse(req_str(params, "step_id")?).map_err(|e| invalid(e.to_string()))?;
    let session = app
        .sessions
        .get_mut(&sid)
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("cook session `{sid}` not found"),
        })?;
    let completed = session.toggle_step(step_id);
    Ok(json!({ "session_id": sid, "step_id": step_id, "completed": completed }))
}

fn switch_cook_session(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let sid =
        CookSessionId::parse(req_str(params, "session_id")?).map_err(|e| invalid(e.to_string()))?;
    if !app.sessions.contains_key(&sid) {
        return Err(ActionError::ExecutionFailed {
            reason: format!("cook session `{sid}` not found"),
        });
    }
    app.active_session_id = Some(sid);
    Ok(json!({ "active_session_id": sid }))
}

fn finish_cook_session(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let sid =
        CookSessionId::parse(req_str(params, "session_id")?).map_err(|e| invalid(e.to_string()))?;
    let recipe_id = app
        .sessions
        .get(&sid)
        .ok_or_else(|| invalid("session not found"))?
        .recipe_id;
    let log = if params["abandon"] == true {
        None
    } else {
        let now = app.next_timestamp_ms();
        let log = CookLog::new(recipe_id, now, None, "", Vec::new()).map_err(map_err)?;
        Some(log)
    };
    app.sessions.remove(&sid);
    let mut cancelled = Vec::new();
    for timer in app
        .timers
        .values_mut()
        .filter(|t| t.session_id == Some(sid) && t.is_visible_in_tray())
    {
        timer.cancel();
        cancelled.push(timer.id);
    }
    if app.active_session_id == Some(sid) {
        app.active_session_id = app.sessions.keys().next().copied();
    }
    app.save_cooking(log.as_ref()).map_err(map_err)?;
    Ok(
        json!({ "session_id": sid, "finished": log.is_some(), "cook_log": log, "cancelled_timer_ids":cancelled }),
    )
}

fn start_timer(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let session_id = params
        .get("session_id")
        .and_then(Value::as_str)
        .map(|s| CookSessionId::parse(s).map_err(|e| invalid(e.to_string())))
        .transpose()?;
    let step_id = params
        .get("step_id")
        .and_then(Value::as_str)
        .map(|s| CookStepId::parse(s).map_err(|e| invalid(e.to_string())))
        .transpose()?;

    // If launching from a session step without explicit duration/label, resolve from CookStep.
    let mut resolved_duration = params
        .get("duration_secs")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok());
    let mut resolved_label = params
        .get("label")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    if let (Some(sid), Some(st_id)) = (session_id, step_id) {
        if let Some(session) = app.sessions.get(&sid) {
            if let Ok(Some(recipe)) = app.store.get_recipe(session.recipe_id) {
                if let Some(step) = recipe.steps.iter().find(|s| s.id == st_id) {
                    if resolved_duration.is_none() {
                        resolved_duration = step.suggested_duration_secs;
                    }
                    if resolved_label.is_none() {
                        resolved_label = Some(format!("{}: {}", recipe.title, step.instruction));
                    }
                }
            }
        }
    }

    let duration_secs = resolved_duration
        .ok_or_else(|| invalid("missing `duration_secs` and step has no suggested duration"))?;
    let label = resolved_label.unwrap_or_else(|| "Cooking Timer".into());

    let now = app.next_timestamp_ms();
    let timer =
        CookingTimer::start(label, duration_secs, session_id, step_id, now).map_err(map_err)?;
    app.timers.insert(timer.id, timer.clone());
    Ok(json!({ "timer": timer }))
}

fn control_timer(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let tid =
        CookingTimerId::parse(req_str(params, "timer_id")?).map_err(|e| invalid(e.to_string()))?;
    let command = req_str(params, "command")?;
    let timer = app
        .timers
        .get_mut(&tid)
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("timer `{tid}` not found"),
        })?;

    // Only explicit ticks advance countdowns. Other actions increment the logical write clock.
    let now = timer.last_tick_ms;
    match command {
        "pause" => timer.pause(now),
        "resume" => timer.resume(now),
        "adjust" => {
            let delta = params
                .get("delta_secs")
                .and_then(Value::as_i64)
                .ok_or_else(|| invalid("missing integer `delta_secs` for adjust"))?;
            timer.adjust_secs(delta, now);
        }
        "reset" => timer.reset(now),
        "cancel" => timer.cancel(),
        other => return Err(invalid(format!("unknown timer command `{other}`"))),
    }
    Ok(json!({ "timer": timer.clone() }))
}

fn tick_timers(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let elapsed_ms = params
        .get("elapsed_ms")
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid("missing integer `elapsed_ms`"))?;
    if elapsed_ms < 0 {
        return Err(invalid("elapsed_ms must be non-negative"));
    }
    let mut overrides = std::collections::BTreeMap::new();
    if let Some(values) = params.get("elapsed_by_timer_ms") {
        let values = values
            .as_object()
            .ok_or_else(|| invalid("elapsed_by_timer_ms must be an object"))?;
        for (key, value) in values {
            let id = CookingTimerId::parse(key).map_err(|e| invalid(e.to_string()))?;
            let duration = value
                .as_i64()
                .filter(|ms| (0..=elapsed_ms).contains(ms))
                .ok_or_else(|| invalid("timer elapsed time must be an integer within the tick"))?;
            if overrides.insert(id, duration).is_some() {
                return Err(invalid("duplicate timer id in elapsed_by_timer_ms"));
            }
        }
    }
    let now = app.advance_clock_ms(elapsed_ms);
    let mut expired_ids = Vec::new();
    for timer in app.timers.values_mut() {
        // Action timestamps also advance on unrelated writes. Only count elapsed clock time.
        let delta = overrides.get(&timer.id).copied().unwrap_or(elapsed_ms);
        if timer.advance_to(timer.last_tick_ms.saturating_add(delta)) {
            expired_ids.push(timer.id);
        }
    }
    let active_tray: Vec<_> = app
        .timers
        .values()
        .filter(|t| t.is_visible_in_tray())
        .cloned()
        .collect();
    Ok(json!({
        "now_ms": now,
        "expired_timer_ids": expired_ids,
        "tray_timers": active_tray,
    }))
}
