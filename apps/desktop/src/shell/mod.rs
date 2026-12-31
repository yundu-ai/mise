//! Desktop workspace shell: persistent left editorial sidebar + top workspace toolbar
//! + multi-column grid / two-pane Master-Detail content area + floating timer tray.

mod sidebar;
#[cfg(test)]
mod tests;
mod toolbar;

use std::cell::{Cell, OnceCell};
use std::path::Path;
use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, LayoutDirection, LayoutMode, Overflow, Style,
};
use ironside_reactivity::Signal;
use mise_core::MiseError;
use mise_features::{
    ControlSize, EditorialPalette, MiseScreen, MiseUiState, ThemeAppearance, demo, sync_mise_theme,
    views,
};
use mise_i18n::{AppLocale, LayoutDir};

fn map_layout_dir(dir: LayoutDir) -> LayoutDirection {
    match dir {
        LayoutDir::Ltr => LayoutDirection::Ltr,
        LayoutDir::Rtl => LayoutDirection::Rtl,
    }
}

type NavigationCallback = Box<dyn Fn()>;

/// Defers focus recovery until the host has reconciled the destination tree.
#[derive(Clone, Default)]
pub struct NavigationFocus(Rc<OnceCell<NavigationCallback>>);

impl NavigationFocus {
    pub fn connect(&self, notify: impl Fn() + 'static) {
        let _ = self.0.set(Box::new(notify));
    }

    pub fn restore(runtime: &mut ironside_engine::runtime::Runtime) -> bool {
        runtime.focused_widget().is_none() && runtime.focus_next().is_some()
    }
}

/// Root desktop Ironside `Component` mounting Mise's multi-pane desktop workspace.
pub struct DesktopApp {
    state: Signal<MiseUiState>,
    navigation_focus: NavigationFocus,
    previous: Cell<Option<(MiseScreen, bool)>>,
    return_to_library: Cell<bool>,
}

impl DesktopApp {
    pub fn new(state: Signal<MiseUiState>) -> Self {
        Self {
            state,
            navigation_focus: NavigationFocus::default(),
            previous: Cell::new(None),
            return_to_library: Cell::new(false),
        }
    }

    pub fn navigation_focus(&self) -> NavigationFocus {
        self.navigation_focus.clone()
    }

    pub fn state_signal(&self) -> Signal<MiseUiState> {
        self.state
    }

    pub fn open_persistent(
        data_dir: impl AsRef<Path>,
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        let state = MiseUiState::open_persistent_with_capabilities(
            data_dir,
            viewport_width,
            appearance,
            crate::platform::create_platform_capabilities(),
        )?;
        Ok(Self::new(Signal::new(state)))
    }

    pub fn open_default_persistent(
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        Self::open_persistent(mise_runtime::default_data_dir(), viewport_width, appearance)
    }

    pub fn with_demo_library() -> Self {
        Self::new(Signal::new(demo::build_demo_state()))
    }

    pub fn with_demo_viewport(
        viewport_width: f32,
        screen: MiseScreen,
        appearance: ThemeAppearance,
    ) -> Self {
        let state = demo::build_demo_viewport(viewport_width, screen, appearance);
        Self::new(Signal::new(state))
    }

    pub fn with_demo_viewport_locale(
        viewport_width: f32,
        screen: MiseScreen,
        appearance: ThemeAppearance,
        locale: AppLocale,
    ) -> Self {
        let state = demo::build_demo_viewport_locale(viewport_width, screen, appearance, locale);
        Self::new(Signal::new(state))
    }
}

impl Component for DesktopApp {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        use ironside_core::component::{Event, EventPropagation, Key};
        let state = self.state;
        let (screen, scheduling) =
            state.with(|s| (s.screen, s.plan_open && s.editing_meal.is_none()));
        if let Some((previous, was_scheduling)) = self.previous.replace(Some((screen, scheduling)))
            && previous != screen
        {
            self.return_to_library.set(
                previous == MiseScreen::RecipeDetail
                    && was_scheduling
                    && screen == MiseScreen::MealPlan,
            );
            if let Some(notify) = self.navigation_focus.0.get() {
                notify();
            }
        }
        let return_to_library = self.return_to_library.get();
        ctx.on_event(move |event| {
            if let Event::Keyboard(key) = event {
                if key.key == Key::Escape {
                    let mut handled = false;
                    state.update(|s| {
                        if return_to_library && s.screen == MiseScreen::MealPlan {
                            s.screen = MiseScreen::Library;
                            handled = true;
                        } else {
                            handled = s.handle_back();
                        }
                    });
                    if handled {
                        return EventPropagation::Stop;
                    }
                }
                let cmd = key.modifiers.meta || key.modifiers.ctrl;
                if cmd {
                    match &key.key {
                        Key::Character(ch) if ch.eq_ignore_ascii_case("f") => {
                            state.update(|s| s.screen = MiseScreen::Library);
                            return EventPropagation::Stop;
                        }
                        Key::Character(ch) if ch.eq_ignore_ascii_case("n") => {
                            state.update(|s| {
                                s.selected_recipe_id = None;
                                s.edit_form = Default::default();
                                s.screen = MiseScreen::EditRecipe;
                            });
                            return EventPropagation::Stop;
                        }
                        Key::Character(ch) if ch.eq_ignore_ascii_case("z") => {
                            state.update(|s| match s.screen {
                                MiseScreen::Shopping => s.undo_shopping_check(),
                                MiseScreen::MealPlan => s.undo_meal_plan_change(),
                                _ => {}
                            });
                            return EventPropagation::Stop;
                        }
                        _ => {}
                    }
                }
            }
            EventPropagation::Continue
        });
        state.with(|snap| self.build_content(snap))
    }
}

impl DesktopApp {
    fn build_content(&self, snap: &MiseUiState) -> WidgetNode {
        if snap.storage_failed {
            return WidgetNode::text(snap.i18n.t("store-read-error"));
        }
        sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();

        let show_fullscreen_onboarding = snap.needs_onboarding()
            && matches!(snap.screen, MiseScreen::Library | MiseScreen::MealPlan);
        let root_dir = map_layout_dir(snap.i18n.layout_dir());

        if show_fullscreen_onboarding {
            let onboarding = views::onboarding_screen(self.state, snap, palette);
            return WidgetNode::container(vec![onboarding]).with_style(Style {
                direction: Some(root_dir),
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Center,
                    gap: 0.0,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.canvas),
                padding: Some(layout.page_insets()),
                overflow_y: Some(Overflow::Auto),
                width_percent: Some(100.0),
                height_percent: Some(100.0),
                ..Style::empty()
            });
        }

        // Distraction-free full-screen CookSession & Pro Paywall hide sidebar & chrome entirely.
        if matches!(snap.screen, MiseScreen::Cooking | MiseScreen::Paywall) {
            let body = if snap.screen == MiseScreen::Cooking {
                views::cook_session_view(self.state, snap, palette, layout)
            } else {
                views::paywall_view(self.state, snap, palette, layout)
            };
            let mut items = Vec::new();
            if let Some(message) = &snap.status_banner {
                items.push(WidgetNode::text(message.clone()).with_style(
                    mise_features::Typography::CALLOUT.with_color(palette.ink_primary),
                ));
            }
            items.push(body);
            return WidgetNode::container(items).with_style(Style {
                direction: Some(root_dir),
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Center,
                    gap: 0.0,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.canvas),
                padding: Some(layout.page_insets()),
                overflow_y: Some(Overflow::Auto),
                width_percent: Some(100.0),
                height_percent: Some(100.0),
                ..Style::empty()
            });
        }

        // Available content width inside the right workspace pane after subtracting sidebar width.
        let content_width = if layout.is_compact() {
            snap.viewport_width
        } else {
            (snap.viewport_width - ControlSize::SIDEBAR_WIDTH).max(480.0)
        };
        let workspace_layout = mise_features::LayoutMetrics::for_viewport_width(content_width);
        let allow_split = !layout.is_compact();

        let main_view = views::render_screen_content_with_chrome(
            self.state,
            snap,
            palette,
            workspace_layout,
            allow_split,
            layout.is_compact(),
        );

        let mut content_children = vec![main_view];
        if !snap.tray_timers.is_empty() {
            // Reserve bottom clearance so the active floating timer tray never occludes content.
            content_children.push(WidgetNode::container(vec![]).with_style(Style {
                height: Some(mise_features::Space::XXL + mise_features::Space::LG),
                width_percent: Some(100.0),
                flex_shrink: Some(0.0),
                ..Style::empty()
            }));
        }

        let content_column = WidgetNode::container(content_children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: workspace_layout.section_gap,
                ..FlexLayout::default()
            })),
            max_width: Some(ControlSize::CONTENT_MAX_WIDTH),
            width_percent: Some(100.0),
            ..Style::empty()
        });

        let scroll_viewport = WidgetNode::container(vec![content_column]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Center,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            overflow_y: Some(Overflow::Auto),
            padding: Some(workspace_layout.page_insets()),
            width_percent: Some(100.0),
            flex_grow: Some(1.0),
            flex_shrink: Some(1.0),
            ..Style::empty()
        });

        let mut workspace_layers = vec![
            toolbar::workspace_toolbar(self.state, snap, palette, workspace_layout),
            scroll_viewport,
        ];
        if !snap.tray_timers.is_empty() {
            workspace_layers.push(views::global_timer_tray(self.state, snap, palette));
        }

        let main_workspace = WidgetNode::container(workspace_layers).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            overflow: Some(Overflow::Clip),
            flex_grow: Some(1.0),
            flex_shrink: Some(1.0),
            flex_basis: Some(0.0),
            height_percent: Some(100.0),
            ..Style::empty()
        });

        let mut root_columns = Vec::new();
        if !layout.is_compact() {
            root_columns.push(sidebar::desktop_sidebar(self.state, snap, palette));
        }
        root_columns.push(main_workspace);

        WidgetNode::container(root_columns).with_style(Style {
            direction: Some(root_dir),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Stretch,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            overflow: Some(Overflow::Clip),
            background_color: Some(palette.canvas),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        })
    }
}
