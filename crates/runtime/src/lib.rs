//! Headless cross-platform application runtime for Mise.
//!
//! Assembles `AgentKernel<MiseKernelApp>`, `MisePluginHost`, and `PlatformCapabilities` behind a
//! single UI-free controller shared by desktop (`mise-desktop`), mobile (`mise-mobile-ffi`),
//! CLI/MCP (`mise-cli`), and Apple `AppIntents` / `CloudKitSyncTransport` bridges.

mod bootstrap;
mod bridge;
mod controller;
mod l10n;
mod snapshot;
#[cfg(test)]
mod tests;

pub use bootstrap::{
    PersistentKernelHandle, PluginHostHandle, RuntimeBootstrapOptions, default_data_dir,
    open_demo_kernel, open_persistent_kernel, open_persistent_kernel_with_locales,
    resolve_data_dir,
};
pub use bridge::dispatch_bridge_json;
pub use controller::{CommandReceipt, MiseRuntime};
pub use l10n::{
    aisle_label, format_amount_compact, format_shopping_list_text_l10n,
    format_timer_notification_title, localize_native_ad_card, shopping_list_reminder_items_l10n,
};
pub use snapshot::RuntimeSnapshot;
