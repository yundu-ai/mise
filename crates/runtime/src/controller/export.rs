//! Export a single saved recipe through the host's file or share sheet.
use super::MiseRuntime;
use ironside_core::agent::DispatchOutcome;
use mise_core::RecipeId;
use serde_json::json;

#[derive(Clone, Copy, Debug)]
pub enum RecipeExport {
    Bundle,
    Markdown,
    Contract,
}

impl MiseRuntime {
    /// True means the host accepted the request. Completion arrives as a platform event.
    pub fn export_recipe(&self, id: RecipeId, format: RecipeExport) -> bool {
        let (action, params) = match format {
            RecipeExport::Bundle => ("mise.export_recipe_bundle", json!({"recipe_ids":[id]})),
            RecipeExport::Markdown => ("mise.export_recipe_markdown", json!({"recipe_id":id})),
            RecipeExport::Contract => ("mise.export_schema_org", json!({"recipe_id":id})),
        };
        let Ok(DispatchOutcome::Applied(result)) = self.dispatch_human(action, params) else {
            return false;
        };
        let output = result.output;
        let document;
        let (ext, data) = match format {
            RecipeExport::Bundle => ("mise", output["bundle_base64"].as_str()),
            RecipeExport::Markdown => ("md", output["markdown"].as_str()),
            RecipeExport::Contract => {
                if !output["document"].is_object() {
                    return false;
                }
                document = output["document"].to_string();
                ("jsonld", Some(document.as_str()))
            }
        };
        let Some(data) = data.filter(|s| !s.is_empty()) else {
            return false;
        };
        self.capabilities
            .lock()
            .is_ok_and(|mut cap| cap.export_recipe(ext, data))
    }
}
