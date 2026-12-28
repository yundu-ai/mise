//! Built-in official reference plugins for UI slots, tools, and draft-guarded recipe transformation.

use std::sync::Arc;

use ironside_core::agent::{ActionError, ActionRequest, ActionRisk, Actor, DispatchOutcome};
use ironside_core::semantic::{NativeIslandData, SemanticKey};
use ironside_kernel::AgentKernel;
use ironside_plugins::api::{HostServices, PluginHostBridge, PluginId, PluginLifecycle};
use ironside_plugins::manifest::{Contribution, PluginInfo, PluginManifest, RuntimeType};
use mise_core::{MiseError, Recipe};
use mise_i18n::I18nContext;
use mise_kernel::MiseKernelApp;
use serde_json::{Value, json};

use crate::host::MisePluginHost;
use crate::points::{
    ActiveUiSlotContribution, ButtonEmphasis, CAP_ISLAND_DECLARE, CAP_TOOL_INVOKE,
    CAP_TRANSFORMER_RUN, EXT_TOOL, EXT_TRANSFORMER, EXT_UI_SLOT, NativeIslandHint, UiNode,
    UiSlotContribution, UiSlotId,
};
use crate::traits::{ToolHandler, TransformerHandler, TransformerProposal};

pub const SAMPLE_NUTRITION_PLUGIN_ID: &str = "mise.builtin.nutrition_lens";
pub const SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID: &str = "mise.builtin.cookbook_tools";
pub const SAMPLE_KITCHEN_ASSIST_PLUGIN_ID: &str = "mise.builtin.kitchen_assist";

/// Simple lifecycle for manifest-driven static plugins.
pub struct StaticManifestPlugin {
    island: Option<(SemanticKey, NativeIslandData)>,
}

impl StaticManifestPlugin {
    pub fn new() -> Self {
        Self { island: None }
    }

    pub fn with_island(key: &str, host_kind: &str, title: &str) -> Self {
        let sem_key = SemanticKey::new(key).expect("valid static semantic key");
        let data = NativeIslandData {
            host_kind: host_kind.to_string(),
            provider_plugin_id: None,
            title: Some(title.to_string()),
            interactive: true,
        };
        Self {
            island: Some((sem_key, data)),
        }
    }
}

impl Default for StaticManifestPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginLifecycle for StaticManifestPlugin {
    fn on_activate(&mut self, host: &mut HostServices<'_>) -> Result<(), String> {
        if let Some((ref key, ref island)) = self.island {
            host.declare_native_island(key.clone(), island.clone())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// Example `mise.transformer` scaling commercial batch recipes down to home servings via `RecipeDraft`.
pub struct HomeScaleTransformer;

impl TransformerHandler for HomeScaleTransformer {
    fn transformer_id(&self) -> &str {
        "home_scale"
    }

    fn transform(&self, recipe: &Recipe, params: &Value) -> Result<TransformerProposal, MiseError> {
        let target = params
            .get("target_servings")
            .and_then(Value::as_f64)
            .unwrap_or(2.0);
        if !target.is_finite() || target <= 0.0 {
            return Err(MiseError::InvalidInput(
                "target_servings must be positive".into(),
            ));
        }
        let ratio = target / recipe.base_servings.max(0.1);
        let mut proposed = recipe.clone();
        proposed.base_servings = target;
        for ing in &mut proposed.ingredients {
            if let Some(q) = ing.quantity {
                ing.quantity = Some((q * ratio * 100.0).round() / 100.0);
            }
        }
        Ok(TransformerProposal {
            target_recipe_id: Some(recipe.id),
            proposed_recipe: proposed,
            rationale: format!(
                "Scaled `{}` from {} to {} home servings (review before saving)",
                recipe.title, recipe.base_servings, target
            ),
        })
    }
}

/// Example `mise.tool` summarizing cookbook stats or echoing capability-checked recipe search.
pub struct PantrySummaryTool;

impl ToolHandler for PantrySummaryTool {
    fn tool_name(&self) -> &str {
        "pantry_summary"
    }

    fn execute(
        &self,
        params: &Value,
        actor: &Actor,
        bridge: &mut dyn PluginHostBridge,
    ) -> Result<Value, ActionError> {
        let query = params
            .get("query")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        match bridge.dispatch_action(ActionRequest::new(
            actor.clone(),
            "mise.search_recipes",
            json!({ "text": query }),
        )) {
            Ok(DispatchOutcome::Applied(out)) => Ok(json!({
                "tool": "pantry_summary",
                "matched_recipes": out.output["count"],
                "recipes": out.output["recipes"],
            })),
            Ok(other) => Ok(json!({ "tool": "pantry_summary", "outcome": format!("{other:?}") })),
            // When invoked through the non-reentrant kernel bridge (`NoopHostBridge`), return summary metadata.
            Err(ActionError::UnknownAction { .. } | ActionError::ExecutionFailed { .. }) => {
                Ok(json!({
                    "tool": "pantry_summary",
                    "query": query,
                    "status": "ready",
                }))
            }
            Err(err) => Err(err),
        }
    }
}

/// Registers and activates the three built-in reference UI slot + tool + transformer plugins
/// covering `recipe_detail_footer`, `library_sidebar_tab`, and `cook_session_overlay`.
pub fn register_sample_ui_plugins(
    host: &mut MisePluginHost,
    kernel: &mut AgentKernel<MiseKernelApp>,
) -> Result<Vec<PluginId>, ironside_plugins::error::PluginError> {
    let mut ids = Vec::new();

    // 1. Recipe detail footer: nutrition & scaling summary plugin.
    host.allow_plugin_capability(
        SAMPLE_NUTRITION_PLUGIN_ID,
        "extension.register.mise.ui_slot",
        ActionRisk::Write,
    );
    host.allow_plugin_capability(
        SAMPLE_NUTRITION_PLUGIN_ID,
        "mise.search_recipes",
        ActionRisk::Read,
    );
    let detail_slot = UiSlotContribution {
        slot: UiSlotId::RecipeDetailFooter,
        title: "Nutrition & Balance Lens".into(),
        badge: Some("Plugin".into()),
        nodes: vec![
            UiNode::Card {
                title: "Macro Readiness".into(),
                subtitle: Some("Declarative card rendered with Mise tokens (zero WebView)".into()),
                children: vec![
                    UiNode::Metric {
                        label: "Calorie Guide".into(),
                        value: "Balanced".into(),
                        caption: Some("Schema.org NutritionInformation".into()),
                    },
                    UiNode::Metric {
                        label: "Scaling".into(),
                        value: "Dual-State".into(),
                        caption: Some("Numeric quantities scale cleanly".into()),
                    },
                ],
            },
            UiNode::ActionButton {
                label: "Sync Nutrition Index".into(),
                action: "mise.search_recipes".into(),
                params: json!({ "text": null }),
                emphasis: ButtonEmphasis::Secondary,
            },
        ],
        native_island: None,
    };
    let p1 = host.load_static_plugin(
        static_manifest(
            SAMPLE_NUTRITION_PLUGIN_ID,
            "Nutrition Lens",
            vec!["extension.register.mise.ui_slot", "mise.search_recipes"],
            vec![Contribution {
                extension_point: EXT_UI_SLOT.into(),
                data: serde_json::to_value(&detail_slot).unwrap(),
            }],
        ),
        Box::new(StaticManifestPlugin::new()),
    )?;
    host.init_plugin(p1, kernel)?;
    host.activate_plugin(p1, kernel)?;
    ids.push(p1);

    // 2. Library sidebar tab: cookbook tools + mise.tool plugin.
    for cap in [
        "extension.register.mise.ui_slot",
        "extension.register.mise.tool",
        CAP_TOOL_INVOKE,
        "mise.search_recipes",
    ] {
        host.allow_plugin_capability(SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID, cap, ActionRisk::Write);
    }
    let sidebar_slot = UiSlotContribution {
        slot: UiSlotId::LibrarySidebarTab,
        title: "Cookbook Toolbox".into(),
        badge: Some("Plugin Tab".into()),
        nodes: vec![
            UiNode::List {
                heading: Some("Active Extensions".into()),
                items: vec![
                    "CookLikeHOC Importer (mise.importer)".into(),
                    "Home Portion Scaler (mise.transformer)".into(),
                    "Pantry Summary Tool (mise.tool)".into(),
                ],
            },
            UiNode::ActionButton {
                label: "Scan Pantry Index".into(),
                action: "mise.search_recipes".into(),
                params: json!({ "text": null }),
                emphasis: ButtonEmphasis::Primary,
            },
        ],
        native_island: None,
    };
    let p2 = host.load_static_plugin(
        static_manifest(
            SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID,
            "Cookbook Toolbox",
            vec![
                "extension.register.mise.ui_slot",
                "extension.register.mise.tool",
                CAP_TOOL_INVOKE,
                "mise.search_recipes",
            ],
            vec![
                Contribution {
                    extension_point: EXT_UI_SLOT.into(),
                    data: serde_json::to_value(&sidebar_slot).unwrap(),
                },
                Contribution {
                    extension_point: EXT_TOOL.into(),
                    data: json!({ "tool": "pantry_summary" }),
                },
            ],
        ),
        Box::new(StaticManifestPlugin::new()),
    )?;
    host.attach_tool(p2, Arc::new(PantrySummaryTool));
    host.init_plugin(p2, kernel)?;
    host.activate_plugin(p2, kernel)?;
    ids.push(p2);

    // 3. Cook session overlay: kitchen assist + home-scale transformer + optional native island.
    for cap in [
        "extension.register.mise.ui_slot",
        "extension.register.mise.transformer",
        CAP_TRANSFORMER_RUN,
        CAP_ISLAND_DECLARE,
        "mise.propose_draft",
        "mise.list_drafts",
    ] {
        host.allow_plugin_capability(SAMPLE_KITCHEN_ASSIST_PLUGIN_ID, cap, ActionRisk::Write);
    }
    let cook_slot = UiSlotContribution {
        slot: UiSlotId::CookSessionOverlay,
        title: "Kitchen Copilot Overlay".into(),
        badge: Some("Live Assist".into()),
        nodes: vec![
            UiNode::Card {
                title: "Heat & Pacing Cue".into(),
                subtitle: Some("Overlay widget synced with active CookSession".into()),
                children: vec![UiNode::Metric {
                    label: "Guardrail".into(),
                    value: "Draft-Only".into(),
                    caption: Some("All recipe edits require approval".into()),
                }],
            },
            UiNode::ActionButton {
                label: "Check Pending Drafts".into(),
                action: "mise.list_drafts".into(),
                params: json!({}),
                emphasis: ButtonEmphasis::Secondary,
            },
        ],
        native_island: Some(NativeIslandHint {
            semantic_key: "mise/island/kitchen_copilot".into(),
            host_kind: "mise.kitchen.hud".into(),
            title: Some("Kitchen HUD Island".into()),
        }),
    };
    let p3 = host.load_static_plugin(
        static_manifest(
            SAMPLE_KITCHEN_ASSIST_PLUGIN_ID,
            "Kitchen Copilot",
            vec![
                "extension.register.mise.ui_slot",
                "extension.register.mise.transformer",
                CAP_TRANSFORMER_RUN,
                CAP_ISLAND_DECLARE,
                "mise.propose_draft",
                "mise.list_drafts",
            ],
            vec![
                Contribution {
                    extension_point: EXT_UI_SLOT.into(),
                    data: serde_json::to_value(&cook_slot).unwrap(),
                },
                Contribution {
                    extension_point: EXT_TRANSFORMER.into(),
                    data: json!({ "transformer": "home_scale" }),
                },
            ],
        ),
        Box::new(StaticManifestPlugin::with_island(
            "mise/island/kitchen_copilot",
            "mise.kitchen.hud",
            "Kitchen HUD Island",
        )),
    )?;
    host.attach_transformer(p3, Arc::new(HomeScaleTransformer));
    host.init_plugin(p3, kernel)?;
    host.activate_plugin(p3, kernel)?;
    ids.push(p3);

    Ok(ids)
}

/// Localizes a built-in sample plugin's declarative UI slot contribution for `i18n`.
///
/// Third-party plugins are left untouched so their own contributed copy stays intact.
pub fn localize_sample_ui_slot(
    mut entry: ActiveUiSlotContribution,
    i18n: &I18nContext,
) -> ActiveUiSlotContribution {
    let localized = match entry.plugin_key.as_str() {
        SAMPLE_NUTRITION_PLUGIN_ID => Some(sample_detail_slot(i18n)),
        SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID => Some(sample_sidebar_slot(i18n)),
        SAMPLE_KITCHEN_ASSIST_PLUGIN_ID => Some(sample_overlay_slot(i18n)),
        _ => None,
    };
    if let Some(contribution) = localized {
        entry.contribution = contribution;
    }
    entry
}

fn sample_detail_slot(i18n: &I18nContext) -> UiSlotContribution {
    UiSlotContribution {
        slot: UiSlotId::RecipeDetailFooter,
        title: i18n.t("plugin-detail-title"),
        badge: Some(i18n.t("plugin-detail-badge")),
        nodes: vec![
            UiNode::Card {
                title: i18n.t("plugin-detail-card-title"),
                subtitle: Some(i18n.t("plugin-detail-card-subtitle")),
                children: vec![
                    UiNode::Metric {
                        label: i18n.t("plugin-detail-metric-cal-label"),
                        value: i18n.t("plugin-detail-metric-cal-value"),
                        caption: Some(i18n.t("plugin-detail-metric-cal-caption")),
                    },
                    UiNode::Metric {
                        label: i18n.t("plugin-detail-metric-scale-label"),
                        value: i18n.t("plugin-detail-metric-scale-value"),
                        caption: Some(i18n.t("plugin-detail-metric-scale-caption")),
                    },
                ],
            },
            UiNode::ActionButton {
                label: i18n.t("plugin-detail-action"),
                action: "mise.search_recipes".into(),
                params: json!({ "text": null }),
                emphasis: ButtonEmphasis::Secondary,
            },
        ],
        native_island: None,
    }
}

fn sample_sidebar_slot(i18n: &I18nContext) -> UiSlotContribution {
    UiSlotContribution {
        slot: UiSlotId::LibrarySidebarTab,
        title: i18n.t("plugin-sidebar-title"),
        badge: Some(i18n.t("plugin-sidebar-badge")),
        nodes: vec![
            UiNode::List {
                heading: Some(i18n.t("plugin-sidebar-heading")),
                items: vec![
                    i18n.t("plugin-sidebar-item-importer"),
                    i18n.t("plugin-sidebar-item-scaler"),
                    i18n.t("plugin-sidebar-item-pantry"),
                ],
            },
            UiNode::ActionButton {
                label: i18n.t("plugin-sidebar-action"),
                action: "mise.search_recipes".into(),
                params: json!({ "text": null }),
                emphasis: ButtonEmphasis::Primary,
            },
        ],
        native_island: None,
    }
}

fn sample_overlay_slot(i18n: &I18nContext) -> UiSlotContribution {
    UiSlotContribution {
        slot: UiSlotId::CookSessionOverlay,
        title: i18n.t("plugin-overlay-title"),
        badge: Some(i18n.t("plugin-overlay-badge")),
        nodes: vec![
            UiNode::Card {
                title: i18n.t("plugin-overlay-card-title"),
                subtitle: Some(i18n.t("plugin-overlay-card-subtitle")),
                children: vec![UiNode::Metric {
                    label: i18n.t("plugin-overlay-metric-label"),
                    value: i18n.t("plugin-overlay-metric-value"),
                    caption: Some(i18n.t("plugin-overlay-metric-caption")),
                }],
            },
            UiNode::ActionButton {
                label: i18n.t("plugin-overlay-action"),
                action: "mise.list_drafts".into(),
                params: json!({}),
                emphasis: ButtonEmphasis::Secondary,
            },
        ],
        native_island: Some(NativeIslandHint {
            semantic_key: "mise/island/kitchen_copilot".into(),
            host_kind: "mise.kitchen.hud".into(),
            title: Some(i18n.t("plugin-overlay-island-title")),
        }),
    }
}

pub fn static_manifest(
    id: &str,
    name: &str,
    capabilities: Vec<&str>,
    contributes: Vec<Contribution>,
) -> PluginManifest {
    PluginManifest {
        plugin: PluginInfo {
            id: id.to_string(),
            name: name.to_string(),
            version: "1.0.0".to_string(),
            api: "^0.1".to_string(),
            license: "MIT".to_string(),
            entry: "builtin".to_string(),
            runtime: RuntimeType::Static,
            targets: vec![],
            description: Some(format!("Built-in Mise plugin `{name}`")),
            author: Some("Mise".to_string()),
        },
        dependencies: vec![],
        capabilities: capabilities.into_iter().map(str::to_string).collect(),
        contributes,
    }
}
