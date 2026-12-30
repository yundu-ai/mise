//! Mobile navigation chrome (iOS 26 Soft-Glass & Warm Stone Material):
//! - Refined Large Title header bar with brand accent & frosted glass circular actions
//! - Floating Liquid Glass capsule 4-Tab bottom bar on Compact phones
//! - Clean top segmented navigation bar on iPad (omitted on full-focus detail screens)

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_features::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Material, MiseIcon, MiseScreen,
    MiseUiState, Radius, Space, TapBox, TapPill, ThemeAppearance, Typography, icon_circle_button,
    mise_brand_symbol, mise_icon_node,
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
        ThemeAppearance::System => MiseIcon::SystemTheme,
    };

    let mut trailing = Vec::new();
    if snap.commerce_preview() {
        trailing.push(icon_circle_button(
            snap.i18n.t("nav-paywall"),
            MiseIcon::Sparkles,
            palette,
            move || {
                sig.update(|s| s.screen = MiseScreen::Paywall);
            },
        ));
    }
    trailing.push(icon_circle_button(
        snap.i18n.t("action-theme"),
        theme_icon,
        palette,
        move || {
            sig.update(|s| s.appearance = s.appearance.cycle());
        },
    ));

    if matches!(
        snap.screen,
        MiseScreen::Library | MiseScreen::MealPlan | MiseScreen::RecipeDetail
    ) {
        trailing.push(icon_circle_button(
            snap.i18n.t("nav-edit-recipe"),
            MiseIcon::Plus,
            palette,
            move || {
                sig.update(|s| {
                    s.selected_recipe_id = None;
                    s.edit_form = Default::default();
                    s.screen = MiseScreen::EditRecipe;
                });
            },
        ));
    }

    let title_text = snap.screen_title();

    let mut leading_items = Vec::new();
    if matches!(snap.screen, MiseScreen::Library | MiseScreen::MealPlan) {
        leading_items.push(mise_brand_symbol(24.0, palette));
    }
    leading_items.push(
        WidgetNode::text(title_text)
            .with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
    );

    let leading = WidgetNode::container(leading_items).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    WidgetNode::container(vec![
        leading,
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
    let back = icon_circle_button(
        i18n.t("action-back"),
        MiseIcon::ChevronLeft,
        palette,
        move || {
            sig.update(|st| st.screen = MiseScreen::Library);
        },
    );

    let edit = TapPill::chip_outlined(
        i18n.t("action-edit"),
        palette.surface_glass,
        palette.ink_primary,
        palette.glass_border,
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

/// Top floating glass segmented navigation bar for wide tablets (iPad portrait & landscape).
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
        .track_color(palette.surface_glass)
        .active_color(palette.accent_terracotta)
        .text_color(palette.ink_secondary)
        .active_text_color(palette.timer_tray_fg)
        .semantic_key(SemanticKey::new("mise/mobile/tablet_nav").expect("valid key"))
        .on_change(move |idx| {
            if let Some(&target) = screens.get(idx) {
                sig.update(|st| st.screen = target);
            }
        });

    WidgetNode::container(vec![WidgetNode::component(pills)]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: 0.0,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Floating Liquid Glass 4-tab capsule bar anchored to the bottom of Compact phone viewports.
pub(super) fn bottom_tab_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let tabs: [(MiseIcon, String, MiseScreen, bool); 4] = [
        (
            MiseIcon::Today,
            i18n.t("nav-today"),
            MiseScreen::MealPlan,
            snap.screen == MiseScreen::MealPlan,
        ),
        (
            MiseIcon::Shopping,
            i18n.t("nav-shopping"),
            MiseScreen::Shopping,
            snap.screen == MiseScreen::Shopping,
        ),
        (
            MiseIcon::Recipes,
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
            let pill_bg = active.then_some(palette.accent_tint);
            TapBox::node(
                move || {
                    WidgetNode::container(vec![
                        mise_icon_node(icon, 20.0, fg),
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
                        min_height: Some(ControlSize::TAB_BAR_HEIGHT - Space::XS),
                        background_color: pill_bg,
                        corner_radius: Some(Radius::PILL),
                        ..Style::empty()
                    })
                },
                Style {
                    flex_grow: Some(1.0),
                    flex_basis: Some(0.0),
                    min_height: Some(ControlSize::TAB_BAR_HEIGHT - Space::XS),
                    corner_radius: Some(Radius::PILL),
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

    let capsule = WidgetNode::container(items)
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::SpaceEvenly,
                cross_align: FlexAlign::Center,
                gap: Space::XXS,
            })),
            background_color: Some(palette.surface_glass),
            border: Some(Material::glass_border(palette)),
            inset_shadow: Some(Material::glass_highlight(palette)),
            box_shadow: Some(Elevation::floating_tray(palette)),
            backdrop_blur: Some(Material::BLUR_CHROME),
            corner_radius: Some(Radius::PILL),
            padding: Some(Insets::all(Space::XXS)),
            width_percent: Some(100.0),
            ..Style::empty()
        })
        .semantics(
            WidgetSemantics::new(
                SemanticKey::new("mise/mobile/bottom_tab_bar").expect("valid key"),
                SemanticRole::TabList,
            )
            .with_label("Mobile Bottom Tab Bar"),
        );

    WidgetNode::container(vec![capsule]).with_style(Style {
        padding: Some(Insets::new(
            Space::XS,
            Space::MD,
            Space::SM + snap.safe_area_bottom,
            Space::MD,
        )),
        width_percent: Some(100.0),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}
