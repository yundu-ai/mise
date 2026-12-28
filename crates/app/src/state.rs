//! Reactive UI view state synchronized with `MiseKernelApp` and `PlatformCapabilities`.

use mise_core::{
    AdScreenContext, Collection, CollectionId, CookSession, CookingTimer, EntitlementTier,
    KitchenProfile, MealPlanEntry, NativeAdCard, NativeAdPlacement, NativeAdPolicy, Recipe,
    RecipeDraft, RecipeId, ShoppingListItem, Visibility,
};
use mise_plugins::ActiveUiSlotContribution;

use crate::bridge::{PlatformCapabilities, ScheduledNotification};
use crate::persistence::{
    KernelRef, PersistentKernelHandle, PluginHostHandle, PluginHostRef,
    sync_plugin_slots_from_host, sync_ui_state_from_kernel,
};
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
}

impl MiseScreen {
    pub const ALL: [Self; 8] = [
        Self::Library,
        Self::RecipeDetail,
        Self::Cooking,
        Self::EditRecipe,
        Self::DraftReview,
        Self::MealPlan,
        Self::Shopping,
        Self::InboxSync,
    ];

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
            _ => Self::InboxSync,
        }
    }
}

/// Working form state bound to Ironside's 6 `.native()` controls.
#[derive(Debug, Clone, PartialEq)]
pub struct EditRecipeForm {
    pub title: String,
    pub servings: f64,
    pub notes: String,
    pub visibility: Visibility,
    pub keep_awake: bool,
}

impl Default for EditRecipeForm {
    fn default() -> Self {
        Self {
            title: String::new(),
            servings: 2.0,
            notes: String::new(),
            visibility: Visibility::Private,
            keep_awake: true,
        }
    }
}

/// Lightweight animation-only state stored in its own `Signal` so high-frequency ticks
/// only rebuild the small animated preview cards instead of the entire `MiseApp` tree.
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
    /// Advances aurora drift, scan band ping-pong sweep, and generation reveal by `dt_ms`.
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

#[derive(Debug, Clone)]
pub struct MiseUiState {
    pub screen: MiseScreen,
    pub appearance: ThemeAppearance,
    /// Logical viewport width in points/dp, driving M3 responsive `WindowSizeClass`.
    pub viewport_width: f32,
    pub recipes: Vec<Recipe>,
    pub collections: Vec<Collection>,
    pub selected_recipe_id: Option<RecipeId>,
    pub active_sessions: Vec<CookSession>,
    pub tray_timers: Vec<CookingTimer>,
    pub pending_drafts: Vec<RecipeDraft>,
    pub edit_form: EditRecipeForm,
    /// Optional local `.mise` file path targeted by the manual import control.
    pub import_bundle_path: String,
    /// User-visible status note for persistence, imports, and starter pack reloads.
    pub status_banner: Option<String>,
    /// Persistent local SQLite + `MiseKernelApp` backing real desktop and mobile launches.
    pub kernel: Option<KernelRef>,
    /// Sandboxed `MisePluginHost` managing active plugins & declarative UI slot contributions.
    pub plugin_host: Option<PluginHostRef>,
    /// Active declarative plugin contributions for `recipe_detail_footer`.
    pub detail_footer_slots: Vec<ActiveUiSlotContribution>,
    /// Active declarative plugin contributions for `library_sidebar_tab`.
    pub library_sidebar_slots: Vec<ActiveUiSlotContribution>,
    /// Active declarative plugin contributions for `cook_session_overlay`.
    pub cook_overlay_slots: Vec<ActiveUiSlotContribution>,
    /// Live scaled serving count in RecipeDetail (`AmountStepper`).
    pub detail_servings: f64,
    /// Selected cooking/flavor profile tile in RecipeDetail (`OptionTiles`).
    pub flavor_profile: usize,
    /// Expanded instruction index in RecipeDetail (`ExpandableStack`).
    pub expanded_step: Option<usize>,
    /// Current step index in Cooking focus pager (`PagedArrows`).
    pub active_cook_step: usize,
    /// Custom timer duration in minutes chosen via `ArcDial` in Cooking.
    pub timer_dial_mins: f64,
    /// Highlighted cuisine bubble in Library (`BubblePack`).
    pub selected_bubble: Option<usize>,
    /// Selected cook-log date in Library (`MonthCalendar`).
    pub selected_log_day: Option<(i32, u32, u32)>,
    /// Days in the current month with completed `CookLog` entries.
    pub logged_days: Vec<(i32, u32, u32)>,
    /// Whether the quick-action fan overlay is open (`ActionFan`).
    pub action_fan_open: bool,
    /// Open animation progress (`0.0..=1.0`) for `ActionFan` staggered tile entrance.
    pub action_fan_progress: f32,
    /// Whether the AI draft safety checklist has been marked verified (`VerificationSheet`).
    pub draft_verified: bool,
    /// Synced first-run kitchen persona driving home focus, servings, and progressive disclosure.
    pub kitchen_profile: KitchenProfile,
    /// Active step (`0..=2`) during the <= 3 step first-run onboarding flow.
    pub onboarding_step: u8,
    /// Weekly `MealPlan` entries synced from SQLite.
    pub meal_plan: Vec<MealPlanEntry>,
    /// Active `ShoppingList` items synced from SQLite.
    pub shopping_list: Vec<ShoppingListItem>,
    /// Current monetization entitlement tier (`Free` vs `Pro`).
    pub entitlement: EntitlementTier,
    /// Optional active collection filter on the Library screen.
    pub selected_collection_id: Option<CollectionId>,
}

impl Default for MiseUiState {
    fn default() -> Self {
        Self {
            screen: MiseScreen::default(),
            appearance: ThemeAppearance::default(),
            viewport_width: 1040.0,
            recipes: Vec::new(),
            collections: Vec::new(),
            selected_recipe_id: None,
            active_sessions: Vec::new(),
            tray_timers: Vec::new(),
            pending_drafts: Vec::new(),
            edit_form: EditRecipeForm::default(),
            import_bundle_path: String::new(),
            status_banner: None,
            kernel: None,
            plugin_host: None,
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
            draft_verified: false,
            kitchen_profile: KitchenProfile::default(),
            onboarding_step: 0,
            meal_plan: Vec::new(),
            shopping_list: Vec::new(),
            entitlement: EntitlementTier::Free,
            selected_collection_id: None,
        }
    }
}

impl MiseUiState {
    /// Builds UI state backed by a real persistent local SQLite `AgentKernel<MiseKernelApp>`
    /// and a sandboxed `MisePluginHost`.
    pub fn from_persistent_kernel(
        kernel: PersistentKernelHandle,
        plugin_host: PluginHostHandle,
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Self {
        let mut st = Self {
            screen: MiseScreen::Library,
            appearance,
            viewport_width,
            kernel: Some(KernelRef(kernel.clone())),
            plugin_host: Some(PluginHostRef(plugin_host.clone())),
            ..Self::default()
        };
        sync_ui_state_from_kernel(&kernel, &mut st);
        sync_plugin_slots_from_host(&plugin_host, &mut st);
        st
    }

    pub fn with_sample_recipe(recipe: Recipe) -> Self {
        let selected = Some(recipe.id);
        let base_servings = recipe.base_servings;
        let edit_form = EditRecipeForm {
            title: recipe.title.clone(),
            servings: base_servings,
            notes: String::new(),
            visibility: recipe.visibility,
            keep_awake: true,
        };
        Self {
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
            viewport_width: 1040.0,
            recipes: vec![recipe],
            selected_recipe_id: selected,
            edit_form,
            detail_servings: base_servings,
            ..Self::default()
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

    /// Evaluates whether a native in-feed ad may render on the current screen (enforces ADR-0008).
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
            MiseScreen::EditRecipe | MiseScreen::DraftReview | MiseScreen::InboxSync => {
                AdScreenContext::Onboarding
            }
        };
        if !NativeAdPolicy::should_render_ad(self.entitlement, screen_ctx, placement) {
            return None;
        }
        bridge.fetch_native_ad(placement)
    }

    pub fn selected_recipe(&self) -> Option<&Recipe> {
        let id = self.selected_recipe_id?;
        self.recipes.iter().find(|r| r.id == id)
    }

    /// Selects a recipe and synchronizes detail/editor/cooking working state.
    pub fn select_recipe(&mut self, rid: RecipeId) {
        self.selected_recipe_id = Some(rid);
        if let Some(rec) = self.recipes.iter().find(|item| item.id == rid).cloned() {
            self.detail_servings = rec.base_servings;
            self.edit_form.title = rec.title;
            self.edit_form.servings = rec.base_servings;
            self.edit_form.visibility = rec.visibility;
            self.expanded_step = Some(0);
            self.active_cook_step = 0;
        }
    }

    /// Transitions screen and synchronizes OS screen keep-awake policy for foreground cooking.
    pub fn navigate(&mut self, screen: MiseScreen, bridge: &mut dyn PlatformCapabilities) {
        self.screen = screen;
        let keep_awake = screen == MiseScreen::Cooking && self.edit_form.keep_awake;
        bridge.set_screen_keep_awake(keep_awake);
    }

    /// Registers an active `CookingTimer` in the global tray and schedules a background OS alert.
    pub fn attach_timer(&mut self, timer: CookingTimer, bridge: &mut dyn PlatformCapabilities) {
        let _ = bridge.schedule_timer_notification(ScheduledNotification {
            timer_id: timer.id,
            title: timer.label.clone(),
            fire_after_secs: timer.remaining_ms / 1_000,
        });
        self.tray_timers.push(timer);
    }

    /// Advances live `CookingTimer` countdowns by `dt_ms` milliseconds.
    /// Returns `true` only when a displayed second changes.
    pub fn tick_timers(&mut self, dt_ms: u64) -> bool {
        let mut changed = false;
        for timer in &mut self.tray_timers {
            if timer.remaining_ms > 0 {
                let before_sec = timer.remaining_ms / 1_000;
                timer.remaining_ms = timer.remaining_ms.saturating_sub(dt_ms);
                if timer.remaining_ms / 1_000 != before_sec || timer.remaining_ms == 0 {
                    changed = true;
                }
            }
        }
        changed
    }
}
