//! Core-decoupled extension contracts and hexagonal host port (`ExtensionHostPort`).
//!
//! Keeps `mise-core`, `mise-runtime`, and `mise-features` completely free of any plugin runtime
//! engine or concrete plugin implementation dependencies.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Opaque numeric handle identifying a loaded plugin inside an [`ExtensionHostPort`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ExtensionPluginHandle(pub u64);

/// Three fixed host-managed native UI slots open to declarative plugin contributions.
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

/// Optional native view island declaration permitted only for explicitly authorized plugins.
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

/// Outcome returned when a plugin UI slot dispatches an authorized kernel action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ExtensionDispatchOutcome {
    Applied { output: Value },
    PendingApproval { approval_id: u64 },
}

/// Callback invoked by an [`ExtensionHostPort`] to execute an authorized kernel action
/// without coupling `mise-core` to `ironside-kernel`.
pub type KernelActionDispatcher<'a> =
    &'a mut dyn FnMut(&str, &str, Value) -> Result<ExtensionDispatchOutcome, String>;

/// Hexagonal port decoupling `mise-runtime` and `mise-features` from concrete plugin hosts.
pub trait ExtensionHostPort: Send {
    /// Returns active declarative UI contributions for `slot`, localized for `locale_tag`.
    fn ui_slot_contributions(
        &self,
        slot: UiSlotId,
        locale_tag: &str,
    ) -> Vec<ActiveUiSlotContribution>;

    /// Dispatches an authorized action triggered from a plugin UI slot.
    fn dispatch_ui_slot_action(
        &self,
        plugin_key: &str,
        action: &str,
        params: Value,
        dispatch_kernel: KernelActionDispatcher<'_>,
    ) -> Result<ExtensionDispatchOutcome, String>;

    /// Looks up a loaded plugin's opaque handle by its canonical identifier.
    fn find_plugin_by_key(&self, plugin_key: &str) -> Option<ExtensionPluginHandle>;

    /// Deactivates a plugin and reclaims its UI slot contributions.
    fn deactivate_plugin(&mut self, handle: ExtensionPluginHandle);

    /// Unloads a plugin and reclaims all resources.
    fn unload_plugin(&mut self, handle: ExtensionPluginHandle);

    /// Marks a plugin as faulted and reclaims its contributions.
    fn mark_plugin_failed(&mut self, handle: ExtensionPluginHandle, reason: &str);
}

/// Default zero-dependency extension host used when no plugin engine is mounted.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopExtensionHost;

impl ExtensionHostPort for NoopExtensionHost {
    fn ui_slot_contributions(
        &self,
        _slot: UiSlotId,
        _locale_tag: &str,
    ) -> Vec<ActiveUiSlotContribution> {
        Vec::new()
    }

    fn dispatch_ui_slot_action(
        &self,
        plugin_key: &str,
        action: &str,
        _params: Value,
        _dispatch_kernel: KernelActionDispatcher<'_>,
    ) -> Result<ExtensionDispatchOutcome, String> {
        Err(format!(
            "no extension host mounted to execute `{action}` for plugin `{plugin_key}`"
        ))
    }

    fn find_plugin_by_key(&self, _plugin_key: &str) -> Option<ExtensionPluginHandle> {
        None
    }

    fn deactivate_plugin(&mut self, _handle: ExtensionPluginHandle) {}
    fn unload_plugin(&mut self, _handle: ExtensionPluginHandle) {}
    fn mark_plugin_failed(&mut self, _handle: ExtensionPluginHandle, _reason: &str) {}
}
