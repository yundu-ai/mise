//! Platform-aware data directory resolution and SQLite + `MiseKernelApp` + `MisePluginHost` bootstrap.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ironside_kernel::AgentKernel;
use mise_core::{DeterministicMockAiProvider, MiseError};
use mise_i18n::{LocalePreference, META_DEVICE_LOCALE, resolve_locale};
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use mise_plugins::{
    MisePluginHost, SharedPluginActionBridge, register_cooklikehoc_importer_plugin,
    register_sample_ui_plugins,
};

/// Thread-safe handle to a mounted `AgentKernel<MiseKernelApp>`.
pub type PersistentKernelHandle = Arc<Mutex<AgentKernel<MiseKernelApp>>>;

/// Thread-safe handle to the sandboxed `MisePluginHost`.
pub type PluginHostHandle = Arc<Mutex<MisePluginHost>>;

/// Options governing persistent runtime initialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeBootstrapOptions {
    pub seed_starter_pack: bool,
    pub register_builtin_plugins: bool,
}

impl Default for RuntimeBootstrapOptions {
    fn default() -> Self {
        Self {
            seed_starter_pack: true,
            register_builtin_plugins: true,
        }
    }
}

/// Resolves the platform-appropriate persistent local data directory for Mise.
pub fn default_data_dir() -> PathBuf {
    resolve_data_dir(None)
}

/// Resolves the persistent store directory (`explicit` > `MISE_DATA_DIR` > platform AppSupport/XDG).
pub fn resolve_data_dir(explicit: Option<&Path>) -> PathBuf {
    if let Some(path) = explicit {
        return path.to_path_buf();
    }
    if let Ok(env_dir) = env::var("MISE_DATA_DIR") {
        let trimmed = env_dir.trim();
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

/// Opens a persistent SQLite `AgentKernel<MiseKernelApp>` + `MisePluginHost` in `data_dir`.
/// Returns `(kernel, plugin_host, starter_pack_seeded)`.
pub fn open_persistent_kernel(
    data_dir: &Path,
    options: RuntimeBootstrapOptions,
) -> Result<(AgentKernel<MiseKernelApp>, PluginHostHandle, bool), MiseError> {
    open_persistent_kernel_with_locales(data_dir, options, &[])
}

/// Same as [`open_persistent_kernel`], resolving the initial `StarterPack` language using
/// `app_meta["device_locale"]` -> `os_preferred_locales` -> `en-US`.
pub fn open_persistent_kernel_with_locales(
    data_dir: &Path,
    options: RuntimeBootstrapOptions,
    os_preferred_locales: &[String],
) -> Result<(AgentKernel<MiseKernelApp>, PluginHostHandle, bool), MiseError> {
    fs::create_dir_all(data_dir).map_err(|e| MiseError::Storage(e.to_string()))?;
    let db_path = data_dir.join("mise.db");
    let media_dir = data_dir.join("media");

    let plugin_host = Arc::new(Mutex::new(MisePluginHost::new()));
    let mut app = MiseKernelApp::open_with_media(&db_path, &media_dir)?
        .with_plugin_bridge(Box::new(SharedPluginActionBridge::new(Arc::clone(
            &plugin_host,
        ))))
        .with_ai_provider(Box::new(DeterministicMockAiProvider::default()));
    let seeded = if options.seed_starter_pack {
        let pref = app
            .store()
            .get_app_meta(META_DEVICE_LOCALE)?
            .map_or(LocalePreference::System, |raw| {
                LocalePreference::from_meta_value(&raw)
            });
        let locale = resolve_locale(pref, os_preferred_locales);
        app.seed_starter_pack_if_needed_for(locale.tag())?.seeded
    } else {
        false
    };
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .map_err(|e| MiseError::Storage(e.to_string()))?;

    if options.register_builtin_plugins {
        let mut host = plugin_host
            .lock()
            .map_err(|_| MiseError::Storage("plugin host lock poisoned".into()))?;
        let _ = register_cooklikehoc_importer_plugin(&mut host, &mut kernel);
        let _ = register_sample_ui_plugins(&mut host, &mut kernel);
    }

    Ok((kernel, plugin_host, seeded))
}

/// Creates an ephemeral in-memory kernel + `MisePluginHost` seeded with sample UI slot plugins
/// for headless tests and visual audit fixtures.
pub fn open_demo_kernel() -> (PersistentKernelHandle, PluginHostHandle) {
    let plugin_host = Arc::new(Mutex::new(MisePluginHost::new()));
    let app = MiseKernelApp::open_in_memory()
        .expect("in-memory kernel")
        .with_plugin_bridge(Box::new(SharedPluginActionBridge::new(Arc::clone(
            &plugin_host,
        ))))
        .with_ai_provider(Box::new(DeterministicMockAiProvider::default()));
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config())
        .expect("mount demo kernel");
    if let Ok(mut host) = plugin_host.lock() {
        let _ = register_sample_ui_plugins(&mut host, &mut kernel);
    }
    (Arc::new(Mutex::new(kernel)), plugin_host)
}
