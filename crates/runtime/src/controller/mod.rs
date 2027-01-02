//! Unified headless `MiseRuntime` controller shared by Desktop, Mobile, CLI, and native bridges.

mod commands;
mod cooking;
mod export;
mod plugins;
pub use export::RecipeExport;

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use mise_core::{
    EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement, NoopPlatformBridge,
    PlatformCapabilities,
};
use mise_i18n::{AppLocale, I18nContext, LocalePreference, META_DEVICE_LOCALE, resolve_locale};
use serde_json::Value;

use crate::bootstrap::{
    PersistentKernelHandle, PluginHostHandle, RuntimeBootstrapOptions, default_data_dir,
    open_demo_kernel, open_persistent_kernel_with_locales,
};
use crate::bridge::sync::{SyncChannelState, SyncTracker};
use crate::snapshot::RuntimeSnapshot;

pub(super) const HUMAN_ACTOR_ID: &str = "local-cook";

/// Outcome returned by high-level `MiseRuntime` commands with a user-facing status message.
#[derive(Debug, Clone)]
pub struct CommandReceipt {
    pub applied: bool,
    pub message: Option<String>,
    pub output: Option<Value>,
}

impl CommandReceipt {
    pub(super) fn applied(message: impl Into<String>, output: Option<Value>) -> Self {
        Self {
            applied: true,
            message: Some(message.into()),
            output,
        }
    }

    pub(super) fn silent(output: Option<Value>) -> Self {
        Self {
            applied: true,
            message: None,
            output,
        }
    }

    pub(super) fn failed(message: impl Into<String>) -> Self {
        Self {
            applied: false,
            message: Some(message.into()),
            output: None,
        }
    }
}

/// Thread-safe, cloneable handle to Mise's single headless application runtime.
#[derive(Clone)]
pub struct MiseRuntime {
    demo: bool,
    timer_starts: Arc<Mutex<BTreeMap<mise_core::CookingTimerId, SystemTime>>>,
    pub(super) kernel: PersistentKernelHandle,
    pub(super) plugin_host: PluginHostHandle,
    pub(super) capabilities: Arc<Mutex<Box<dyn PlatformCapabilities>>>,
    pub(crate) sync_tracker: Arc<Mutex<SyncTracker>>,
}

impl fmt::Debug for MiseRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MiseRuntime(<SQLite AgentKernel + MisePluginHost + PlatformCapabilities>)")
    }
}

impl MiseRuntime {
    /// Opens a persistent local SQLite runtime in `data_dir`.
    pub fn open_persistent(
        data_dir: impl AsRef<Path>,
        options: RuntimeBootstrapOptions,
    ) -> Result<(Self, bool), MiseError> {
        Self::open_persistent_with_capabilities(
            data_dir,
            options,
            Box::new(NoopPlatformBridge::default()),
        )
    }

    /// Opens a persistent runtime with platform capabilities attached before initial
    /// locale negotiation and one-time `StarterPack` seeding.
    pub fn open_persistent_with_capabilities(
        data_dir: impl AsRef<Path>,
        options: RuntimeBootstrapOptions,
        capabilities: Box<dyn PlatformCapabilities>,
    ) -> Result<(Self, bool), MiseError> {
        let os_locales = capabilities.preferred_locales();
        let (kernel, plugin_host, seeded) =
            open_persistent_kernel_with_locales(data_dir.as_ref(), options, &os_locales)?;
        let runtime = Self::from_handles(Arc::new(Mutex::new(kernel)), plugin_host, capabilities);
        Ok((runtime, seeded))
    }

    /// Opens the persistent runtime at the platform default data directory (`MISE_DATA_DIR` aware).
    pub fn open_default_persistent() -> Result<(Self, bool), MiseError> {
        Self::open_persistent(default_data_dir(), RuntimeBootstrapOptions::default())
    }

    /// Creates an ephemeral in-memory runtime with built-in sample UI plugins.
    pub fn open_demo() -> Self {
        let (kernel, plugin_host) = open_demo_kernel();
        let mut rt =
            Self::from_handles(kernel, plugin_host, Box::new(NoopPlatformBridge::default()));
        rt.demo = true;
        rt
    }

    pub fn is_demo(&self) -> bool {
        self.demo
    }

    pub fn from_handles(
        kernel: PersistentKernelHandle,
        plugin_host: PluginHostHandle,
        capabilities: Box<dyn PlatformCapabilities>,
    ) -> Self {
        Self {
            demo: false,
            timer_starts: Default::default(),
            kernel,
            plugin_host,
            capabilities: Arc::new(Mutex::new(capabilities)),
            sync_tracker: Arc::new(Mutex::new(SyncTracker::default())),
        }
    }

    /// Replaces the injected OS capability adapter (e.g. Apple `MiseAppleCapabilities`).
    pub fn install_capabilities(&self, capabilities: Box<dyn PlatformCapabilities>) {
        if let Ok(mut slot) = self.capabilities.lock() {
            *slot = capabilities;
        }
    }

    pub fn kernel_handle(&self) -> PersistentKernelHandle {
        Arc::clone(&self.kernel)
    }

    pub fn plugin_host_handle(&self) -> PluginHostHandle {
        Arc::clone(&self.plugin_host)
    }

    /// Replaces the mounted [`ExtensionHostPort`] (e.g. injecting `MisePluginHost` at Layer 5).
    pub fn with_extension_host(mut self, plugin_host: PluginHostHandle) -> Self {
        self.plugin_host = plugin_host;
        self
    }

    /// Collects an up-to-date read projection from SQLite, active sessions/timers, and plugin slots.
    pub fn snapshot(&self) -> RuntimeSnapshot {
        let tier = self.entitlement_tier();
        let i18n = self.i18n_context();
        RuntimeSnapshot::collect(&self.kernel, &self.plugin_host, tier, &i18n, false)
    }

    /// UI projection without step bodies. Use recipe_detail before editing or cooking.
    pub fn library_snapshot(&self) -> RuntimeSnapshot {
        RuntimeSnapshot::collect(
            &self.kernel,
            &self.plugin_host,
            self.entitlement_tier(),
            &self.i18n_context(),
            true,
        )
    }

    pub fn recipe_detail(
        &self,
        id: mise_core::RecipeId,
    ) -> Result<Option<mise_core::Recipe>, MiseError> {
        self.kernel
            .lock()
            .map_err(|e| MiseError::Storage(e.to_string()))?
            .app()
            .store()
            .get_recipe(id)
    }

    /// Loads original text only for the selected dish, never for the entire library.
    pub fn inbox_source(&self, recipe: mise_core::RecipeId) -> Option<String> {
        let kernel = self.kernel.lock().ok()?;
        let store = kernel.app().store();
        let id = store
            .get_app_meta(&format!("inbox-source/{recipe}"))
            .ok()??;
        let item = store
            .get_inbox_item(mise_core::RecipeInboxItemId::parse(&id).ok()?)
            .ok()??;
        Some(crate::snapshot::source_text(item))
    }

    pub fn entitlement_tier(&self) -> EntitlementTier {
        self.capabilities
            .lock()
            .map(|c| c.entitlement_tier())
            .unwrap_or_default()
    }

    pub fn set_entitlement_tier(&self, tier: EntitlementTier) {
        if let Ok(mut cap) = self.capabilities.lock() {
            cap.set_entitlement_tier(tier);
        }
    }

    pub fn set_screen_keep_awake(&self, enabled: bool) {
        if let Ok(mut cap) = self.capabilities.lock() {
            cap.set_screen_keep_awake(enabled);
        }
    }

    pub fn trigger_haptic(&self, style: &str) {
        if let Ok(mut cap) = self.capabilities.lock() {
            cap.trigger_haptic(style);
        }
    }

    pub fn request_pairing(&self) -> bool {
        if !crate::pairing::enabled() {
            return false;
        }
        let started = self
            .capabilities
            .lock()
            .is_ok_and(|mut cap| cap.request_pairing());
        if started {
            self.record_qr_sync_state(SyncChannelState::Waiting, None);
        } else {
            self.record_qr_sync_state(
                SyncChannelState::Failed,
                Some("LAN QR pairing unavailable".into()),
            );
        }
        started
    }

    pub fn request_pro_purchase(&self, product_id: &str) {
        if !self.demo {
            return;
        }
        if let Ok(mut cap) = self.capabilities.lock() {
            cap.request_pro_purchase(product_id);
        }
    }

    pub fn request_restore_purchases(&self) {
        if !self.demo {
            return;
        }
        if let Ok(mut cap) = self.capabilities.lock() {
            cap.request_restore_purchases();
        }
    }

    pub fn request_media_picker(&self, accept: &str) {
        if let Ok(mut cap) = self.capabilities.lock() {
            cap.request_media_picker(accept);
        }
    }

    pub fn fetch_native_ad(&self, placement: NativeAdPlacement) -> Option<NativeAdCard> {
        if !self.demo {
            return None;
        }
        let i18n = self.i18n_context();
        let card = self
            .capabilities
            .lock()
            .ok()
            .and_then(|cap| cap.fetch_native_ad(placement))?;
        Some(crate::l10n::localize_native_ad_card(card, &i18n))
    }

    /// Returns ordered OS preferred BCP-47 locale tags reported by the active platform bridge.
    pub fn preferred_locales(&self) -> Vec<String> {
        self.capabilities
            .lock()
            .map(|cap| cap.preferred_locales())
            .unwrap_or_default()
    }

    /// Reads the device-local language preference from SQLite `app_meta["device_locale"]`.
    /// Never reads from or writes to `KitchenProfile` or `sync_outbox`.
    pub fn locale_preference(&self) -> LocalePreference {
        self.kernel
            .lock()
            .ok()
            .and_then(|k| {
                k.app()
                    .store()
                    .get_app_meta(META_DEVICE_LOCALE)
                    .ok()
                    .flatten()
            })
            .map_or(LocalePreference::System, |raw| {
                LocalePreference::from_meta_value(&raw)
            })
    }

    /// Persists the device-local language preference in `app_meta["device_locale"]`.
    /// Returns the newly resolved [`AppLocale`].
    pub fn set_locale_preference(&self, pref: LocalePreference) -> Result<AppLocale, MiseError> {
        if let Ok(kernel) = self.kernel.lock() {
            kernel
                .app()
                .store()
                .set_app_meta(META_DEVICE_LOCALE, pref.as_meta_value())?;
        } else {
            return Err(MiseError::Storage("kernel lock poisoned".into()));
        }
        Ok(self.resolved_locale())
    }

    /// Resolves the effective locale: manual `app_meta["device_locale"]` -> OS preferred -> `en-US`.
    pub fn resolved_locale(&self) -> AppLocale {
        let pref = self.locale_preference();
        let os_locales = self.preferred_locales();
        resolve_locale(pref, &os_locales)
    }

    /// Builds an [`I18nContext`] for the currently resolved device locale.
    pub fn i18n_context(&self) -> I18nContext {
        I18nContext::new(self.resolved_locale())
    }

    /// Dispatches a typed `mise.*` action through `AgentKernel<MiseKernelApp>` as the local human.
    pub fn dispatch_human(&self, action: &str, params: Value) -> Result<DispatchOutcome, String> {
        let mut kernel = self
            .kernel
            .lock()
            .map_err(|_| "kernel lock poisoned".to_string())?;
        let resume = action == "mise.control_timer"
            && params["command"] == "resume"
            && params["timer_id"]
                .as_str()
                .and_then(|id| mise_core::CookingTimerId::parse(id).ok())
                .and_then(|id| kernel.app().timers().get(&id))
                .is_some_and(|timer| timer.status == mise_core::TimerStatus::Paused);
        let outcome = kernel
            .dispatch(ActionRequest::new(
                Actor::human(HUMAN_ACTOR_ID),
                action,
                params,
            ))
            .map_err(|e| e.to_string())?;
        if let DispatchOutcome::Applied(result) = &outcome
            && matches!(
                action,
                "mise.start_timer"
                    | "mise.control_timer"
                    | "mise.finish_cook_session"
                    | "mise.tick_timers"
            )
            && let Ok(mut starts) = self.timer_starts.lock()
        {
            let timers = kernel.app().timers();
            starts.retain(|id, _| {
                action != "mise.tick_timers"
                    && timers
                        .get(id)
                        .is_some_and(mise_core::CookingTimer::is_running)
            });
            if (action == "mise.start_timer" || resume)
                && let Ok(id) = serde_json::from_value(result.output["timer"]["id"].clone())
                && timers
                    .get(&id)
                    .is_some_and(mise_core::CookingTimer::is_running)
            {
                starts.insert(id, SystemTime::now());
            }
        }
        Ok(outcome)
    }
}

#[cfg(test)]
mod cooking_tests;
