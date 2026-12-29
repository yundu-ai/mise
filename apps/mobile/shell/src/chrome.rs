//! Mobile navigation chrome:
//! - iOS Large Title header bar (and compact Detail back/edit header)
//! - Pinned 4-Tab bottom bar on Compact phones
//! - Top segmented navigation bar on iPad / wide tablets

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::Divider;
use mise_features::{
    ControlSize, EditorialPalette, LayoutMetrics, MiseIcon, MiseScreen, MiseUiState, Space, TapBox,
    TapPill, ThemeAppearance, Typography, hairline_top, icon_circle_button, icon_node,
};
use mise_ui::inputs::{SegmentStyle, SegmentedPills};

pub(super) fn header_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    if snap.screen == MiseScreen::RecipeDetail && !layout.uses_split_detail {
        return detail_nav_bar(sig, &snap.i18n, palette);
    }

    let theme_icon = match snap.appearance {
        ThemeAppearance::Light => MiseIcon::Moon,
        ThemeAppearance::WarmCharcoalDark => MiseIcon::Sun,
        ThemeAppearance::System => MiseIcon::Contrast,
    };

    let mut trailing = vec![icon_circle_button(theme_icon, palette, move || {
        sig.update(|s| s.appearance = s.appearance.cycle());
    })];

    if matches!(
        snap.screen,
        MiseScreen::Library | MiseScreen::MealPlan | MiseScreen::RecipeDetail
    ) {
        trailing.push(icon_circle_button(MiseIcon::Plus, palette, move || {
            sig.update(|s| {
                // The editor seeds its fields from the current selection, so "+" must detach the
                // selected recipe first or saving would overwrite it instead of creating a new one.
                s.selected_recipe_id = None;
                s.edit_form.title.clear();
                s.edit_form.notes.clear();
                s.screen = MiseScreen::EditRecipe;
            });
        }));
    }

    WidgetNode::container(vec![
        WidgetNode::text(snap.screen_title())
            .with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
        WidgetNode::container(trailing).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::XS,
                ..FlexLayout::default()
            })),
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        width_percent: Some(100.0),
        padding: Some(Insets::new(Space::XXS, 0.0, Space::XS, 0.0)),
        ..Style::empty()
    })
}

fn detail_nav_bar(
    sig: Signal<MiseUiState>,
    i18n: &mise_i18n::I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let back_label = i18n.t("mobile-back");
    let back = TapBox::node(
        move || {
            WidgetNode::text(back_label.clone())
                .with_style(Typography::TITLE_SM.with_color(palette.accent_terracotta))
        },
        Style {
            padding: Some(Insets::new(Space::XS, Space::SM, Space::XS, 0.0)),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::XXS,
                ..FlexLayout::default()
            })),
            ..Style::empty()
        },
        move || sig.update(|st| st.screen = MiseScreen::Library),
    );

    let edit = TapPill::outlined(
        i18n.t("action-edit"),
        palette.surface,
        palette.ink_primary,
        palette.divider,
        move || sig.update(|st| st.screen = MiseScreen::EditRecipe),
    );

    WidgetNode::container(vec![back, edit]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Top navigation bar for wide tablets (iPad portrait & landscape).
pub(super) fn tablet_nav_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let screens = [
        MiseScreen::MealPlan,
        MiseScreen::Shopping,
        MiseScreen::Library,
        MiseScreen::InboxSync,
        MiseScreen::DraftReview,
    ];
    let i18n = &snap.i18n;
    let labels = vec![
        i18n.t("nav-today"),
        i18n.t("nav-shopping"),
        i18n.t("nav-recipes"),
        i18n.t("nav-inbox"),
        i18n.t("mobile-nav-drafts"),
    ];
    let active_idx = match snap.screen {
        MiseScreen::RecipeDetail | MiseScreen::EditRecipe => 2,
        other => screens.iter().position(|&s| s == other).unwrap_or(0),
    };
    let selected = Signal::new(active_idx);
    let pills = SegmentedPills::new(labels, selected)
        .style(SegmentStyle::Track)
        .track_color(palette.surface_muted)
        .active_color(palette.accent_terracotta)
        .text_color(palette.ink_secondary)
        .active_text_color(palette.timer_tray_fg)
        .semantic_key(SemanticKey::new("mise/mobile/tablet_nav").expect("valid key"))
        .on_change(move |idx| {
            if let Some(&target) = screens.get(idx) {
                sig.update(|st| st.screen = target);
            }
        });

    WidgetNode::container(vec![
        WidgetNode::component(pills),
        WidgetNode::component(Divider::horizontal()),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Pinned iOS-style 4-tab bottom navigation bar anchored to the bottom of Compact phone viewports.
pub(super) fn bottom_tab_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let tabs: [(MiseIcon, String, MiseScreen, bool); 4] = [
        (
            MiseIcon::Clock,
            i18n.t("nav-today"),
            MiseScreen::MealPlan,
            snap.screen == MiseScreen::MealPlan,
        ),
        (
            MiseIcon::Basket,
            i18n.t("nav-shopping"),
            MiseScreen::Shopping,
            snap.screen == MiseScreen::Shopping,
        ),
        (
            MiseIcon::Book,
            i18n.t("nav-recipes"),
            MiseScreen::Library,
            matches!(
                snap.screen,
                MiseScreen::Library | MiseScreen::RecipeDetail | MiseScreen::EditRecipe
            ),
        ),
        (
            MiseIcon::Inbox,
            i18n.t("nav-inbox"),
            MiseScreen::InboxSync,
            matches!(snap.screen, MiseScreen::InboxSync | MiseScreen::DraftReview),
        ),
    ];

    let items: Vec<WidgetNode> = tabs
        .into_iter()
        .map(|(icon, label, target, active)| {
            let fg = if active {
                palette.accent_terracotta
            } else {
                palette.ink_secondary
            };
            let label = label.to_string();
            TapBox::node(
                move || {
                    WidgetNode::container(vec![
                        icon_node(icon, fg, 22.0),
                        WidgetNode::text(label.clone())
                            .with_style(Typography::CAPTION.with_color(fg)),
                    ])
                    .with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Column,
                            main_align: FlexAlign::Center,
                            cross_align: FlexAlign::Center,
                            gap: Space::XXS,
                        })),
                        width_percent: Some(100.0),
                        ..Style::empty()
                    })
                },
                Style {
                    flex_grow: Some(1.0),
                    flex_basis: Some(0.0),
                    min_height: Some(ControlSize::TAB_BAR_HEIGHT),
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        main_align: FlexAlign::Center,
                        cross_align: FlexAlign::Center,
                        gap: 0.0,
                    })),
                    ..Style::empty()
                },
                move || sig.update(|st| st.screen = target),
            )
        })
        .collect();

    WidgetNode::container(items)
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::SpaceEvenly,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            background_color: Some(palette.surface),
            border_sides: Some(hairline_top(palette)),
            padding: Some(Insets::new(Space::XXS, Space::XS, Space::SM, Space::XS)),
            width_percent: Some(100.0),
            flex_shrink: Some(0.0),
            ..Style::empty()
        })
        .semantics(
            WidgetSemantics::new(
                SemanticKey::new("mise/mobile/bottom_tab_bar").expect("valid key"),
                SemanticRole::TabList,
            )
            .with_label("Mobile Bottom Tab Bar"),
        )
}
