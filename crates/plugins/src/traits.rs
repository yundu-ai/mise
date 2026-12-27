//! Trait contracts for `mise.importer`, `mise.transformer`, and `mise.tool` plugin handlers.

use std::path::Path;

use ironside_core::agent::{ActionError, Actor};
use ironside_plugins::api::PluginHostBridge;
use mise_core::{MiseError, Recipe, RecipeId};
use serde_json::Value;

/// Validated output produced by a `mise.importer` plugin.
#[derive(Debug, Clone)]
pub enum ImporterOutput {
    /// One or more Schema.org `Recipe` JSON-LD documents (each validated against Draft 2020-12).
    SchemaOrgDocuments(Vec<Value>),
    /// A complete `.mise` v2 `RecipeBundle` ZIP archive (validated before import).
    MiseBundleBytes(Vec<u8>),
}

/// Converts an external directory or file source into validated Schema.org JSON-LD or `.mise` v2.
pub trait ImporterHandler: Send + Sync {
    fn importer_id(&self) -> &str;
    fn run_import(&self, source_path: &Path, options: &Value) -> Result<ImporterOutput, MiseError>;
}

/// Proposed recipe mutation produced by a `mise.transformer` plugin (always routed to `RecipeDraft`).
#[derive(Debug, Clone)]
pub struct TransformerProposal {
    pub target_recipe_id: Option<RecipeId>,
    pub proposed_recipe: Recipe,
    pub rationale: String,
}

/// Reads an existing `Recipe` and proposes controlled changes routed through `RecipeDraft` approval.
pub trait TransformerHandler: Send + Sync {
    fn transformer_id(&self) -> &str;
    fn transform(&self, recipe: &Recipe, params: &Value) -> Result<TransformerProposal, MiseError>;
}

/// Capability-gated tool handler interacting with the kernel via [`PluginHostBridge`].
pub trait ToolHandler: Send + Sync {
    fn tool_name(&self) -> &str;
    fn execute(
        &self,
        params: &Value,
        actor: &Actor,
        bridge: &mut dyn PluginHostBridge,
    ) -> Result<Value, ActionError>;
}
