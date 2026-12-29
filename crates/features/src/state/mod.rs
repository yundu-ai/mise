//! Reactive UI view state synchronized with the headless `MiseRuntime`.

mod commands;
mod editor;
mod platform;
#[cfg(test)]
mod tests;

use std::path::Path;

use mise_core::{
    AdScreenContext, Collection, CollectionId, CookSession, CookingTimer, EntitlementTier,
    KitchenProfile, MealPlanEntry, MiseError, NativeAdCard, NativeAdPlacement, NativeAdPolicy,
    PlatformCapabilities, Recipe, RecipeDraft, RecipeId, ShoppingListItem, Visibility,
};
use mise_i18n::{AppLocale, I18nContext, LocalePreference};
use mise_plugins::ActiveUiSlotContribution;
use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions};

use crate::theme::{LayoutMetrics, ThemeAppearance};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MiseScreen {
    #[default]
    Library,
    RecipeDetail,
    Cooking,
    EditRecipe,
    DraftReview,
    MealPlan,
    Shopping,
    InboxSync,
    Paywall,
}

impl MiseScreen {
    pub const ALL: [Self; 9] = [
        Self::Library,
        Self::RecipeDetail,
        Self::Cooking,
        Self::EditRecipe,
        Self::DraftReview,
        Self::MealPlan,
        Self::Shopping,
        Self::InboxSync,
        Self::Paywall,
    ];

    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::MealPlan => "今天",
            Self::Shopping => "买菜",
            Self::Library => "菜谱",
            Self::InboxSync => "收录",
            Self::EditRecipe => "新建菜谱",
            Self::DraftReview => "待确认草稿",
            Self::Cooking => "专注做菜",
            Self::RecipeDetail => "菜谱详情",
            Self::Paywall => "Mise Pro",
        }
    }

    pub fn title(self, i18n: &I18nContext) -> String {
        let key = match self {
            Self::MealPlan => "nav-today",
            Self::Shopping => "nav-shopping",
            Self::Library => "nav-recipes",
            Self::InboxSync => "nav-inbox",
            Self::EditRecipe => "nav-edit-recipe",
            Self::DraftReview => "nav-draft-review",
            Self::Cooking => "nav-cooking",
            Self::RecipeDetail => "nav-recipe-detail",
            Self::Paywall => "nav-paywall",
        };
        i18n.t(key)
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Library => 0,
            Self::RecipeDetail => 1,
            Self::Cooking => 2,
            Self::EditRecipe => 3,
            Self::DraftReview => 4,
            Self::MealPlan => 5,
            Self::Shopping => 6,
            Self::InboxSync => 7,
            Self::Paywall => 8,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Library,
            1 => Self::RecipeDetail,
            2 => Self::Cooking,
            3 => Self::EditRecipe,
            4 => Self::DraftReview,
            5 => Self::MealPlan,
            6 => Self::Shopping,
            7 => Self::InboxSync,
            _ => Self::Paywall,
        }
    }
}

/// Working form state bound to Ironside's 6 `.native()` controls.
#[derive(Debug, Clone, PartialEq)]
pub struct EditRecipeForm {
    pub ingredients: String,
    pub steps: String,
    pub draft: Option<mise_core::RecipeDraftId>,
    pub title: String,
    pub servings: f64,
    pub notes: String,
    pub visibility: Visibility,
    pub keep_awake: bool,
}

impl Default for EditRecipeForm {
    fn default() -> Self {
        Self {
            ingredients: String::new(),
            steps: String::new(),
            draft: None,
            title: String::new(),
            servings: 2.0,
            notes: String::new(),
            visibility: Visibility::Private,
            keep_awake: true,
        }
    }
}

/// Isolated animation-only state stored in its own `Signal` so high-frequency ticks
/// never rebuild the root Desktop or Mobile shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimClockState {
    pub clock_secs: f32,
    pub generation_done: bool,
    pub generation_progress: f32,
    pub generation_reveal: f32,
    pub scan_progress: f32,
}

impl Default for AnimClockState {
    fn default() -> Self {
        Self {
            clock_secs: 0.35,
            generation_done: false,
            generation_progress: 0.72,
            generation_reveal: 0.0,
            scan_progress: 0.45,
        }
    }
}

impl AnimClockState {
    pub fn advance(&mut self, dt_ms: u64) {
        let dt_secs = (dt_ms as f32 / 1_000.0).min(0.1);
        self.clock_secs += dt_secs;
        self.scan_progress = (self.clock_secs * 2.2).sin() * 0.5 + 0.5;
        if !self.generation_done {
            if self.generation_progress < 1.0 {
                self.generation_progress = (self.generation_progress + dt_secs * 0.16).min(1.0);
            } else if self.generation_reveal < 1.0 {
                self.generation_reveal = (self.generation_reveal + dt_secs * 1.4).min(1.0);
                if self.generation_reveal >= 1.0 {
                    self.generation_done = true;
                }
            }
        }
    }
}

/// Reactive view-model projected from `MiseRuntime` plus ephemeral UI state.
#[derive(Debug, Clone)]
pub struct MiseUiState {
    pub screen: MiseScreen,
    pub appearance: ThemeAppearance,
    /// Device-local language selection (`System` or explicit BCP-47 locale; never synced).
    pub locale_preference: LocalePreference,
    /// Active Fluent localization context passed explicitly to views and controls.
    pub i18n: I18nContext,
    /// Logical viewport width in points/dp driving M3 responsive `WindowSizeClass`.
    pub viewport_width: f32,
    /// Device-local top safe-area inset (status bar / notch / Dynamic Island) for edge-to-edge scrolling.
    pub safe_area_top: f32,
    /// Device-local bottom safe-area inset (Home Indicator) for edge-to-edge scrolling.
    pub safe_area_bottom: f32,
    /// Single-source-of-truth headless runtime backing real desktop and mobile launches.
    pub runtime: Option<MiseRuntime>,
    pub recipes: Vec<Recipe>,
    pub collections: Vec<Collection>,
    pub selected_recipe_id: Option<RecipeId>,
    pub plan_open: bool,
    pub editing_meal: Option<mise_core::MealPlanEntryId>,
    pub cooking_id: Option<mise_core::CookSessionId>,
    pub active_sessions: Vec<CookSession>,
    pub tray_timers: Vec<CookingTimer>,
    pub pending_drafts: Vec<RecipeDraft>,
    pub edit_form: EditRecipeForm,
    pub import_bundle_path: String,
    pub status_banner: Option<String>,
    pub detail_footer_slots: Vec<ActiveUiSlotContribution>,
    pub library_sidebar_slots: Vec<ActiveUiSlotContribution>,
    pub cook_overlay_slots: Vec<ActiveUiSlotContribution>,
    pub detail_servings: f64,
    pub flavor_profile: usize,
    pub expanded_step: Option<usize>,
    pub active_cook_step: usize,
    pub timer_dial_mins: f64,
    pub selected_bubble: Option<usize>,
    pub selected_log_day: Option<(i32, u32, u32)>,
    pub logged_days: Vec<(i32, u32, u32)>,
    pub action_fan_open: bool,
    pub action_fan_progress: f32,
    pub sources: std::collections::BTreeMap<mise_core::RecipeDraftId, String>,
    pub kitchen_profile: KitchenProfile,
    pub onboarding_step: u8,
    pub meal_plan: Vec<MealPlanEntry>,
    pub shopping_list: Vec<ShoppingListItem>,
    pub entitlement: EntitlementTier,
    pub cover_widths: std::collections::HashMap<mise_core::MediaId, u32>,
    pub loaded_covers:
        std::collections::HashMap<crate::media::CoverKey, ironside_core::scene::ImageId>,
    pub library_limit: usize,
    pub collections_expanded: bool,
    pub selected_collection_id: Option<CollectionId>,
    /// Desktop library display toggle: `true` for Master-Detail split, `false` for multi-column grid.
    pub desktop_split_library: bool,
    /// Selected paywall plan (`true` = Annual Pro, `false` = Lifetime unlock).
    pub annual_price: Option<String>,
    pub lifetime_price: Option<String>,
    pub trial: Option<String>,
    pub storage_failed: bool,
    pub pairing: bool,
    pub qr: Option<ironside_core::scene::ImageId>,
    pub export_pending: bool,
    pub purchase_pending: bool,
    pub pro_billing_annual: bool,
    /// Instant search query filtering recipes by title, subtitle, ingredients, or tags.
    pub search_query: String,
    /// Raw URL or recipe text pasted into `RecipeInbox` for instant draft extraction.
    pub inbox_draft_input: String,
}

impl Default for MiseUiState {
    fn default() -> Self {
        Self {
            screen: MiseScreen::default(),
            appearance: ThemeAppearance::default(),
            locale_preference: LocalePreference::System,
            i18n: I18nContext::new(AppLocale::ZhCn),
            viewport_width: 1040.0,
            safe_area_top: 0.0,
            safe_area_bottom: 0.0,
            runtime: None,
            recipes: Vec::new(),
            collections: Vec::new(),
            selected_recipe_id: None,
            plan_open: false,
            editing_meal: None,
            cooking_id: None,
            active_sessions: Vec::new(),
            tray_timers: Vec::new(),
            pending_drafts: Vec::new(),
            edit_form: EditRecipeForm::default(),
            import_bundle_path: String::new(),
            status_banner: None,
            detail_footer_slots: Vec::new(),
            library_sidebar_slots: Vec::new(),
            cook_overlay_slots: Vec::new(),
            detail_servings: 2.0,
            flavor_profile: 0,
            expanded_step: Some(0),
            active_cook_step: 0,
            timer_dial_mins: 5.0,
            selected_bubble: None,
            selected_log_day: Some((2026, 12, 26)),
            logged_days: Vec::new(),
            action_fan_open: false,
            action_fan_progress: 1.0,
            sources: Default::default(),
            kitchen_profile: KitchenProfile::default(),
            onboarding_step: 0,
            meal_plan: Vec::new(),
            shopping_list: Vec::new(),
            entitlement: EntitlementTier::Free,
            cover_widths: Default::default(),
            loaded_covers: Default::default(),
            library_limit: Self::LIBRARY_BATCH,
            collections_expanded: false,
            selected_collection_id: None,
            desktop_split_library: false,
            storage_failed: false,
            pairing: false,
            qr: None,
            annual_price: None,
            lifetime_price: None,
            trial: None,
            export_pending: false,
            purchase_pending: false,
            pro_billing_annual: true,
            search_query: String::new(),
            inbox_draft_input: String::new(),
        }
    }
}

impl MiseUiState {
    /// Localized header title for the active screen; editing an existing recipe is
    /// distinguished from creating a new one.
    pub fn screen_title(&self) -> String {
        if self.screen == MiseScreen::EditRecipe && self.selected_recipe_id.is_some() {
            return self.i18n.t("nav-edit-recipe-existing");
        }
        self.screen.title(&self.i18n)
    }

    pub const LIBRARY_BATCH: usize = 10;
    pub fn from_runtime(
        runtime: MiseRuntime,
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Self {
        let locale_preference = runtime.locale_preference();
        let i18n = runtime.i18n_context();
        let mut st = Self {
            screen: MiseScreen::Library,
            appearance,
            locale_preference,
            i18n,
            viewport_width,
            runtime: Some(runtime),
            ..Self::default()
        };
        st.sync_from_runtime();
        st
    }

    pub fn open_persistent(
        data_dir: impl AsRef<Path>,
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        let (runtime, seeded) =
            MiseRuntime::open_persistent(data_dir, RuntimeBootstrapOptions::default())?;
        let mut state = Self::from_runtime(runtime, viewport_width, appearance);
        if seeded {
            state.status_banner = Some(state.i18n.t("starter-seeded-banner"));
        }
        Ok(state)
    }

    pub fn open_persistent_with_capabilities(
        data_dir: impl AsRef<Path>,
        viewport_width: f32,
        appearance: ThemeAppearance,
        capabilities: Box<dyn PlatformCapabilities>,
    ) -> Result<Self, MiseError> {
        let (runtime, seeded) = MiseRuntime::open_persistent_with_capabilities(
            data_dir,
            RuntimeBootstrapOptions::default(),
            capabilities,
        )?;
        let mut state = Self::from_runtime(runtime, viewport_width, appearance);
        if seeded {
            state.status_banner = Some(state.i18n.t("starter-seeded-banner"));
        }
        Ok(state)
    }

    pub fn open_default_persistent(
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        Self::open_persistent(mise_runtime::default_data_dir(), viewport_width, appearance)
    }

    pub fn with_sample_recipe(recipe: Recipe) -> Self {
        let selected = Some(recipe.id);
        let base_servings = recipe.base_servings;
        let edit_form = EditRecipeForm::from_recipe(&recipe, true);
        Self {
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
            viewport_width: 1040.0,
            safe_area_top: 0.0,
            safe_area_bottom: 0.0,
            recipes: vec![recipe],
            selected_recipe_id: selected,
            edit_form,
            detail_servings: base_servings,
            ..Self::default()
        }
    }

    /// Re-projects every domain slice from the authoritative `MiseRuntime`.
    pub fn sync_from_runtime(&mut self) {
        let Some(runtime) = self.runtime.as_ref() else {
            return;
        };
        let snap = runtime.snapshot();
        self.locale_preference = runtime.locale_preference();
        self.i18n = runtime.i18n_context();
        self.kitchen_profile = snap.kitchen_profile;
        self.recipes = snap.recipes;
        self.collections = snap.collections;
        self.meal_plan = snap.meal_plan;
        self.shopping_list = snap.shopping_list;
        self.active_sessions = snap.active_sessions;
        self.tray_timers = snap.tray_timers;
        self.sources = snap.sources;
        self.pending_drafts = snap.pending_drafts;
        self.entitlement = snap.entitlement;
        self.detail_footer_slots = snap.detail_footer_slots;
        self.library_sidebar_slots = snap.library_sidebar_slots;
        self.cook_overlay_slots = snap.cook_overlay_slots;

        let current_valid = self
            .selected_recipe_id
            .is_some_and(|id| self.recipes.iter().any(|r| r.id == id));
        if !current_valid {
            if let Some(first) = self.recipes.first().map(|r| r.id) {
                self.select_recipe(first);
            } else {
                self.selected_recipe_id = None;
            }
        } else if self.screen != MiseScreen::EditRecipe {
            if let Some(rec) = self.selected_recipe() {
                self.edit_form = EditRecipeForm::from_recipe(rec, self.edit_form.keep_awake);
            }
        }
    }

    pub fn layout_metrics(&self) -> LayoutMetrics {
        LayoutMetrics::for_viewport_width(self.viewport_width)
    }

    pub fn needs_onboarding(&self) -> bool {
        !self.kitchen_profile.onboarding_completed
    }

    pub fn developer_mode_visible(&self) -> bool {
        self.kitchen_profile.is_developer_mode_visible()
    }

    pub fn visible_native_ad(
        &self,
        placement: NativeAdPlacement,
        bridge: &dyn PlatformCapabilities,
    ) -> Option<NativeAdCard> {
        let screen_ctx = match self.screen {
            MiseScreen::Library => AdScreenContext::Library,
            MiseScreen::RecipeDetail => AdScreenContext::RecipeDetail,
            MiseScreen::Cooking => AdScreenContext::CookSession,
            MiseScreen::MealPlan | MiseScreen::Shopping => AdScreenContext::ShoppingList,
            MiseScreen::EditRecipe
            | MiseScreen::DraftReview
            | MiseScreen::InboxSync
            | MiseScreen::Paywall => AdScreenContext::Onboarding,
        };
        if !NativeAdPolicy::should_render_ad(self.entitlement, screen_ctx, placement) {
            return None;
        }
        bridge
            .fetch_native_ad(placement)
            .map(|card| mise_runtime::localize_native_ad_card(card, &self.i18n))
    }

    pub fn selected_recipe(&self) -> Option<&Recipe> {
        let id = self.selected_recipe_id?;
        self.recipes.iter().find(|r| r.id == id)
    }

    pub fn select_recipe(&mut self, rid: RecipeId) {
        self.plan_open = false;
        self.editing_meal = None;
        self.selected_recipe_id = Some(rid);
        if let Some(rec) = self.recipes.iter().find(|item| item.id == rid).cloned() {
            self.detail_servings = rec.base_servings;
            self.edit_form = EditRecipeForm::from_recipe(&rec, self.edit_form.keep_awake);
            self.expanded_step = Some(0);
            self.active_cook_step = 0;
        }
    }
}
