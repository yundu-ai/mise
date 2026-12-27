//! UI-triggered persistence mutations, `.mise` bundle import, `StarterPack` reload, and plugin slot dispatch.

use std::env;

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use mise_core::{RecipeDraftId, RecipeId};
use mise_plugins::PluginId;
use serde_json::{Value, json};

use super::{sync_plugin_slots_from_host, sync_ui_state_from_kernel};
use crate::state::{MiseScreen, MiseUiState};

const HUMAN_ACTOR_ID: &str = "local-cook";

/// Dispatches a plugin UI slot button press through capability-gated `MisePluginHost` + `KernelPluginBridge`.
pub fn dispatch_plugin_slot_action_in_state(
    st: &mut MiseUiState,
    plugin_key: &str,
    action: &str,
    params: Value,
) -> bool {
    let Some(host_handle) = st.plugin_host.as_ref().map(|h| h.0.clone()) else {
        st.status_banner = Some("No plugin host attached.".into());
        return false;
    };
    let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) else {
        st.status_banner = Some("No kernel attached for plugin action dispatch.".into());
        return false;
    };

    let outcome = {
        let Ok(host) = host_handle.lock() else {
            return false;
        };
        let Ok(mut kernel) = kernel_handle.lock() else {
            return false;
        };
        host.dispatch_ui_slot_action(plugin_key, action, params, &mut kernel)
    };

    match outcome {
        Ok(DispatchOutcome::Applied(out)) => {
            sync_ui_state_from_kernel(&kernel_handle, st);
            sync_plugin_slots_from_host(&host_handle, st);
            let count_hint = out
                .output
                .get("count")
                .and_then(Value::as_u64)
                .map(|n| format!(" ({n} items)"))
                .unwrap_or_default();
            st.status_banner = Some(format!("Plugin `{plugin_key}` ran `{action}`{count_hint}."));
            true
        }
        Ok(DispatchOutcome::PendingApproval(p)) => {
            st.status_banner = Some(format!(
                "Plugin `{plugin_key}` action `{action}` awaits approval #{}.",
                p.id
            ));
            true
        }
        Err(err) => {
            st.status_banner = Some(format!(
                "Plugin `{plugin_key}` blocked on `{action}`: {err}"
            ));
            false
        }
    }
}

/// Deactivates `plugin_id`, reclaiming all contributions and immediately clearing its UI slots.
pub fn deactivate_plugin_in_state(st: &mut MiseUiState, plugin_id: PluginId) {
    let (Some(host_handle), Some(kernel_handle)) = (
        st.plugin_host.as_ref().map(|h| h.0.clone()),
        st.kernel.as_ref().map(|k| k.0.clone()),
    ) else {
        return;
    };
    if let (Ok(mut host), Ok(mut kernel)) = (host_handle.lock(), kernel_handle.lock()) {
        let _ = host.deactivate_plugin(plugin_id, &mut kernel);
    }
    sync_plugin_slots_from_host(&host_handle, st);
}

/// Unloads `plugin_id`, reclaiming all contributions and immediately clearing its UI slots.
pub fn unload_plugin_in_state(st: &mut MiseUiState, plugin_id: PluginId) {
    let (Some(host_handle), Some(kernel_handle)) = (
        st.plugin_host.as_ref().map(|h| h.0.clone()),
        st.kernel.as_ref().map(|k| k.0.clone()),
    ) else {
        return;
    };
    if let (Ok(mut host), Ok(mut kernel)) = (host_handle.lock(), kernel_handle.lock()) {
        let _ = host.unload_plugin(plugin_id, &mut kernel);
    }
    sync_plugin_slots_from_host(&host_handle, st);
}

/// Marks `plugin_id` failed, isolating it and immediately clearing all its UI slot mounts.
pub fn fail_plugin_in_state(st: &mut MiseUiState, plugin_id: PluginId, reason: &str) {
    let (Some(host_handle), Some(kernel_handle)) = (
        st.plugin_host.as_ref().map(|h| h.0.clone()),
        st.kernel.as_ref().map(|k| k.0.clone()),
    ) else {
        return;
    };
    if let (Ok(mut host), Ok(mut kernel)) = (host_handle.lock(), kernel_handle.lock()) {
        let _ = host.mark_plugin_failed(plugin_id, reason, &mut kernel);
    }
    sync_plugin_slots_from_host(&host_handle, st);
}

/// Dispatches `mise.reload_starter_pack` against the persistent kernel and updates UI state.
pub fn reload_starter_pack_in_state(st: &mut MiseUiState) {
    let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) else {
        st.status_banner = Some("Demo fixture mode (no persistent SQLite attached).".into());
        return;
    };
    let result = {
        let Ok(mut kernel) = kernel_handle.lock() else {
            return;
        };
        kernel.dispatch(ActionRequest::new(
            Actor::human(HUMAN_ACTOR_ID),
            "mise.reload_starter_pack",
            json!({}),
        ))
    };
    match result {
        Ok(DispatchOutcome::Applied(out)) => {
            let imported = out.output["report"]["imported_recipe_ids"]
                .as_array()
                .map_or(0, Vec::len);
            let updated = out.output["report"]["updated_recipe_ids"]
                .as_array()
                .map_or(0, Vec::len);
            let skipped = out.output["report"]["skipped_recipe_ids"]
                .as_array()
                .map_or(0, Vec::len);
            let conflicts = out.output["report"]["conflict_drafts"]
                .as_array()
                .map_or(0, Vec::len);
            sync_ui_state_from_kernel(&kernel_handle, st);
            st.status_banner = Some(format!(
                "StarterPack reloaded: +{imported} imported, {updated} updated, {skipped} unchanged, {conflicts} draft conflicts."
            ));
        }
        Ok(other) => st.status_banner = Some(format!("StarterPack reload deferred: {other:?}")),
        Err(err) => st.status_banner = Some(format!("StarterPack reload failed: {err}")),
    }
}

/// Imports a local `.mise` bundle file via `mise.import_recipe_bundle` and refreshes UI state.
pub fn import_bundle_in_state(st: &mut MiseUiState, explicit_path: Option<&str>) {
    let candidate = explicit_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            let t = st.import_bundle_path.trim();
            (!t.is_empty()).then(|| t.to_string())
        })
        .or_else(|| {
            env::var("MISE_IMPORT_BUNDLE")
                .ok()
                .filter(|s| !s.trim().is_empty())
        });

    let Some(path) = candidate else {
        st.status_banner =
            Some("Set a local .mise bundle path (or MISE_IMPORT_BUNDLE) before importing.".into());
        return;
    };

    let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) else {
        st.status_banner = Some("Demo fixture mode (no persistent SQLite attached).".into());
        return;
    };
    let result = {
        let Ok(mut kernel) = kernel_handle.lock() else {
            return;
        };
        kernel.dispatch(ActionRequest::new(
            Actor::human(HUMAN_ACTOR_ID),
            "mise.import_recipe_bundle",
            json!({ "bundle_path": path }),
        ))
    };

    match result {
        Ok(DispatchOutcome::Applied(out)) => {
            let imported = out.output["report"]["imported_recipe_ids"]
                .as_array()
                .map_or(0, Vec::len);
            let updated = out.output["report"]["updated_recipe_ids"]
                .as_array()
                .map_or(0, Vec::len);
            let skipped = out.output["report"]["skipped_recipe_ids"]
                .as_array()
                .map_or(0, Vec::len);
            let conflicts = out.output["report"]["conflict_drafts"]
                .as_array()
                .map_or(0, Vec::len);
            sync_ui_state_from_kernel(&kernel_handle, st);
            st.status_banner = Some(format!(
                "Imported .mise bundle: +{imported} new, {updated} updated, {skipped} skipped, {conflicts} drafts."
            ));
        }
        Ok(other) => st.status_banner = Some(format!("Bundle import pending: {other:?}")),
        Err(err) => st.status_banner = Some(format!("Bundle import failed: {err}")),
    }
}

/// Persists changes from `st.edit_form` into SQLite via `mise.update_recipe` (or `mise.create_recipe`).
pub fn save_edit_form_in_state(st: &mut MiseUiState) {
    let title = st.edit_form.title.trim().to_string();
    if title.is_empty() {
        st.status_banner = Some("Recipe title cannot be empty.".into());
        return;
    }
    let servings = st.edit_form.servings.max(0.5);
    let subtitle = {
        let trimmed = st.edit_form.notes.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    };

    let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) else {
        if let Some(sel_id) = st.selected_recipe_id {
            if let Some(rec) = st.recipes.iter_mut().find(|r| r.id == sel_id) {
                rec.title = title;
                rec.base_servings = servings;
                rec.visibility = st.edit_form.visibility;
                if subtitle.is_some() {
                    rec.subtitle = subtitle;
                }
            }
        }
        st.status_banner = Some("Saved recipe changes.".into());
        return;
    };

    let action = if let Some(rid) = st.selected_recipe_id {
        ActionRequest::new(
            Actor::human(HUMAN_ACTOR_ID),
            "mise.update_recipe",
            json!({
                "recipe_id": rid.to_string(),
                "title": title,
                "subtitle": subtitle,
                "base_servings": servings,
                "visibility": st.edit_form.visibility.as_str(),
            }),
        )
    } else {
        ActionRequest::new(
            Actor::human(HUMAN_ACTOR_ID),
            "mise.create_recipe",
            json!({
                "title": title,
                "subtitle": subtitle,
                "base_servings": servings,
                "visibility": st.edit_form.visibility.as_str(),
            }),
        )
    };

    let res = {
        let Ok(mut kernel) = kernel_handle.lock() else {
            return;
        };
        kernel.dispatch(action)
    };
    match res {
        Ok(DispatchOutcome::Applied(_)) => {
            sync_ui_state_from_kernel(&kernel_handle, st);
            st.status_banner = Some("Saved changes to local SQLite cookbook.".into());
        }
        Ok(other) => st.status_banner = Some(format!("Save deferred: {other:?}")),
        Err(err) => st.status_banner = Some(format!("Save failed: {err}")),
    }
}

/// Deletes a recipe via `mise.delete_recipe` when backed by SQLite (or from memory in demo mode).
pub fn delete_recipe_in_state(st: &mut MiseUiState, recipe_id: RecipeId) {
    let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) else {
        st.recipes.retain(|r| r.id != recipe_id);
        if st.selected_recipe_id == Some(recipe_id) {
            st.selected_recipe_id = st.recipes.first().map(|r| r.id);
        }
        return;
    };
    let res = {
        let Ok(mut kernel) = kernel_handle.lock() else {
            return;
        };
        kernel.dispatch(ActionRequest::new(
            Actor::human(HUMAN_ACTOR_ID),
            "mise.delete_recipe",
            json!({ "recipe_id": recipe_id.to_string() }),
        ))
    };
    if res.is_ok() {
        sync_ui_state_from_kernel(&kernel_handle, st);
        st.status_banner = Some("Deleted recipe from local library.".into());
    }
}

/// Accepts a staged `RecipeDraft` through `mise.accept_draft` when backed by SQLite.
pub fn accept_draft_in_state(st: &mut MiseUiState, draft_id: RecipeDraftId) {
    if let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) {
        let res = {
            let Ok(mut kernel) = kernel_handle.lock() else {
                return;
            };
            kernel.dispatch(ActionRequest::new(
                Actor::human(HUMAN_ACTOR_ID),
                "mise.accept_draft",
                json!({ "draft_id": draft_id.to_string() }),
            ))
        };
        if res.is_ok() {
            sync_ui_state_from_kernel(&kernel_handle, st);
            st.screen = MiseScreen::Library;
            st.status_banner = Some("Accepted draft into live cookbook.".into());
            return;
        }
    }
    if let Some(pos) = st.pending_drafts.iter().position(|d| d.id == draft_id) {
        let draft = st.pending_drafts.remove(pos);
        st.recipes.push(draft.proposed_recipe);
        st.screen = MiseScreen::Library;
    }
}

/// Discards a staged `RecipeDraft` through `mise.discard_draft` when backed by SQLite.
pub fn discard_draft_in_state(st: &mut MiseUiState, draft_id: RecipeDraftId) {
    if let Some(kernel_handle) = st.kernel.as_ref().map(|k| k.0.clone()) {
        let res = {
            let Ok(mut kernel) = kernel_handle.lock() else {
                return;
            };
            kernel.dispatch(ActionRequest::new(
                Actor::human(HUMAN_ACTOR_ID),
                "mise.discard_draft",
                json!({ "draft_id": draft_id.to_string() }),
            ))
        };
        if res.is_ok() {
            sync_ui_state_from_kernel(&kernel_handle, st);
            st.status_banner = Some("Discarded pending draft.".into());
            return;
        }
    }
    st.pending_drafts.retain(|item| item.id != draft_id);
}
