//! `RecipeInbox` multi-source capture and pluggable `AiProvider` seam (ADR-0003 & ADR-0008).

use serde::{Deserialize, Serialize};

use crate::{
    CookStep, IngredientLine, KitchenProfile, MealSlot, MiseError, NutritionProfile, Recipe,
    RecipeDraftId, RecipeId, RecipeInboxItemId, RecipeOrigin,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InboxSourceKind {
    TextPaste,
    ShareSheet,
    PublicUrl,
    PhotoOcr,
}

impl InboxSourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TextPaste => "text_paste",
            Self::ShareSheet => "share_sheet",
            Self::PublicUrl => "public_url",
            Self::PhotoOcr => "photo_ocr",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, MiseError> {
        match raw {
            "text_paste" => Ok(Self::TextPaste),
            "share_sheet" => Ok(Self::ShareSheet),
            "public_url" => Ok(Self::PublicUrl),
            "photo_ocr" => Ok(Self::PhotoOcr),
            other => Err(MiseError::InvalidInput(format!(
                "unknown inbox source kind `{other}`"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum InboxStatus {
    Pending,
    SourceSaved { draft_id: RecipeDraftId },
    Parsed { draft_id: RecipeDraftId },
    Failed { reason: String },
}

impl InboxStatus {
    pub fn draft_id(&self) -> Option<RecipeDraftId> {
        match self {
            Self::Parsed { draft_id } | Self::SourceSaved { draft_id } => Some(*draft_id),
            Self::Failed { .. } | Self::Pending => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeInboxItem {
    pub id: RecipeInboxItemId,
    pub source_kind: InboxSourceKind,
    pub raw_payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    pub status: InboxStatus,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// Non-secret user configuration describing the selected AI backend.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AiProviderConfig {
    #[default]
    HostedPro,
    ByokOpenAiCompatible {
        base_url: String,
        model: String,
    },
    LocalOllama {
        base_url: String,
        model: String,
    },
    AppleFoundationModels,
}

/// Pluggable external AI boundary. Every write proposal produced by an `AiProvider`
/// must still pass through `MiseKernelApp`'s `RecipeDraft` / `Approval` guardrail.
pub trait AiProvider: Send {
    fn provider_name(&self) -> &str;

    fn extract_recipe_from_text(
        &mut self,
        raw_text: &str,
        profile: &KitchenProfile,
        now_ms: i64,
    ) -> Result<Recipe, MiseError>;

    fn adapt_recipe(
        &mut self,
        recipe: &Recipe,
        instruction: &str,
        profile: &KitchenProfile,
        now_ms: i64,
    ) -> Result<Recipe, MiseError>;

    fn estimate_nutrition(&mut self, recipe: &Recipe) -> Result<NutritionProfile, MiseError>;

    fn propose_weekly_plan(
        &mut self,
        recipes: &[Recipe],
        profile: &KitchenProfile,
        start_date: &str,
        days: u8,
    ) -> Result<Vec<(String, MealSlot, RecipeId)>, MiseError>;
}

/// Extracts a Schema.org `Recipe` JSON-LD payload directly from raw JSON or HTML `<script>` blocks
/// at zero AI token cost, including `@graph` and top-level JSON-LD arrays.
pub fn extract_json_ld_recipe_from_html(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if (trimmed.starts_with('{') || trimmed.starts_with('['))
        && let Some(recipe_json) = find_recipe_node_in_json_ld(trimmed)
    {
        return Some(recipe_json);
    }
    let lower = input.to_ascii_lowercase();
    let mut search_from = 0usize;
    while let Some(rel_start) = lower[search_from..].find("application/ld+json") {
        let tag_pos = search_from + rel_start;
        let Some(open_end) = input[tag_pos..].find('>') else {
            break;
        };
        let body_start = tag_pos + open_end + 1;
        let Some(close_rel) = lower[body_start..].find("</script>") else {
            break;
        };
        let body = input[body_start..body_start + close_rel].trim();
        if let Some(recipe_json) = find_recipe_node_in_json_ld(body) {
            return Some(recipe_json);
        }
        search_from = body_start + close_rel + 9;
    }
    None
}

fn find_recipe_node_in_json_ld(body: &str) -> Option<String> {
    if !body.contains("\"@type\"") || !body.contains("Recipe") {
        return None;
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(body) else {
        return None;
    };
    let context = val.get("@context").cloned();
    let node = locate_recipe_object(&val)?;
    let mut obj = node.as_object()?.clone();
    if !obj.contains_key("@context") {
        obj.insert(
            "@context".into(),
            context.unwrap_or_else(|| serde_json::Value::String("https://schema.org".into())),
        );
    }
    // Normalize `"@type": ["Recipe"]` to `"@type": "Recipe"` for strict Draft 2020-12 contract check.
    obj.insert("@type".into(), serde_json::Value::String("Recipe".into()));
    serde_json::to_string(&serde_json::Value::Object(obj)).ok()
}

fn locate_recipe_object(val: &serde_json::Value) -> Option<&serde_json::Value> {
    match val {
        serde_json::Value::Object(map) => {
            let is_recipe = match map.get("@type") {
                Some(serde_json::Value::String(s)) => s == "Recipe",
                Some(serde_json::Value::Array(arr)) => {
                    arr.iter().any(|v| v.as_str() == Some("Recipe"))
                }
                _ => false,
            };
            if is_recipe {
                return Some(val);
            }
            if let Some(graph) = map.get("@graph") {
                return locate_recipe_object(graph);
            }
            None
        }
        serde_json::Value::Array(arr) => arr.iter().find_map(locate_recipe_object),
        _ => None,
    }
}

/// Deterministic offline `AiProvider` test double supporting quota and failure simulation.
#[derive(Debug, Clone, Default)]
pub struct DeterministicMockAiProvider {
    pub remaining_calls: Option<u32>,
    pub fail_with: Option<String>,
}

impl DeterministicMockAiProvider {
    pub fn with_quota(calls: u32) -> Self {
        Self {
            remaining_calls: Some(calls),
            fail_with: None,
        }
    }

    pub fn failing(reason: impl Into<String>) -> Self {
        Self {
            remaining_calls: None,
            fail_with: Some(reason.into()),
        }
    }

    fn consume_call(&mut self) -> Result<(), MiseError> {
        if let Some(reason) = &self.fail_with {
            return Err(MiseError::InvalidInput(reason.clone()));
        }
        if let Some(left) = self.remaining_calls.as_mut() {
            if *left == 0 {
                return Err(MiseError::PermissionDenied(
                    "AI free quota exhausted; upgrade to Mise Pro or configure BYOK".into(),
                ));
            }
            *left -= 1;
        }
        Ok(())
    }
}

impl AiProvider for DeterministicMockAiProvider {
    fn provider_name(&self) -> &str {
        "mock-ai"
    }

    fn extract_recipe_from_text(
        &mut self,
        raw_text: &str,
        profile: &KitchenProfile,
        now_ms: i64,
    ) -> Result<Recipe, MiseError> {
        self.consume_call()?;
        let mut lines = raw_text.lines().map(str::trim).filter(|l| !l.is_empty());
        let title = lines
            .next()
            .ok_or_else(|| MiseError::InvalidInput("empty recipe text".into()))?;
        let mut recipe = Recipe::new(title, profile.default_servings(), now_ms)?;
        recipe.origin = RecipeOrigin::AiGenerated {
            provider: "mock-ai".into(),
        };
        let mut pos = 1024.0;
        for line in lines {
            if line.starts_with('-') || line.starts_with('•') {
                let cleaned = line.trim_start_matches(['-', '•', ' ']);
                if !cleaned.is_empty() {
                    recipe
                        .ingredients
                        .push(IngredientLine::new(cleaned, pos)?.with_note("适量"));
                    pos += 1024.0;
                }
            } else {
                recipe.steps.push(CookStep::new(line, pos)?);
                pos += 1024.0;
            }
        }
        Ok(recipe)
    }

    fn adapt_recipe(
        &mut self,
        recipe: &Recipe,
        instruction: &str,
        profile: &KitchenProfile,
        now_ms: i64,
    ) -> Result<Recipe, MiseError> {
        self.consume_call()?;
        let mut adapted = recipe.clone();
        adapted.title = format!("{}（{}）", recipe.title, instruction.trim());
        adapted.base_servings = profile.default_servings();
        adapted.subtitle = Some(format!(
            "已按厨房画像（{}）与需求适配",
            if profile.dietary_tags.is_empty() {
                "家常均衡".to_string()
            } else {
                profile.dietary_tags.join(" / ")
            }
        ));
        adapted.updated_at_ms = now_ms;
        Ok(adapted)
    }

    fn estimate_nutrition(&mut self, recipe: &Recipe) -> Result<NutritionProfile, MiseError> {
        self.consume_call()?;
        let count = recipe.ingredients.len().max(1) as f64;
        Ok(NutritionProfile {
            serving_size: Some("1 份".into()),
            calories_kcal: Some((count * 120.0).round()),
            protein_g: Some((count * 8.0).round()),
            fat_g: Some((count * 5.0).round()),
            carbohydrate_g: Some((count * 12.0).round()),
            sodium_mg: Some((count * 180.0).round()),
        })
    }

    fn propose_weekly_plan(
        &mut self,
        recipes: &[Recipe],
        profile: &KitchenProfile,
        start_date: &str,
        days: u8,
    ) -> Result<Vec<(String, MealSlot, RecipeId)>, MiseError> {
        self.consume_call()?;
        crate::validate_iso_date(start_date)?;
        if recipes.is_empty() || days == 0 {
            return Ok(Vec::new());
        }
        let mut ranked: Vec<&Recipe> = recipes.iter().collect();
        ranked.sort_by(|a, b| {
            let sa = profile.recommendation_score(&a.title, a.subtitle.as_deref());
            let sb = profile.recommendation_score(&b.title, b.subtitle.as_deref());
            sb.cmp(&sa)
        });
        let year: i32 = start_date[0..4].parse().unwrap_or(2026);
        let month: u32 = start_date[5..7].parse().unwrap_or(1);
        let day: u32 = start_date[8..10].parse().unwrap_or(1);
        let mut plan = Vec::new();
        for offset in 0..u32::from(days.min(7)) {
            let recipe = ranked[(offset as usize) % ranked.len()];
            let d = (day + offset).min(28);
            plan.push((
                format!("{year:04}-{month:02}-{d:02}"),
                MealSlot::Dinner,
                recipe.id,
            ));
        }
        Ok(plan)
    }
}
