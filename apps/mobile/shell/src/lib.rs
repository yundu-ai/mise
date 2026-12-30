//! Mise mobile adaptive UI shell:
//! - Compact phones (`< 600pt`): iOS Large Title header + single-column touch flow + pinned 4-Tab bottom bar
//! - Wide tablets / iPad landscape (`>= 600pt`): top segmented navigation + desktop-like two-pane Master-Detail

mod chrome;
#[cfg(test)]
mod tests;

use std::path::Path;

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, LayoutDirection, LayoutMode, Overflow, Position, Style,
};
use ironside_reactivity::Signal;
use mise_core::MiseError;
use mise_features::{
    AnimClockState, ControlSize, EditorialPalette, MiseScreen, MiseUiState, Space, ThemeAppearance,
    demo, sync_mise_theme, views,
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
        if snap.storage_failed {
            return WidgetNode::text(snap.i18n.t("store-read-error"));
        }
        sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();

        let show_fullscreen_onboarding =
            snap.needs_onboarding() && snap.screen == MiseScreen::MealPlan;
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
                padding: Some(Insets::new(
                    snap.safe_area_top + layout.page_margin,
                    layout.page_margin,
                    snap.safe_area_bottom + layout.page_margin,
                    layout.page_margin,
                )),
                overflow_y: Some(Overflow::Auto),
                width_percent: Some(100.0),
                height_percent: Some(100.0),
                ..Style::empty()
            });
        }

        let mut root_layers = vec![screen_scroll_host(snap.screen, self.state, self.anim)];
        let uses_native_ios_tabbar = cfg!(target_os = "ios") && layout.is_compact();
        let is_fullscreen = matches!(snap.screen, MiseScreen::Cooking | MiseScreen::Paywall);
        if !snap.tray_timers.is_empty() && !is_fullscreen {
            let mut tray = views::global_timer_tray(self.state, &snap, palette);
            if uses_native_ios_tabbar {
                let bottom_safe = if snap.safe_area_bottom > 0.0 {
                    snap.safe_area_bottom
                } else {
                    34.0
                };
                tray = WidgetNode::container(vec![tray]).with_style(Style {
                    padding: Some(Insets::new(
                        0.0,
                        0.0,
                        mise_features::ControlSize::TAB_BAR_HEIGHT
                            + bottom_safe
                            + mise_features::Space::SM,
                        0.0,
                    )),
                    width_percent: Some(100.0),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                });
            }
            root_layers.push(tray);
        }
        if layout.is_compact() && !is_fullscreen && !uses_native_ios_tabbar {
            root_layers.push(chrome::bottom_tab_bar(self.state, &snap, palette));
        } else if uses_native_ios_tabbar {
            // Zero-height Position::Absolute sentinel tells Ironside's AppController that this app
            // hosts floating bottom chrome (MiseGlassTabBar), unlocking edge-to-edge bottom bleed.
            root_layers.push(WidgetNode::container(vec![]).with_style(Style {
                position: Some(Position::Absolute),
                inset: Some(Insets {
                    top: None,
                    right: Some(0.0),
                    bottom: Some(0.0),
                    left: Some(0.0),
                }),
                height: Some(0.0),
                ..Style::empty()
            }));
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

/// Gives each screen its own `Component` `TypeId` so switching tabs discards the previous
/// screen's `WidgetId` and resets vertical scroll offset back to `0` instead of stranding
/// shorter views like `InboxSync` scrolled off the top edge.
struct ScreenScrollHost<const SCREEN: usize> {
    state: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
}

impl<const SCREEN: usize> Component for ScreenScrollHost<SCREEN> {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.state.get();
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();

        let mut scroll_children = Vec::new();
        if snap.safe_area_top > 0.0 {
            scroll_children.push(ironside_widget::spacer_px(snap.safe_area_top));
        }
        let is_fullscreen = matches!(snap.screen, MiseScreen::Cooking | MiseScreen::Paywall);
        if !is_fullscreen {
            scroll_children.push(chrome::header_bar(self.state, &snap, palette, layout));
        }
        if !layout.is_compact() && !is_fullscreen {
            scroll_children.push(chrome::tablet_nav_bar(self.state, &snap, palette));
        }
        if let Some(message) = &snap.status_banner {
            scroll_children
                .push(WidgetNode::text(message.clone()).with_style(
                    mise_features::Typography::CALLOUT.with_color(palette.ink_primary),
                ));
        }
        let library = snap.screen == MiseScreen::Library && !snap.collections.is_empty();
        let inbox = snap.screen == MiseScreen::InboxSync;
        if !layout.is_compact() || !(library || inbox) {
            scroll_children.push(views::render_screen_content(
                self.state,
                self.anim,
                &snap,
                palette,
                layout,
                layout.uses_split_detail,
            ));
            return scroll_area(scroll_children, &snap);
        }

        // Keep both pages below the status bar, including during overscroll.
        let scroll_viewport = if inbox {
            let card = views::inbox_and_sync_view(self.state, &snap, palette, layout);
            scroll_area(vec![card], &snap)
        } else {
            scroll_children.push(views::library_search_bar(
                self.state, &snap, palette, layout,
            ));
            scroll_children.push(views::collection_filter_row(self.state, &snap, palette));
            WidgetNode::keyed_component(
                format!("library/{:?}", snap.selected_collection_id),
                CategoryFeed(self.state),
            )
        };
        let m = layout.page_margin;
        let header = WidgetNode::container(scroll_children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::XXS,
                ..Default::default()
            })),
            padding: Some(Insets::new(Space::XS, m, Space::XS, m)),
            width_percent: Some(100.0),
            background_color: Some(palette.canvas),
            ..Style::empty()
        });
        ironside_widget::pinned_header(header, scroll_viewport, 60.0)
    }
}

struct CategoryFeed(Signal<MiseUiState>);

impl Component for CategoryFeed {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.0.get();
        let palette = EditorialPalette::from_current_theme();
        let feed = views::library_feed(self.0, &snap, palette, snap.layout_metrics(), Vec::new());
        scroll_area(vec![feed], &snap)
    }
}

fn scroll_area(mut scroll_children: Vec<WidgetNode>, snap: &MiseUiState) -> WidgetNode {
    let layout = snap.layout_metrics();
    let mut bottom_spacer = 0.0;
    if cfg!(target_os = "ios") && layout.is_compact() && snap.screen != MiseScreen::Cooking {
        // Reserve space inside `content_column` (not `scroll_viewport` padding) so Ironside's
        // `content_extent` counts it: floating TabBar + Home Indicator + breathing room.
        let bottom_safe = if snap.safe_area_bottom > 0.0 {
            snap.safe_area_bottom
        } else {
            34.0
        };
        bottom_spacer +=
            mise_features::ControlSize::TAB_BAR_HEIGHT + bottom_safe + mise_features::Space::LG;
    }
    if !snap.tray_timers.is_empty()
        && !matches!(snap.screen, MiseScreen::Cooking | MiseScreen::Paywall)
    {
        bottom_spacer += mise_features::Space::XXL + mise_features::Space::LG;
    }
    if bottom_spacer > 0.0 {
        scroll_children.push(WidgetNode::container(vec![]).with_style(Style {
            height: Some(bottom_spacer),
            width_percent: Some(100.0),
            flex_shrink: Some(0.0),
            ..Style::empty()
        }));
    }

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

    let mut scroll_viewport = WidgetNode::container(vec![content_column]).with_style(Style {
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
    if let Some(key) = tab_scroll_semantic_key(snap.screen) {
        scroll_viewport = scroll_viewport.with_semantic_key(key);
    }
    scroll_viewport
}
fn tab_scroll_semantic_key(screen: MiseScreen) -> Option<SemanticKey> {
    let raw = match screen {
        MiseScreen::MealPlan => "mise/tab/meal-plan/scroll",
        MiseScreen::Shopping => "mise/tab/shopping/scroll",
        MiseScreen::Library => "mise/tab/library/scroll",
        MiseScreen::InboxSync => "mise/tab/inbox-sync/scroll",
        MiseScreen::RecipeDetail
        | MiseScreen::Cooking
        | MiseScreen::EditRecipe
        | MiseScreen::DraftReview
        | MiseScreen::Paywall => return None,
    };
    SemanticKey::new(raw).ok()
}

fn screen_scroll_host(
    screen: MiseScreen,
    state: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
) -> WidgetNode {
    let wrapped = match screen {
        MiseScreen::Library => WidgetNode::component(ScreenScrollHost::<0> { state, anim }),
        MiseScreen::RecipeDetail => WidgetNode::component(ScreenScrollHost::<1> { state, anim }),
        MiseScreen::Cooking => WidgetNode::component(ScreenScrollHost::<2> { state, anim }),
        MiseScreen::EditRecipe => WidgetNode::component(ScreenScrollHost::<3> { state, anim }),
        MiseScreen::DraftReview => WidgetNode::component(ScreenScrollHost::<4> { state, anim }),
        MiseScreen::MealPlan => WidgetNode::component(ScreenScrollHost::<5> { state, anim }),
        MiseScreen::Shopping => WidgetNode::component(ScreenScrollHost::<6> { state, anim }),
        MiseScreen::InboxSync => WidgetNode::component(ScreenScrollHost::<7> { state, anim }),
        MiseScreen::Paywall => WidgetNode::component(ScreenScrollHost::<8> { state, anim }),
    };
    wrapped.with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: 0.0,
            ..FlexLayout::default()
        })),
        flex_grow: Some(1.0),
        flex_shrink: Some(1.0),
        flex_basis: Some(0.0),
        width_percent: Some(100.0),
        overflow: Some(Overflow::Clip),
        ..Style::empty()
    })
}
