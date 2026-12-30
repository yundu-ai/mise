//! First-run kitchen persona (`KitchenProfile`) driving home focus, servings, recommendations,
//! and progressive disclosure across C1 -> A -> B segments (ADR-0008).

use serde::{Deserialize, Serialize};

use crate::MiseError;

/// Canonical singleton entity id used for `KitchenProfile` persistence and HLC-LWW sync.
pub const KITCHEN_PROFILE_ENTITY_ID: &str = "default";

/// Primary cooking persona chosen during onboarding (or updated later).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CookingRole {
    /// C1: 2–4 person dual-income household planner (weekly dinners + weekend grocery run).
    #[default]
    FamilyPlanner,
    /// A: Solo / quality-focused home cook prioritizing private library & calm cooking mode.
    SoloCook,
    /// B: Power user / AI builder opting into MCP, plugins, `.mise` bundles, and CLI tooling.
    GeekBuilder,
}

impl CookingRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FamilyPlanner => "family_planner",
            Self::SoloCook => "solo_cook",
            Self::GeekBuilder => "geek_builder",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, MiseError> {
        match raw {
            "family_planner" => Ok(Self::FamilyPlanner),
            "solo_cook" => Ok(Self::SoloCook),
            "geek_builder" => Ok(Self::GeekBuilder),
            other => Err(MiseError::InvalidInput(format!(
                "unknown cooking role `{other}`"
            ))),
        }
    }
}

/// Syncable household/personal kitchen profile established in <= 3 onboarding steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KitchenProfile {
    pub role: CookingRole,
    /// Typical household dining count (1..=20); drives default `MealPlan` & `CookSession` servings.
    pub household_size: u8,
    /// Taste preferences and dietary restrictions (e.g. "快手家常", "不吃辣", "少油轻食").
    #[serde(default)]
    pub dietary_tags: Vec<String>,
    /// Commonly used kitchen appliances (e.g. "炒锅", "空气炸锅", "电饭煲", "烤箱").
    #[serde(default)]
    pub appliances: Vec<String>,
    pub onboarding_completed: bool,
    pub developer_mode_enabled: bool,
    pub updated_at_ms: i64,
}

impl Default for KitchenProfile {
    fn default() -> Self {
        Self {
            role: CookingRole::FamilyPlanner,
            household_size: 3,
            dietary_tags: Vec::new(),
            appliances: Vec::new(),
            onboarding_completed: false,
            developer_mode_enabled: false,
            updated_at_ms: 0,
        }
    }
}

impl KitchenProfile {
    /// Normalizes tags/appliances and validates bounds.
    pub fn normalized(mut self) -> Result<Self, MiseError> {
        if self.household_size == 0 || self.household_size > 20 {
            return Err(MiseError::InvalidInput(
                "household_size must be between 1 and 20".into(),
            ));
        }
        self.dietary_tags = normalize_tag_list(self.dietary_tags);
        self.appliances = normalize_tag_list(self.appliances);
        if self.role == CookingRole::GeekBuilder {
            self.developer_mode_enabled = true;
        }
        Ok(self)
    }

    /// Progressive disclosure rule (ADR-0008): hide MCP/WASM/CLI for C1/A unless explicitly enabled.
    pub fn is_developer_mode_visible(&self) -> bool {
        self.role == CookingRole::GeekBuilder || self.developer_mode_enabled
    }

    /// Recommended default landing view identifier based on cooking persona.
    pub fn default_home_tab(&self) -> &'static str {
        match self.role {
            CookingRole::FamilyPlanner => "meal_plan",
            CookingRole::SoloCook | CookingRole::GeekBuilder => "library",
        }
    }

    /// Default serving count for new `MealPlan` entries and `CookSession` launches.
    pub fn default_servings(&self) -> f64 {
        f64::from(self.household_size.max(1))
    }

    /// Lightweight relevance score for ranking `StarterPack` recommendations against dietary tags.
    pub fn recommendation_score(&self, title: &str, subtitle: Option<&str>) -> u32 {
        if self.dietary_tags.is_empty() && self.appliances.is_empty() {
            return 0;
        }
        let haystack = format!("{} {}", title, subtitle.unwrap_or_default()).to_lowercase();
        let mut score = 0u32;
        for tag in &self.dietary_tags {
            let needle = tag.to_lowercase();
            if !needle.is_empty() && haystack.contains(&needle) {
                score += 2;
            }
        }
        for appliance in &self.appliances {
            let needle = appliance.to_lowercase();
            if !needle.is_empty() && haystack.contains(&needle) {
                score += 1;
            }
        }
        score
    }
}

fn normalize_tag_list(items: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for raw in items {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.iter().any(|existing: &String| existing == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}

impl KitchenProfile {
    /// Surface possible matches across both languages. Absence of a match is not a safety claim.
    pub fn flags_ingredient(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.dietary_tags.iter().any(|tag| {
            let tag = tag.trim().to_lowercase();
            let terms: &[&str] = match tag.as_str() {
                "花生过敏" | "peanut allergy" => &["花生", "peanut", "groundnut"],
                "海鲜过敏" | "shellfish allergy" => &[
                    "虾",
                    "蟹",
                    "贝",
                    "蚝",
                    "蛤",
                    "鱼",
                    "海鲜",
                    "shrimp",
                    "prawn",
                    "crab",
                    "oyster",
                    "mussel",
                    "clam",
                    "scallop",
                    "lobster",
                    "shellfish",
                    "fish",
                    "salmon",
                ],
                "孩子不吃辣" | "kid-friendly" | "不吃辣" => {
                    &["辣", "chili", "chilli", "cayenne"]
                }
                other => &[other
                    .trim_end_matches("过敏")
                    .trim_end_matches(" allergy")
                    .trim_start_matches("不吃")],
            };
            terms
                .iter()
                .any(|term| !term.is_empty() && name.contains(term))
        })
    }
}
