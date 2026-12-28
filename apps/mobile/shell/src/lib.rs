//! Mise mobile adaptive UI shell:
//! - Compact phones (`< 600pt`): iOS Large Title header + single-column touch flow + pinned 4-Tab bottom bar
//! - Wide tablets / iPad landscape (`>= 600pt`): top segmented navigation + desktop-like two-pane Master-Detail

mod chrome;
#[cfg(test)]
mod tests;

use std::path::Path;

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, LayoutDirection, LayoutMode, Overflow, Style,
};
use ironside_reactivity::Signal;
use mise_core::MiseError;
use mise_features::{
    AnimClockState, ControlSize, EditorialPalette, MiseScreen, MiseUiState, ThemeAppearance, demo,
    sync_mise_theme, views,
};
use mise_i18n::{AppLocale, LayoutDir};

fn map_layout_dir(dir: LayoutDir) -> LayoutDirection {
    match dir {
        LayoutDir::Ltr => LayoutDirection::Ltr,
        LayoutDir::Rtl => LayoutDirection::Rtl,
    }
}

/// Root mobile Ironside `Component` shared across iOS, iPadOS, and future Android/HarmonyOS shells.
pub struct MobileApp {
    state: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
}

impl MobileApp {
    pub fn new(state: Signal<MiseUiState>) -> Self {
        Self {
            state,
            anim: Signal::new(AnimClockState::default()),
        }
    }

    pub fn state_signal(&self) -> Signal<MiseUiState> {
        self.state
    }

    pub fn anim_signal(&self) -> Signal<AnimClockState> {
        self.anim
    }

    pub fn open_persistent(
        data_dir: impl AsRef<Path>,
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        let state = MiseUiState::open_persistent(data_dir, viewport_width, appearance)?;
        Ok(Self::new(Signal::new(state)))
    }

    pub fn open_default_persistent(
        viewport_width: f32,
        appearance: ThemeAppearance,
    ) -> Result<Self, MiseError> {
        Self::open_persistent(mise_runtime::default_data_dir(), viewport_width, appearance)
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

impl Component for MobileApp {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.state.get();
        sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();

        let show_fullscreen_onboarding = snap.needs_onboarding()
            && matches!(snap.screen, MiseScreen::Library | MiseScreen::MealPlan);
        let root_dir = map_layout_dir(snap.i18n.layout_dir());

        if show_fullscreen_onboarding {
            let onboarding = views::onboarding_screen(self.state, &snap, palette);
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

        let mut scroll_children = Vec::new();
        if snap.screen != MiseScreen::Cooking {
            scroll_children.push(chrome::header_bar(self.state, &snap, palette, layout));
        }
        if !layout.is_compact() && snap.screen != MiseScreen::Cooking {
            scroll_children.push(chrome::tablet_nav_bar(self.state, &snap, palette));
        }

        // iPad landscape (Expanded+) automatically uses shared two-pane Master-Detail for Library/Detail.
        let main_view = views::render_screen_content(
            self.state,
            self.anim,
            &snap,
            palette,
            layout,
            layout.uses_split_detail,
        );
        scroll_children.push(main_view);

        let content_column = WidgetNode::container(scroll_children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: layout.section_gap,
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
            padding: Some(layout.page_insets()),
            width_percent: Some(100.0),
            flex_grow: Some(1.0),
            flex_shrink: Some(1.0),
            ..Style::empty()
        });

        let mut root_layers = vec![scroll_viewport];
        if !snap.tray_timers.is_empty() && snap.screen != MiseScreen::Cooking {
            root_layers.push(views::global_timer_tray(&snap, palette));
        }
        if layout.is_compact() && snap.screen != MiseScreen::Cooking {
            root_layers.push(chrome::bottom_tab_bar(self.state, &snap, palette));
        }

        WidgetNode::container(root_layers).with_style(Style {
            direction: Some(root_dir),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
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
