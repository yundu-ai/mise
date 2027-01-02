//! Contracted Mise extension points and capability names.
//!
//! Pure UI slot data contracts (`UiSlotId`, `UiNode`, `UiSlotContribution`, etc.) live in
//! `mise-core::ext` as the single source of truth so UI and runtime crates stay decoupled from
//! any plugin engine.

use ironside_plugins::api::{
    CAPABILITY_EXTENSION_REGISTER, CAPABILITY_ISLAND_DECLARE, ExtensionPointDefinition,
    ExtensionPointId, RegistryHandle,
};
use ironside_plugins::error::RegistryError;

pub use mise_core::{
    ActiveUiSlotContribution, ButtonEmphasis, NativeIslandHint, UiNode, UiSlotContribution,
    UiSlotId,
};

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
