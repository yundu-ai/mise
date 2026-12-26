//! Headless, UI-free Ironside `KernelApp` for Mise.

mod actions;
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
    CollectionId, CookSession, CookSessionId, CookingTimer, CookingTimerId, MiseError, RecipeDraft,
    RecipeDraftId,
};
use mise_store::{MiseStore, RecipeQuery};
use serde_json::Value;

/// Default governance policy for Mise (ADR-0003):
/// - Human and system actors are allowed by default.
/// - Agents may read recipes and stage `RecipeDraft`s (`mise.propose_draft`),
///   but direct mutations on live recipes are denied (default-deny) or require human approval.
pub fn mise_default_kernel_config() -> KernelConfig {
    let agent = ActorSelector::Kind {
        kind: ActorKind::Agent,
    };
    let policy = CapabilityPolicy::human_and_system_default()
        .with_rule(
            CapabilityRule::allow(agent.clone())
                .with_action_pattern("mise.*")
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
        );
    KernelConfig::default().with_policy(policy)
}

/// Headless deterministic `KernelApp` backed by local SQLite (`MiseStore`).
pub struct MiseKernelApp {
    pub(crate) store: MiseStore,
    clock_ms: i64,
    pub(crate) active_search_text: Option<String>,
    pub(crate) active_collection_filter: Option<CollectionId>,
    pub(crate) sessions: BTreeMap<CookSessionId, CookSession>,
    pub(crate) active_session_id: Option<CookSessionId>,
    pub(crate) timers: BTreeMap<CookingTimerId, CookingTimer>,
    pub(crate) drafts: BTreeMap<RecipeDraftId, RecipeDraft>,
}

impl MiseKernelApp {
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, MiseError> {
        Ok(Self::from_store(MiseStore::open(db_path)?))
    }

    pub fn open_in_memory() -> Result<Self, MiseError> {
        Ok(Self::from_store(MiseStore::open_in_memory()?))
    }

    fn from_store(store: MiseStore) -> Self {
        Self {
            store,
            clock_ms: 1_700_000_000_000,
            active_search_text: None,
            active_collection_filter: None,
            sessions: BTreeMap::new(),
            active_session_id: None,
            timers: BTreeMap::new(),
            drafts: BTreeMap::new(),
        }
    }

    pub fn store(&self) -> &MiseStore {
        &self.store
    }

    pub fn sessions(&self) -> &BTreeMap<CookSessionId, CookSession> {
        &self.sessions
    }

    pub fn timers(&self) -> &BTreeMap<CookingTimerId, CookingTimer> {
        &self.timers
    }

    pub fn drafts(&self) -> &BTreeMap<RecipeDraftId, RecipeDraft> {
        &self.drafts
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
