//! Mise cross-platform native UI shell (warm editorial magazine aesthetic + `.native()` edit forms).

pub mod bridge;
mod controls;
mod demo;
mod editor;
pub mod persistence;
mod state;
#[cfg(test)]
mod tests;
pub mod theme;
#[cfg(test)]
mod v1_tests;
mod views;

use std::path::Path;

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};
use ironside_reactivity::Signal;
use mise_core::MiseError;

pub use bridge::{NoopPlatformBridge, PlatformCapabilities, ScheduledNotification};
pub use persistence::{
    KernelRef, PersistentKernelHandle, PluginHostHandle, PluginHostRef, accept_draft_in_state,
    deactivate_plugin_in_state, default_data_dir, delete_recipe_in_state, discard_draft_in_state,
    dispatch_plugin_slot_action_in_state, fail_plugin_in_state, import_bundle_in_state,
    open_demo_plugin_runtime, open_persistent_kernel, reload_starter_pack_in_state,
    save_edit_form_in_state, sync_plugin_slots_from_host, sync_ui_state_from_kernel,
    unload_plugin_in_state,
};
pub use state::{AnimClockState, EditRecipeForm, MiseScreen, MiseUiState};
pub use theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Motion, Radius, Space,
    ThemeAppearance, TypeStyle, Typography, WindowSizeClass, mise_theme_palette, sync_mise_theme,
};

/// Root Ironside `Component` for Mise, shared across macOS, iOS, and future platforms.
pub struct MiseApp {
    state: Signal<MiseUiState>,
    fan_open: Signal<bool>,
    anim: Signal<AnimClockState>,
}

impl MiseApp {
    pub fn new(state: Signal<MiseUiState>) -> Self {
        let initial_open = state.get_untracked().action_fan_open;
        Self {
            state,
            fan_open: Signal::new(initial_open),
            anim: Signal::new(AnimClockState::default()),
        }
    }

    /// Returns a cloned handle to the reactive UI state signal for host-driven timer updates
    /// and window resize synchronization.
    pub fn state_signal(&self) -> Signal<MiseUiState> {
        self.state.clone()
    }

    /// Returns the persistent `ActionFan` open-state signal so host animation ticks can drive
    /// staggered entrance progress without losing open state across rebuilds.
    pub fn fan_open_signal(&self) -> Signal<bool> {
        self.fan_open.clone()
    }

    /// Returns the isolated animation-clock signal subscribed only by animated preview cards
    /// (avoiding full-tree rebuilds on every frame).
    pub fn anim_signal(&self) -> Signal<AnimClockState> {
        self.anim.clone()
    }

    /// Opens a real persistent SQLite-backed `MiseApp` in `data_dir`, seeding the copyright-safe
    /// built-in `StarterPack` once on first launch and keeping all edits/deletions across restarts.
    pub fn open_persistent(
        data_dir: impl AsRef<Path>,
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        let (kernel, plugin_host, seeded) = persistence::open_persistent_kernel(data_dir.as_ref())?;
        let mut state =
            MiseUiState::from_persistent_kernel(kernel, plugin_host, viewport_width, appearance);
        if seeded {
            state.status_banner = Some("Loaded built-in StarterPack into local cookbook.".into());
        }
        Ok(Self::new(Signal::new(state)))
    }

    /// Opens a real persistent `MiseApp` in the platform default data directory (`MISE_DATA_DIR`
    /// or OS application support path).
    pub fn open_default_persistent(
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        Self::open_persistent(persistence::default_data_dir(), viewport_width, appearance)
    }

    /// Creates a demo-only in-memory `MiseApp` retained for headless tests and visual audit fixtures.
    pub fn with_demo_library() -> Self {
        Self::new(Signal::new(demo::build_demo_state()))
    }

    /// Creates a demo `MiseApp` configured for a specific viewport width, screen, and appearance
    /// (used for multi-device visual audits and responsive layout tests).
    pub fn with_demo_viewport(
        viewport_width: f32,
        screen: MiseScreen,
        appearance: ThemeAppearance,
    ) -> Self {
        let mut state = demo::build_demo_state();
        state.viewport_width = viewport_width;
        state.screen = screen;
        state.appearance = appearance;
        Self::new(Signal::new(state))
    }
}

impl Component for MiseApp {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.state.get();
        theme::sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();

        let mut children = vec![
            views::header_bar(self.state.clone(), self.fan_open.clone(), &snap, palette),
            views::nav_bar(self.state.clone(), &snap, palette),
        ];

        let main_view = match snap.screen {
            MiseScreen::Library => views::library_view(self.state, &snap, palette, layout),
            MiseScreen::RecipeDetail => views::detail_view(self.state, &snap, palette, layout),
            MiseScreen::Cooking => views::cook_session_view(self.state, &snap, palette, layout),
            MiseScreen::EditRecipe => editor::recipe_editor_view(self.state, palette, layout),
            MiseScreen::DraftReview => {
                views::draft_review_view(self.state, self.anim, &snap, palette, layout)
            }
            MiseScreen::MealPlan => {
                views::meal_plan_and_shopping_view(self.state, &snap, palette, layout)
            }
            MiseScreen::InboxSync => views::inbox_and_sync_view(self.state, &snap, palette, layout),
        };
        if snap.needs_onboarding() && snap.screen != MiseScreen::Cooking {
            children.push(views::onboarding_card(self.state, &snap, palette));
        }
        children.push(main_view);

        // Persistent global timer tray visible across all screens whenever any timer is active/paused.
        if !snap.tray_timers.is_empty() {
            children.push(views::global_timer_tray(&snap, palette));
        }

        // Bottom floating capsule dock for quick cross-screen navigation.
        children.push(views::floating_dock_bar(self.state.clone(), &snap, palette));

        let content_shell = WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Start,
                gap: layout.section_gap,
                ..FlexLayout::default()
            })),
            max_width: Some(ControlSize::CONTENT_MAX_WIDTH),
            width_percent: Some(100.0),
            ..Style::empty()
        });

        WidgetNode::container(vec![content_shell]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Center,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            overflow_y: Some(Overflow::Auto),
            background_color: Some(palette.canvas),
            padding: Some(layout.page_insets()),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        })
    }
}
