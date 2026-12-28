//! Sandboxed `MisePlugin` runtime, contracted extension points (`mise.importer`,
//! `mise.transformer`, `mise.tool`, `mise.ui_slot`), and official reference plugins.

pub mod cooklikehoc;
pub mod host;
pub mod kernel_bridge;
pub mod points;
pub mod samples;
#[cfg(test)]
mod tests;
pub mod traits;

pub use cooklikehoc::{
    BASE_PREP_CATEGORY, COOKLIKEHOC_CATEGORIES, COOKLIKEHOC_IMPORTER_ID, COOKLIKEHOC_PLUGIN_ID,
    COOKLIKEHOC_SOURCE_LABEL, CookLikeHocImporter, CookLikeHocPackStats,
    pack_cooklikehoc_directory, register_cooklikehoc_importer_plugin,
};

pub use host::MisePluginHost;
pub use ironside_plugins::api::{PluginId, PluginLifecycle};
pub use ironside_plugins::error::PluginError;
pub use ironside_plugins::manifest::{Contribution, PluginInfo, PluginManifest, RuntimeType};
pub use ironside_plugins::runtime::{PluginState, SandboxLimits};
pub use kernel_bridge::SharedPluginActionBridge;
pub use points::{
    ActiveUiSlotContribution, ButtonEmphasis, CAP_IMPORTER_RUN, CAP_ISLAND_DECLARE,
    CAP_TOOL_INVOKE, CAP_TRANSFORMER_RUN, CAP_UI_SLOT_CONTRIBUTE, EXT_IMPORTER, EXT_TOOL,
    EXT_TRANSFORMER, EXT_UI_SLOT, NativeIslandHint, UiNode, UiSlotContribution, UiSlotId,
    register_mise_extension_points,
};
pub use samples::{
    HomeScaleTransformer, PantrySummaryTool, SAMPLE_KITCHEN_ASSIST_PLUGIN_ID,
    SAMPLE_NUTRITION_PLUGIN_ID, SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID, StaticManifestPlugin,
    localize_sample_ui_slot, register_sample_ui_plugins, static_manifest,
};
pub use traits::{
    ImporterHandler, ImporterOutput, ToolHandler, TransformerHandler, TransformerProposal,
};
