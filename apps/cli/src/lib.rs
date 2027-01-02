//! Composable `mise-cli` commands and MCP `2026-07-28` stdio + Streamable HTTP `/mcp` server.

pub mod commands;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ironside_kernel::AgentKernel;
use mise_core::MiseError;
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use mise_plugins::{
    MisePluginHost, SharedPluginActionBridge, register_cooklikehoc_importer_plugin,
    register_sample_ui_plugins,
};

pub const EXIT_OK: i32 = 0;
pub const EXIT_ERROR: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_NOT_FOUND: i32 = 4;
pub const EXIT_VALIDATION_FAILED: i32 = 5;

/// Resolves the persistent store directory for `mise-cli` (`--data-dir` > `MISE_DATA_DIR` > default).
pub fn resolve_data_dir(explicit: Option<&Path>) -> PathBuf {
    mise_runtime::resolve_data_dir(explicit)
}

/// Layer 5 Composition Root for `mise-cli`: opens the persistent SQLite `AgentKernel<MiseKernelApp>`
/// and mounts the independent `MisePluginHost` without coupling `mise-runtime` to plugins.
pub fn open_cli_runtime(
    data_dir: &Path,
    seed_starter: bool,
) -> Result<(AgentKernel<MiseKernelApp>, Arc<Mutex<MisePluginHost>>), MiseError> {
    fs::create_dir_all(data_dir).map_err(|e| MiseError::Storage(e.to_string()))?;
    let db_path = data_dir.join("mise.db");
    let media_dir = data_dir.join("media");

    let plugin_host = Arc::new(Mutex::new(MisePluginHost::new()));
    let mut app = MiseKernelApp::open_with_media(&db_path, &media_dir)?.with_plugin_bridge(
        Box::new(SharedPluginActionBridge::new(Arc::clone(&plugin_host))),
    );
    if seed_starter {
        let _ = app.seed_starter_pack_if_needed()?;
    }
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .map_err(|e| MiseError::Storage(e.to_string()))?;
    {
        let mut host = plugin_host
            .lock()
            .map_err(|_| MiseError::Storage("plugin host lock poisoned".into()))?;
        let _ = register_cooklikehoc_importer_plugin(&mut host, &mut kernel);
        let _ = register_sample_ui_plugins(&mut host, &mut kernel);
    }
    Ok((kernel, plugin_host))
}
