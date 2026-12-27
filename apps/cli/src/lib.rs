//! Composable `mise-cli` commands and MCP `2026-07-28` stdio + Streamable HTTP `/mcp` server.

pub mod commands;

use std::env;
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
    if let Some(p) = explicit {
        return p.to_path_buf();
    }
    if let Ok(env_dir) = env::var("MISE_DATA_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(home) = env::var("HOME") {
        let base = PathBuf::from(home);
        #[cfg(target_os = "macos")]
        {
            return base
                .join("Library")
                .join("Application Support")
                .join("Mise");
        }
        #[cfg(not(target_os = "macos"))]
        {
            return base.join(".local").join("share").join("mise");
        }
    }
    PathBuf::from(".mise-data")
}

/// Opens a persistent SQLite `AgentKernel<MiseKernelApp>` + `MisePluginHost` in `data_dir`
/// with official built-in plugins (`CookLikeHOC` importer + 3 reference UI/tool/transformer plugins).
pub fn open_cli_runtime(
    data_dir: &Path,
    seed_starter: bool,
) -> Result<(AgentKernel<MiseKernelApp>, Arc<Mutex<MisePluginHost>>), MiseError> {
    fs::create_dir_all(data_dir).map_err(|e| MiseError::Storage(e.to_string()))?;
    let db_path = data_dir.join("mise.db");
    let media_dir = data_dir.join("media");

    let host = Arc::new(Mutex::new(MisePluginHost::new()));
    let mut app = MiseKernelApp::open_with_media(&db_path, &media_dir)?
        .with_plugin_bridge(Box::new(SharedPluginActionBridge::new(Arc::clone(&host))));
    if seed_starter {
        app.seed_starter_pack_if_needed()?;
    }
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .map_err(|e| MiseError::Storage(e.to_string()))?;

    {
        let mut guard = host
            .lock()
            .map_err(|_| MiseError::Storage("plugin host lock poisoned".into()))?;
        let _ = register_cooklikehoc_importer_plugin(&mut guard, &mut kernel);
        let _ = register_sample_ui_plugins(&mut guard, &mut kernel);
    }

    Ok((kernel, host))
}
