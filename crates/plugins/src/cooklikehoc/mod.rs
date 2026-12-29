//! Official reference `mise.importer` plugin for deterministic `CookLikeHOC` directory packing.
//!
//! Converts a local `CookLikeHOC` checkout (14 top-level categories + `配料/` base preps, Markdown
//! ingredients/steps/nutrition tables, and normalized local dish photos) into a validated `.mise` v2
//! `RecipeBundle` archive without embedding any third-party copyrighted recipe data in the repo.

mod pack;
mod parser;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Arc;

use ironside_core::agent::ActionRisk;
use ironside_kernel::AgentKernel;
use ironside_plugins::api::PluginId;
use ironside_plugins::error::PluginError;
use ironside_plugins::manifest::Contribution;
use mise_core::MiseError;
use mise_kernel::MiseKernelApp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::host::MisePluginHost;
use crate::points::{CAP_IMPORTER_RUN, EXT_IMPORTER};
use crate::samples::{StaticManifestPlugin, static_manifest};
use crate::traits::{ImporterHandler, ImporterOutput};

pub use pack::pack_cooklikehoc_directory;

/// Canonical plugin key for the official `CookLikeHOC` importer plugin.
pub const COOKLIKEHOC_PLUGIN_ID: &str = "mise.official.cooklikehoc";

/// Short importer identifier accepted by `mise-cli pack --plugin` and `plugins run`.
pub const COOKLIKEHOC_IMPORTER_ID: &str = "cooklikehoc";

/// Stable provenance `source_label` attached to imported `CookLikeHOC` recipes.
pub const COOKLIKEHOC_SOURCE_LABEL: &str = "cooklikehoc";

/// Dedicated collection name for base sauces / prep components under `配料/`.
pub const BASE_PREP_CATEGORY: &str = "配料";

/// Fourteen top-level dish category directories recognized in a `CookLikeHOC` repository.
pub const COOKLIKEHOC_CATEGORIES: &[&str] = &[
    "炒菜",
    "蒸菜",
    "炖菜",
    "凉拌",
    "煮锅",
    "烤类",
    "炸品",
    "烫菜",
    "砂锅菜",
    "卤菜",
    "早餐",
    "汤",
    "主食",
    "饮品",
];

const DEFAULT_PACK_TIMESTAMP_MS: i64 = 1_735_000_000_000;

/// Summary statistics emitted by [`pack_cooklikehoc_directory`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CookLikeHocPackStats {
    pub recipe_count: usize,
    pub collection_count: usize,
    pub base_prep_count: usize,
    pub media_asset_count: usize,
}

/// Official `mise.importer` handler converting a `CookLikeHOC` directory into `.mise` v2 bytes.
#[derive(Debug, Default, Clone, Copy)]
pub struct CookLikeHocImporter;

impl ImporterHandler for CookLikeHocImporter {
    fn importer_id(&self) -> &str {
        COOKLIKEHOC_IMPORTER_ID
    }

    fn run_import(&self, source_path: &Path, options: &Value) -> Result<ImporterOutput, MiseError> {
        let now_ms = options
            .get("now_ms")
            .and_then(Value::as_i64)
            .unwrap_or(DEFAULT_PACK_TIMESTAMP_MS);
        let (bytes, _stats) = pack_cooklikehoc_directory(source_path, now_ms)?;
        Ok(ImporterOutput::MiseBundleBytes(bytes))
    }
}

/// Registers, initializes, and activates the official `CookLikeHOC` importer plugin on `host`.
pub fn register_cooklikehoc_importer_plugin(
    host: &mut MisePluginHost,
    kernel: &mut AgentKernel<MiseKernelApp>,
) -> Result<PluginId, PluginError> {
    if let Some(existing) = host.find_plugin_by_key(COOKLIKEHOC_PLUGIN_ID) {
        return Ok(existing);
    }

    host.allow_plugin_capability(
        COOKLIKEHOC_PLUGIN_ID,
        "extension.register.mise.importer",
        ActionRisk::Write,
    );
    host.allow_plugin_capability(COOKLIKEHOC_PLUGIN_ID, CAP_IMPORTER_RUN, ActionRisk::Write);

    let manifest = static_manifest(
        COOKLIKEHOC_PLUGIN_ID,
        "CookLikeHOC Importer",
        vec!["extension.register.mise.importer", CAP_IMPORTER_RUN],
        vec![Contribution {
            extension_point: EXT_IMPORTER.into(),
            data: json!({
                "id": COOKLIKEHOC_IMPORTER_ID,
                "source_label": COOKLIKEHOC_SOURCE_LABEL,
            }),
        }],
    );

    let pid = host.load_static_plugin(manifest, Box::new(StaticManifestPlugin::new()))?;
    host.attach_importer(pid, Arc::new(CookLikeHocImporter));
    host.init_plugin(pid, kernel)?;
    host.activate_plugin(pid, kernel)?;
    Ok(pid)
}
