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

/// Target platform family used by [`resolve_data_dir_for_platform`].
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DataDirPlatform {
    Windows,
    Apple,
    #[cfg(target_env = "ohos")]
    Harmony,
    Unix,
}

impl DataDirPlatform {
    const fn current() -> Self {
        #[cfg(target_env = "ohos")]
        {
            Self::Harmony
        }
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            Self::Apple
        }
        #[cfg(not(any(
            target_env = "ohos",
            target_os = "windows",
            target_os = "macos",
            target_os = "ios"
        )))]
        {
            Self::Unix
        }
    }
}

fn non_empty_env(get_env: &impl Fn(&str) -> Option<String>, key: &str) -> Option<PathBuf> {
    get_env(key).and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
    })
}

/// Pure helper resolving the persistent data directory for a specific platform family using an
/// injectable environment lookup callback (keeps tests deterministic without mutating process env).
pub(crate) fn resolve_data_dir_for_platform(
    explicit: Option<&Path>,
    platform: DataDirPlatform,
    get_env: impl Fn(&str) -> Option<String>,
) -> PathBuf {
    if let Some(path) = explicit {
        return path.to_path_buf();
    }
    if let Some(env_dir) = non_empty_env(&get_env, "MISE_DATA_DIR") {
        return env_dir;
    }
    match platform {
        DataDirPlatform::Windows => {
            if let Some(local_app_data) = non_empty_env(&get_env, "LOCALAPPDATA") {
                return local_app_data.join("Mise");
            }
            if let Some(app_data) = non_empty_env(&get_env, "APPDATA") {
                return app_data.join("Mise");
            }
            if let Some(user_profile) = non_empty_env(&get_env, "USERPROFILE") {
                return user_profile.join("AppData").join("Local").join("Mise");
            }
            if let Some(home) = non_empty_env(&get_env, "HOME") {
                return home.join("AppData").join("Local").join("Mise");
            }
        }
        DataDirPlatform::Apple => {
            if let Some(home) = non_empty_env(&get_env, "HOME") {
                return home
                    .join("Library")
                    .join("Application Support")
                    .join("Mise");
            }
        }
        #[cfg(target_env = "ohos")]
        DataDirPlatform::Harmony => return PathBuf::from("/data/storage/el2/base/files/mise"),
        DataDirPlatform::Unix => {
            if let Some(home) = non_empty_env(&get_env, "HOME") {
                return home.join(".local").join("share").join("mise");
            }
        }
    }
    PathBuf::from(".mise-data")
}

/// Pure helper resolving the persistent data directory for the active compilation target using an
/// injectable environment lookup callback.
pub(crate) fn resolve_data_dir_with_env(
    explicit: Option<&Path>,
    get_env: impl Fn(&str) -> Option<String>,
) -> PathBuf {
    resolve_data_dir_for_platform(explicit, DataDirPlatform::current(), get_env)
}

/// Resolves the persistent store directory (`explicit` > `MISE_DATA_DIR` > platform AppData/AppSupport/XDG).
pub fn resolve_data_dir(explicit: Option<&Path>) -> PathBuf {
    resolve_data_dir_with_env(explicit, |key| env::var(key).ok())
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
    let mut app = MiseKernelApp::open_with_media(&db_path, &media_dir)?.with_plugin_bridge(
        Box::new(SharedPluginActionBridge::new(Arc::clone(&plugin_host))),
    );
    app.restore_inbox_drafts()?;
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
