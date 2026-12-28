//! Composable `mise-cli` commands and MCP `2026-07-28` stdio + Streamable HTTP `/mcp` server.

pub mod commands;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ironside_kernel::AgentKernel;
use mise_core::MiseError;
use mise_kernel::MiseKernelApp;
use mise_plugins::MisePluginHost;
use mise_runtime::{RuntimeBootstrapOptions, open_persistent_kernel};

pub const EXIT_OK: i32 = 0;
pub const EXIT_ERROR: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_NOT_FOUND: i32 = 4;
pub const EXIT_VALIDATION_FAILED: i32 = 5;

/// Resolves the persistent store directory for `mise-cli` (`--data-dir` > `MISE_DATA_DIR` > default).
pub fn resolve_data_dir(explicit: Option<&Path>) -> PathBuf {
    mise_runtime::resolve_data_dir(explicit)
}

/// Opens a persistent SQLite `AgentKernel<MiseKernelApp>` + `MisePluginHost` in `data_dir`
/// via the shared headless `mise-runtime` bootstrap.
pub fn open_cli_runtime(
    data_dir: &Path,
    seed_starter: bool,
) -> Result<(AgentKernel<MiseKernelApp>, Arc<Mutex<MisePluginHost>>), MiseError> {
    let (kernel, host, _seeded) = open_persistent_kernel(
        data_dir,
        RuntimeBootstrapOptions {
            seed_starter_pack: seed_starter,
            register_builtin_plugins: true,
        },
    )?;
    Ok((kernel, host))
}
