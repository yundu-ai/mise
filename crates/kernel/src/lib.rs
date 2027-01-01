//! Headless, UI-free Ironside `KernelApp` for Mise.

mod actions;
pub use actions::{CLOUD_ACCOUNT, CLOUD_TIME, LAST_QR};
mod recovery;
mod semantic;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::Path;

use ironside_core::agent::{
    ActionDescriptor, ActionError, ActionRequest, ActionRisk, ActorKind, ActorSelector,
    CapabilityPolicy, CapabilityRule,
};
use ironside_core::semantic::{SemanticTree, SemanticTreeError};
use ironside_kernel::{KernelApp, KernelAppMetadata, KernelConfig};
use mise_core::{
    AiProvider, CollectionId, CookSession, CookSessionId, CookingTimer, CookingTimerId, HlcClock,
    KitchenProfile, MiseError, RecipeDraft, RecipeDraftId,
};
use mise_store::{MediaStore, MiseStore, RecipeQuery, StarterPackSeedReport};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tempfile::TempDir;

/// Lightweight summary of a loaded plugin exposed through `mise.list_plugins`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginSummaryView {
    pub plugin_id: String,
    pub name: String,
    pub version: String,
    pub runtime: String,
    pub state: String,
    pub extension_points: Vec<String>,
    pub granted_capabilities: Vec<String>,
}

/// Optional host-supplied bridge enabling `mise.list_plugins` and `mise.invoke_plugin_tool`
/// without creating cyclic crate dependencies (`mise-kernel` stays strictly below `mise-plugins`).
pub trait PluginActionBridge: Send {
    fn list_plugins(&self) -> Vec<PluginSummaryView>;
    fn invoke_tool(
        &mut self,
        plugin_id: &str,
        tool_name: &str,
        params: &Value,
    ) -> Result<Value, ActionError>;
}

/// Default governance policy for Mise (ADR-0003 & ADR-0007):
/// - Human and system actors are allowed by default.
/// - Agents may execute read-only `mise.*` actions and stage `RecipeDraft`s (`mise.propose_draft`),
///   `mise.accept_draft` requires human approval, and direct mutations on live recipes are denied.
pub fn mise_default_kernel_config() -> KernelConfig {
    let agent = ActorSelector::Kind {
        kind: ActorKind::Agent,
    };
    let plugin = ActorSelector::Kind {
        kind: ActorKind::Plugin,
    };
    let policy = CapabilityPolicy::human_and_system_default()
        .with_rule(
            CapabilityRule::allow(agent.clone())
                .with_action_pattern("mise.*")
                .with_max_risk(ActionRisk::Read),
        )
        .with_rule(
            CapabilityRule::allow(agent.clone())
                .with_action_pattern("semantic.observe")
                .with_max_risk(ActionRisk::Read),
        )
        .with_rule(
            CapabilityRule::allow(agent.clone())
                .with_action_pattern("semantic.subscribe")
                .with_max_risk(ActionRisk::Read),
        )
        .with_rule(
            CapabilityRule::allow(agent.clone())
                .with_action_pattern("mise.propose_draft")
                .with_max_risk(ActionRisk::Write),
        )
        .with_rule(
            CapabilityRule::require_approval(agent)
                .with_action_pattern("mise.accept_draft")
                .with_max_risk(ActionRisk::Write),
        )
        .with_rule(
            CapabilityRule::allow(plugin.clone())
                .with_action_pattern("mise.*")
                .with_max_risk(ActionRisk::Read),
        )
        .with_rule(
            CapabilityRule::allow(plugin.clone())
                .with_action_pattern("mise.propose_draft")
                .with_max_risk(ActionRisk::Write),
        )
        .with_rule(
            CapabilityRule::require_approval(plugin)
                .with_action_pattern("mise.accept_draft")
                .with_max_risk(ActionRisk::Write),
        );
    KernelConfig::default().with_policy(policy)
}

/// Headless deterministic `KernelApp` backed by local SQLite (`MiseStore`) and `MediaStore`.
pub struct MiseKernelApp {
    pub(crate) store: MiseStore,
    pub(crate) media: MediaStore,
    _ephemeral_media_dir: Option<TempDir>,
    pub(crate) plugin_bridge: Option<Box<dyn PluginActionBridge>>,
    pub(crate) ai_provider: Option<Box<dyn AiProvider>>,
    pub(crate) hlc_clock: HlcClock,
    qr_listener: Option<mise_store::LanQrSyncHost>,
    clock_ms: i64,
    data_version: std::cell::Cell<i64>,
    pub(crate) active_search_text: Option<String>,
    pub(crate) active_collection_filter: Option<CollectionId>,
    cooking_checkpoint: Option<String>,
    pub(crate) sessions: BTreeMap<CookSessionId, CookSession>,
    pub(crate) active_session_id: Option<CookSessionId>,
    pub(crate) timers: BTreeMap<CookingTimerId, CookingTimer>,
    pub(crate) drafts: BTreeMap<RecipeDraftId, RecipeDraft>,
}

impl MiseKernelApp {
    /// Opens a persistent SQLite database at `db_path` and a sibling `media/` directory.
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, MiseError> {
        let db_path = db_path.as_ref();
        let media_dir = db_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .join("media");
        Self::open_with_media(db_path, media_dir)
    }

    /// Opens a persistent SQLite database at `db_path` paired with an explicit `media_dir`.
    pub fn open_with_media(
        db_path: impl AsRef<Path>,
        media_dir: impl AsRef<Path>,
    ) -> Result<Self, MiseError> {
        let store = MiseStore::open(db_path)?;
        let media = MediaStore::open(media_dir)?;
        let mut app = Self::from_parts(store, media, None);
        app.clock_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        app.data_version.set(app.store.data_version()?);
        app.hlc_clock = app.store.restore_clock(app.clock_ms)?;
        app.store.backfill_shopping_range(app.hlc_clock.node_id())?;
        app.restore_inbox_drafts()?;
        app.restore_cooking(app.clock_ms)?;
        Ok(app)
    }

    /// Opens an ephemeral in-memory SQLite store paired with a scoped temporary media directory.
    pub fn open_in_memory() -> Result<Self, MiseError> {
        let store = MiseStore::open_in_memory()?;
        let tmp = TempDir::new().map_err(|e| MiseError::Storage(e.to_string()))?;
        let media = MediaStore::open(tmp.path().join("media"))?;
        Ok(Self::from_parts(store, media, Some(tmp)))
    }

    fn from_parts(
        store: MiseStore,
        media: MediaStore,
        _ephemeral_media_dir: Option<TempDir>,
    ) -> Self {
        Self {
            store,
            media,
            _ephemeral_media_dir,
            plugin_bridge: None,
            ai_provider: None,
            hlc_clock: HlcClock::new("local"),
            qr_listener: None,
            data_version: std::cell::Cell::new(0),
            clock_ms: 1_700_000_000_000,
            active_search_text: None,
            active_collection_filter: None,
            cooking_checkpoint: None,
            sessions: BTreeMap::new(),
            active_session_id: None,
            timers: BTreeMap::new(),
            drafts: BTreeMap::new(),
        }
    }

    pub fn with_plugin_bridge(mut self, bridge: Box<dyn PluginActionBridge>) -> Self {
        self.plugin_bridge = Some(bridge);
        self
    }

    pub fn set_plugin_bridge(&mut self, bridge: Option<Box<dyn PluginActionBridge>>) {
        self.plugin_bridge = bridge;
    }

    pub fn with_ai_provider(mut self, provider: Box<dyn AiProvider>) -> Self {
        self.ai_provider = Some(provider);
        self
    }

    pub fn set_ai_provider(&mut self, provider: Option<Box<dyn AiProvider>>) {
        self.ai_provider = provider;
    }

    /// Seeds the copyright-original built-in `StarterPack` once if the store is uninitialized.
    pub fn seed_starter_pack_if_needed(&mut self) -> Result<StarterPackSeedReport, MiseError> {
        self.seed_starter_pack_if_needed_for("zh-CN")
    }

    /// Seeds the copyright-original built-in `StarterPack` once for the given BCP-47 locale tag.
    pub fn seed_starter_pack_if_needed_for(
        &mut self,
        locale_tag: &str,
    ) -> Result<StarterPackSeedReport, MiseError> {
        let now = self.next_timestamp_ms();
        let locale = mise_store::parse_starter_pack_locale(Some(locale_tag));
        let report =
            mise_store::seed_starter_pack_if_needed_for(&self.store, &self.media, locale, now)?;
        if let Some(ref imp) = report.import_report {
            for draft in &imp.conflict_drafts {
                self.drafts.insert(draft.id, draft.clone());
            }
        }
        Ok(report)
    }

    pub fn store(&self) -> &MiseStore {
        &self.store
    }

    pub fn media(&self) -> &MediaStore {
        &self.media
    }

    pub fn sessions(&self) -> &BTreeMap<CookSessionId, CookSession> {
        &self.sessions
    }

    pub fn timers(&self) -> &BTreeMap<CookingTimerId, CookingTimer> {
        &self.timers
    }

    pub fn restore_inbox_drafts(&mut self) -> Result<(), MiseError> {
        for item in self.store.list_inbox_items()? {
            if let Some(draft_id) = item.status.draft_id() {
                if let Some(data) = self
                    .store
                    .get_app_meta(&format!("draft/{draft_id}"))?
                    .filter(|s| !s.is_empty())
                {
                    let draft: RecipeDraft = serde_json::from_str(&data)
                        .map_err(|e| MiseError::Storage(e.to_string()))?;
                    self.drafts.insert(draft_id, draft);
                }
            }
        }
        Ok(())
    }

    pub fn drafts(&self) -> &BTreeMap<RecipeDraftId, RecipeDraft> {
        &self.drafts
    }

    /// Returns the persisted `KitchenProfile` or default uncompleted C1 profile.
    pub fn kitchen_profile(&self) -> KitchenProfile {
        self.store
            .get_kitchen_profile_or_default()
            .unwrap_or_default()
    }

    /// SQLite data_version only changes on *other* connections. A cloud pull uses this one.
    pub fn observe_remote_commit(&self) {
        self.data_version.set(-1);
    }

    pub(crate) fn next_timestamp_ms(&mut self) -> i64 {
        self.clock_ms += 1;
        self.clock_ms
    }

    pub(crate) fn advance_clock_ms(&mut self, elapsed_ms: i64) -> i64 {
        self.clock_ms = self.clock_ms.saturating_add(elapsed_ms);
        self.clock_ms
    }

    pub(crate) fn active_query(&self) -> RecipeQuery {
        RecipeQuery {
            text: self.active_search_text.clone(),
            collection_id: self.active_collection_filter,
        }
    }
}

impl KernelApp for MiseKernelApp {
    fn metadata(&self) -> KernelAppMetadata {
        KernelAppMetadata::new("mise.app", "Mise", env!("CARGO_PKG_VERSION"))
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        actions::descriptors()
    }

    fn execute(&mut self, request: &ActionRequest) -> Result<Value, ActionError> {
        if self._ephemeral_media_dir.is_none() && request.action != "mise.tick_timers" {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            // LAN transfer commits on another connection. Observe its timestamps before editing.
            let version = self.store.data_version().map_err(map_err)?;
            if version != self.data_version.get() {
                self.hlc_clock = self.store.restore_clock(now).map_err(map_err)?;
                self.restore_cooking(now).map_err(map_err)?;
                self.data_version.set(version);
            }
            self.hlc_clock.tick(now);
        }
        actions::dispatch(self, request)
    }

    fn project_semantic_tree(&self) -> Result<SemanticTree, SemanticTreeError> {
        semantic::build_tree(self)
    }
}

pub(crate) fn map_err(err: MiseError) -> ActionError {
    match err {
        MiseError::InvalidInput(reason) => ActionError::InvalidParams { reason },
        MiseError::NotFound(reason) => ActionError::ExecutionFailed { reason },
        MiseError::Conflict(reason) => ActionError::ExecutionFailed { reason },
        MiseError::PermissionDenied(reason) => ActionError::ExecutionFailed { reason },
        MiseError::Storage(reason) => ActionError::StorageFailed { reason },
    }
}
