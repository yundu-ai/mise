//! Real local SQLite + `AgentKernel<MiseKernelApp>` + `MisePluginHost` persistence bootstrap & sync.

mod actions;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ironside_kernel::AgentKernel;
use mise_core::{DraftStatus, MiseError};
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use mise_plugins::{
    MisePluginHost, SharedPluginActionBridge, UiSlotId, register_cooklikehoc_importer_plugin,
    register_sample_ui_plugins,
};

use crate::state::MiseUiState;

pub use actions::{
    accept_draft_in_state, deactivate_plugin_in_state, delete_recipe_in_state,
    discard_draft_in_state, dispatch_plugin_slot_action_in_state, fail_plugin_in_state,
    import_bundle_in_state, reload_starter_pack_in_state, save_edit_form_in_state,
    unload_plugin_in_state,
};

/// Thread-safe handle to a real SQLite-backed `AgentKernel<MiseKernelApp>`.
pub type PersistentKernelHandle = Arc<Mutex<AgentKernel<MiseKernelApp>>>;

/// Thread-safe handle to the sandboxed `MisePluginHost`.
pub type PluginHostHandle = Arc<Mutex<MisePluginHost>>;

/// Debug-printable cloneable wrapper around [`PersistentKernelHandle`] for reactive UI state.
#[derive(Clone)]
pub struct KernelRef(pub PersistentKernelHandle);

impl std::fmt::Debug for KernelRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KernelRef(<persistent SQLite AgentKernel>)")
    }
}

/// Debug-printable cloneable wrapper around [`PluginHostHandle`] for reactive UI state.
#[derive(Clone)]
pub struct PluginHostRef(pub PluginHostHandle);

impl std::fmt::Debug for PluginHostRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PluginHostRef(<MisePluginHost>)")
    }
}

/// Resolves the platform-appropriate persistent local data directory for Mise.
pub fn default_data_dir() -> PathBuf {
    if let Ok(explicit) = env::var("MISE_DATA_DIR") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(home) = env::var("HOME") {
        let home_path = PathBuf::from(home);
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            return home_path
                .join("Library")
                .join("Application Support")
                .join("Mise");
        }
        #[cfg(not(any(target_os = "macos", target_os = "ios")))]
        {
            return home_path.join(".local").join("share").join("mise");
        }
    }
    PathBuf::from(".mise-data")
}

/// Opens a persistent SQLite `MiseKernelApp` in `data_dir`, seeds the built-in `StarterPack`
/// once on first launch, wires `MisePluginHost` (with the official `CookLikeHOC` importer and
/// 3 reference UI slot plugins), and mounts the kernel.
pub fn open_persistent_kernel(
    data_dir: &Path,
) -> Result<(PersistentKernelHandle, PluginHostHandle, bool), MiseError> {
    fs::create_dir_all(data_dir).map_err(|e| MiseError::Storage(e.to_string()))?;
    let db_path = data_dir.join("mise.db");
    let media_dir = data_dir.join("media");

    let plugin_host = Arc::new(Mutex::new(MisePluginHost::new()));
    let mut app = MiseKernelApp::open_with_media(&db_path, &media_dir)?.with_plugin_bridge(
        Box::new(SharedPluginActionBridge::new(Arc::clone(&plugin_host))),
    );
    let seed_report = app.seed_starter_pack_if_needed()?;
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .map_err(|e| MiseError::Storage(e.to_string()))?;

    {
        let mut host = plugin_host
            .lock()
            .map_err(|_| MiseError::Storage("plugin host lock poisoned".into()))?;
        let _ = register_cooklikehoc_importer_plugin(&mut host, &mut kernel);
        let _ = register_sample_ui_plugins(&mut host, &mut kernel);
    }

    Ok((
        Arc::new(Mutex::new(kernel)),
        plugin_host,
        seed_report.seeded,
    ))
}

/// Creates an ephemeral in-memory kernel + `MisePluginHost` populated with the 3 sample UI slot
/// plugins for headless tests and visual audit fixtures.
pub fn open_demo_plugin_runtime() -> (PersistentKernelHandle, PluginHostHandle) {
    let plugin_host = Arc::new(Mutex::new(MisePluginHost::new()));
    let app = MiseKernelApp::open_in_memory()
        .expect("in-memory kernel")
        .with_plugin_bridge(Box::new(SharedPluginActionBridge::new(Arc::clone(
            &plugin_host,
        ))));
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .expect("mount demo kernel");
    if let Ok(mut host) = plugin_host.lock() {
        let _ = register_sample_ui_plugins(&mut host, &mut kernel);
    }
    (Arc::new(Mutex::new(kernel)), plugin_host)
}

/// Refreshes active declarative UI contributions for all three fixed slots from `MisePluginHost`.
pub fn sync_plugin_slots_from_host(host_handle: &PluginHostHandle, st: &mut MiseUiState) {
    let Ok(host) = host_handle.lock() else {
        return;
    };
    st.detail_footer_slots = host.ui_slot_contributions(UiSlotId::RecipeDetailFooter);
    st.library_sidebar_slots = host.ui_slot_contributions(UiSlotId::LibrarySidebarTab);
    st.cook_overlay_slots = host.ui_slot_contributions(UiSlotId::CookSessionOverlay);
}

/// Refreshes `MiseUiState` slices (`recipes`, `collections`, `pending_drafts`) from real SQLite.
pub fn sync_ui_state_from_kernel(kernel_handle: &PersistentKernelHandle, st: &mut MiseUiState) {
    let Ok(kernel) = kernel_handle.lock() else {
        return;
    };
    let app = kernel.app();
    st.kitchen_profile = app.kitchen_profile();
    if let Ok(mut recipes) = app.store().search_recipes(&Default::default()) {
        if !st.kitchen_profile.dietary_tags.is_empty() || !st.kitchen_profile.appliances.is_empty()
        {
            let profile = st.kitchen_profile.clone();
            recipes.sort_by(|a, b| {
                let sa = profile.recommendation_score(&a.title, a.subtitle.as_deref());
                let sb = profile.recommendation_score(&b.title, b.subtitle.as_deref());
                sb.cmp(&sa)
            });
        }
        st.recipes = recipes;
    }
    if let Ok(cols) = app.store().list_collections() {
        st.collections = cols;
    }
    if let Ok(entries) = app.store().list_meal_plan_range(None, None) {
        st.meal_plan = entries;
    }
    if let Ok(items) = app.store().list_shopping_items() {
        st.shopping_list = items;
    }
    st.pending_drafts = app
        .drafts()
        .values()
        .filter(|d| d.status == DraftStatus::Pending)
        .cloned()
        .collect();

    let current_valid = st
        .selected_recipe_id
        .is_some_and(|id| st.recipes.iter().any(|r| r.id == id));
    if !current_valid {
        if let Some(first) = st.recipes.first().map(|r| r.id) {
            st.select_recipe(first);
        } else {
            st.selected_recipe_id = None;
        }
    } else if let Some(sel_id) = st.selected_recipe_id {
        if let Some(rec) = st.recipes.iter().find(|r| r.id == sel_id).cloned() {
            st.edit_form.title = rec.title;
            st.edit_form.servings = rec.base_servings;
            st.edit_form.visibility = rec.visibility;
        }
    }
}
