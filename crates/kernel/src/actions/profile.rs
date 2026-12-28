//! Typed `KitchenProfile` onboarding & progressive-disclosure actions (ADR-0008).

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{CookingRole, KitchenProfile};
use serde_json::{Value, json};

use crate::actions::{invalid, object_schema};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.get_kitchen_profile",
            "Get Kitchen Profile",
            "Read current KitchenProfile",
            ActionRisk::Read,
            object_schema(json!({}), &[]),
        ),
        ActionDescriptor::new(
            "mise.save_kitchen_profile",
            "Save Kitchen Profile",
            "Save KitchenProfile from onboarding or settings",
            ActionRisk::Write,
            object_schema(
                json!({
                    "role": { "type": "string", "enum": ["family_planner", "solo_cook", "geek_builder"] },
                    "household_size": { "type": "integer", "minimum": 1, "maximum": 20 },
                    "dietary_tags": { "type": "array", "items": { "type": "string" } },
                    "appliances": { "type": "array", "items": { "type": "string" } },
                    "developer_mode_enabled": { "type": "boolean" }
                }),
                &["role", "household_size"],
            ),
        ),
        ActionDescriptor::new(
            "mise.skip_onboarding",
            "Skip Onboarding",
            "Mark first-run onboarding as completed with current defaults",
            ActionRisk::Write,
            object_schema(json!({}), &[]),
        ),
        ActionDescriptor::new(
            "mise.toggle_developer_mode",
            "Toggle Developer Mode",
            "Toggle progressive disclosure of MCP, plugins, and CLI tools",
            ActionRisk::Write,
            object_schema(
                json!({
                    "enabled": { "type": "boolean" }
                }),
                &["enabled"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.get_kitchen_profile" => Some(handle_get(app)),
        "mise.save_kitchen_profile" => Some(handle_save(app, &request.params)),
        "mise.skip_onboarding" => Some(handle_skip(app)),
        "mise.toggle_developer_mode" => Some(handle_toggle_dev(app, &request.params)),
        _ => None,
    }
}

fn handle_get(app: &MiseKernelApp) -> Result<Value, ActionError> {
    let profile = app
        .store
        .get_kitchen_profile_or_default()
        .map_err(map_err)?;
    Ok(profile_response(&profile))
}

fn handle_save(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let role_raw = params
        .get("role")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("missing string `role`"))?;
    let role = CookingRole::parse(role_raw).map_err(map_err)?;
    let size_u64 = params
        .get("household_size")
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid("missing integer `household_size`"))?;
    let household_size =
        u8::try_from(size_u64).map_err(|_| invalid("household_size out of range"))?;

    let dietary_tags = parse_string_array(params, "dietary_tags")?;
    let appliances = parse_string_array(params, "appliances")?;
    let existing = app
        .store
        .get_kitchen_profile_or_default()
        .map_err(map_err)?;
    let developer_mode_enabled = params
        .get("developer_mode_enabled")
        .and_then(Value::as_bool)
        .unwrap_or(existing.developer_mode_enabled || role == CookingRole::GeekBuilder);

    let now = app.next_timestamp_ms();
    let profile = KitchenProfile {
        role,
        household_size,
        dietary_tags,
        appliances,
        onboarding_completed: true,
        developer_mode_enabled,
        updated_at_ms: now,
    }
    .normalized()
    .map_err(map_err)?;

    app.store
        .record_kitchen_profile_snapshot(&profile, &mut app.hlc_clock, now)
        .map_err(map_err)?;
    Ok(profile_response(&profile))
}

fn handle_skip(app: &mut MiseKernelApp) -> Result<Value, ActionError> {
    let now = app.next_timestamp_ms();
    let mut profile = app
        .store
        .get_kitchen_profile_or_default()
        .map_err(map_err)?;
    profile.onboarding_completed = true;
    profile.updated_at_ms = now;
    app.store
        .record_kitchen_profile_snapshot(&profile, &mut app.hlc_clock, now)
        .map_err(map_err)?;
    Ok(profile_response(&profile))
}

fn handle_toggle_dev(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let enabled = params
        .get("enabled")
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid("missing boolean `enabled`"))?;
    let now = app.next_timestamp_ms();
    let mut profile = app
        .store
        .get_kitchen_profile_or_default()
        .map_err(map_err)?;
    profile.developer_mode_enabled = enabled;
    profile.updated_at_ms = now;
    // Allow explicit opt-out even if previously GeekBuilder by keeping flag explicit when toggling.
    if !enabled && profile.role == CookingRole::GeekBuilder {
        profile.role = CookingRole::SoloCook;
    }
    app.store
        .record_kitchen_profile_snapshot(&profile, &mut app.hlc_clock, now)
        .map_err(map_err)?;
    Ok(profile_response(&profile))
}

fn parse_string_array(params: &Value, field: &str) -> Result<Vec<String>, ActionError> {
    let Some(raw) = params.get(field) else {
        return Ok(Vec::new());
    };
    let arr = raw
        .as_array()
        .ok_or_else(|| invalid(format!("`{field}` must be an array of strings")))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = item
            .as_str()
            .ok_or_else(|| invalid(format!("`{field}` entries must be strings")))?;
        out.push(s.to_string());
    }
    Ok(out)
}

fn profile_response(profile: &KitchenProfile) -> Value {
    json!({
        "profile": profile,
        "default_home_tab": profile.default_home_tab(),
        "default_servings": profile.default_servings(),
        "developer_mode_visible": profile.is_developer_mode_visible(),
    })
}
