//! Compact desktop top workspace toolbar with screen title, Grid/Split mode switch,
//! and contextual edit/back controls.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_features::{
    EditorialPalette, LayoutMetrics, MiseScreen, MiseUiState, Space, TapPill, Typography,
    hairline_bottom,
};

pub(super) fn workspace_toolbar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let mut left_items = vec![
        WidgetNode::text(snap.screen.title(i18n))
            .with_style(Typography::TITLE_MD.with_color(palette.ink_primary)),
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
        trailing.push(TapPill::outlined(
            if split_active {
                i18n.t("desktop-view-grid")
            } else {
                i18n.t("desktop-view-split")
            },
            palette.surface,
            palette.ink_primary,
            palette.divider,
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
        trailing.push(TapPill::outlined(
            i18n.t("desktop-edit-recipe"),
            palette.surface,
            palette.accent_terracotta,
            palette.divider,
            move || sig.update(|st| st.screen = MiseScreen::EditRecipe),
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
