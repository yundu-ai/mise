//! Headless cross-platform application runtime for Mise.
//!
//! Assembles `AgentKernel<MiseKernelApp>`, `MisePluginHost`, and `PlatformCapabilities` behind a
//! single UI-free controller shared by desktop (`mise-desktop`), mobile (`mise-mobile-ffi`),
//! CLI/MCP (`mise-cli`), and Apple `AppIntents` / `CloudKitSyncTransport` bridges.

mod bootstrap;
#[cfg(test)]
mod bootstrap_tests;

/// Local calendar arithmetic keeps dinner dates stable across daylight saving transitions.
pub fn local_day(offset: i32) -> String {
    calendar_day(chrono::Local::now(), offset)
}

fn calendar_day<T: chrono::TimeZone>(now: chrono::DateTime<T>, offset: i32) -> String {
    (now.date_naive() + chrono::Duration::days(i64::from(offset))).to_string()
}

pub fn dinners_on<'a>(
    entries: &'a [mise_core::MealPlanEntry],
    date: &'a str,
) -> impl Iterator<Item = &'a mise_core::MealPlanEntry> {
    entries
        .iter()
        .filter(move |e| e.slot == mise_core::MealSlot::Dinner && e.date == date)
}
mod bridge;
mod controller;
mod l10n;
pub mod pairing;
#[cfg(test)]
mod pairing_tests;
mod snapshot;
#[cfg(test)]
mod tests;

pub use bootstrap::{
    PersistentKernelHandle, PluginHostHandle, RuntimeBootstrapOptions, default_data_dir,
    open_demo_kernel, open_persistent_kernel, open_persistent_kernel_with_locales,
    resolve_data_dir,
};
pub use bridge::{SyncChannelState, SyncChannelStatus, SyncObservability, dispatch_bridge_json};
pub use controller::{CommandReceipt, MiseRuntime, RecipeExport};
pub use l10n::{
    aisle_label, format_amount_compact, format_ingredient_amount, format_shopping_list_text_l10n,
    format_timer_notification_title, localize_native_ad_card, shopping_list_reminder_items_l10n,
};
pub use snapshot::RuntimeSnapshot;
