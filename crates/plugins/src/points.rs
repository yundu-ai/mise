//! Contracted Mise extension points, capability names, and declarative native UI slot models.

use ironside_plugins::api::{
    CAPABILITY_EXTENSION_REGISTER, CAPABILITY_ISLAND_DECLARE, ExtensionPointDefinition,
    ExtensionPointId, RegistryHandle,
};
use ironside_plugins::error::RegistryError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXT_IMPORTER: &str = "mise.importer";
pub const EXT_TRANSFORMER: &str = "mise.transformer";
pub const EXT_TOOL: &str = "mise.tool";
pub const EXT_UI_SLOT: &str = "mise.ui_slot";

pub const CAP_IMPORTER_RUN: &str = "mise.importer.run";
pub const CAP_TRANSFORMER_RUN: &str = "mise.transformer.run";
pub const CAP_TOOL_INVOKE: &str = "mise.tool.invoke";
pub const CAP_UI_SLOT_CONTRIBUTE: &str = "mise.ui_slot.contribute";
pub const CAP_ISLAND_DECLARE: &str = CAPABILITY_ISLAND_DECLARE;

/// Registers the four canonical Mise extension points on an Ironside `RegistryHandle`.
pub fn register_mise_extension_points(registry: &mut RegistryHandle) -> Result<(), RegistryError> {
    registry.define_extension_point(
        ExtensionPointDefinition::new(
            ExtensionPointId::new(EXT_IMPORTER),
            "Converts external recipe sources into validated Schema.org JSON-LD or .mise v2 bundles",
        )
        .with_required_capability(format!("{CAPABILITY_EXTENSION_REGISTER}.{EXT_IMPORTER}")),
    )?;
    registry.define_extension_point(
        ExtensionPointDefinition::new(
            ExtensionPointId::new(EXT_TRANSFORMER),
            "Proposes recipe transformations strictly gated through RecipeDraft approval",
        )
        .with_required_capability(format!("{CAPABILITY_EXTENSION_REGISTER}.{EXT_TRANSFORMER}")),
    )?;
    registry.define_extension_point(
        ExtensionPointDefinition::new(
            ExtensionPointId::new(EXT_TOOL),
            "Registers capability-gated kitchen tools invoking authorized kernel Actions",
        )
        .with_required_capability(format!("{CAPABILITY_EXTENSION_REGISTER}.{EXT_TOOL}")),
    )?;
    registry.define_extension_point(
        ExtensionPointDefinition::new(
            ExtensionPointId::new(EXT_UI_SLOT),
            "Declares zero-WebView native UI slot contributions for fixed host surfaces",
        )
        .with_required_capability(format!("{CAPABILITY_EXTENSION_REGISTER}.{EXT_UI_SLOT}")),
    )?;
    Ok(())
}

/// Three fixed host-managed native UI slots open to `MisePlugin` declarative contributions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiSlotId {
    RecipeDetailFooter,
    LibrarySidebarTab,
    CookSessionOverlay,
}

impl UiSlotId {
    pub const ALL: [Self; 3] = [
        Self::RecipeDetailFooter,
        Self::LibrarySidebarTab,
        Self::CookSessionOverlay,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RecipeDetailFooter => "recipe_detail_footer",
            Self::LibrarySidebarTab => "library_sidebar_tab",
            Self::CookSessionOverlay => "cook_session_overlay",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonEmphasis {
    Primary,
    #[default]
    Secondary,
    Quiet,
}

/// Declarative, zero-WebView UI primitives rendered natively with Mise design tokens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiNode {
    Card {
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subtitle: Option<String>,
        #[serde(default)]
        children: Vec<UiNode>,
    },
    Metric {
        label: String,
        value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
    },
    List {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heading: Option<String>,
        items: Vec<String>,
    },
    ActionButton {
        label: String,
        /// Authorized kernel action name (e.g. `mise.scale_recipe`, `mise.propose_draft`).
        action: String,
        #[serde(default)]
        params: Value,
        #[serde(default)]
        emphasis: ButtonEmphasis,
    },
}

/// Optional native view island declaration permitted only for built-in Rust plugins explicitly
/// granted `island.declare`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeIslandHint {
    pub semantic_key: String,
    pub host_kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Contracted payload submitted to the `mise.ui_slot` extension point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiSlotContribution {
    pub slot: UiSlotId,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    pub nodes: Vec<UiNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_island: Option<NativeIslandHint>,
}

/// Resolved active slot contribution annotated with owning plugin identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveUiSlotContribution {
    pub plugin_key: String,
    pub contribution_id: u64,
    pub contribution: UiSlotContribution,
    pub island_authorized: bool,
}
