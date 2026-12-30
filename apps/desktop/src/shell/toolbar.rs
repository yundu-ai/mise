//! Refined macOS workspace top toolbar with screen title, Grid/Split toggle,
//! contextual Edit button, and compact primary "+ New Recipe" action.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_features::{
    EditorialPalette, LayoutMetrics, MiseIcon, MiseScreen, MiseUiState, Space, TapPill, Typography,
    hairline_bottom, icon_circle_button,
};

pub(super) fn workspace_toolbar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let mut left_items = vec![
        WidgetNode::text(snap.screen_title())
            .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
    ];
    if let Some(banner) = &snap.status_banner {
        if !banner.trim().is_empty() {
            left_items.push(
                WidgetNode::text(banner.clone())
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
            );
        }
    }

    let leading = WidgetNode::container(left_items).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        flex_grow: Some(1.0),
        ..Style::empty()
    });

    let mut trailing = Vec::new();
    if matches!(snap.screen, MiseScreen::Library | MiseScreen::RecipeDetail)
        && layout.uses_split_detail
    {
        let split_active = snap.screen == MiseScreen::RecipeDetail || snap.desktop_split_library;
        trailing.push(icon_circle_button(
            i18n.t(if split_active {
                "desktop-view-grid"
            } else {
                "desktop-view-split"
            }),
            if split_active {
                MiseIcon::Grid
            } else {
                MiseIcon::SplitPane
            },
            palette,
            move || {
                sig.update(|st| {
                    let currently_split =
                        st.screen == MiseScreen::RecipeDetail || st.desktop_split_library;
                    st.desktop_split_library = !currently_split;
                    st.screen = MiseScreen::Library;
                });
            },
        ));
    }

    if snap.screen == MiseScreen::RecipeDetail
        || (snap.screen == MiseScreen::Library && snap.desktop_split_library)
    {
        trailing.push(TapPill::chip_outlined(
            i18n.t("desktop-edit-recipe"),
            palette.surface_glass,
            palette.ink_primary,
            palette.glass_border,
            move || sig.update(|st| st.screen = MiseScreen::EditRecipe),
        ));
    }

    if snap.screen != MiseScreen::EditRecipe {
        trailing.push(TapPill::chip(
            i18n.t("desktop-new-recipe"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| {
                    st.selected_recipe_id = None;
                    st.edit_form = Default::default();
                    st.screen = MiseScreen::EditRecipe;
                });
            },
        ));
    }

    let trailing_row = WidgetNode::container(trailing).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_shrink: Some(0.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![leading, trailing_row]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        background_color: Some(palette.canvas),
        border_sides: Some(hairline_bottom(palette)),
        padding: Some(Insets::new(
            Space::SM,
            layout.page_margin,
            Space::SM,
            layout.page_margin,
        )),
        width_percent: Some(100.0),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}
