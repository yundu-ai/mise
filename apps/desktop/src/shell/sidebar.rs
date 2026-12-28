//! Persistent editorial desktop left sidebar with primary navigation, collection quick-filters,
//! new-recipe primary action, and Light/Dark appearance switch.

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};
use ironside_reactivity::Signal;
use mise_features::{
    ControlSize, EditorialPalette, MiseScreen, MiseUiState, PrimaryCta, Radius, Space, TapBox,
    TapPill, ThemeAppearance, Typography, hairline_right,
};
use mise_i18n::{AppLocale, LocalePreference};

pub(super) fn desktop_sidebar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let brand = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("app-name"))
            .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("desktop-subtitle"))
            .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        padding: Some(Insets::new(Space::XXS, Space::XS, Space::SM, Space::XS)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let draft_count = snap.pending_drafts.len();
    let draft_label = if draft_count > 0 {
        i18n.t_count("desktop-nav-drafts-count", draft_count as i64)
    } else {
        i18n.t("desktop-nav-drafts")
    };

    let nav_items: [(&str, String, MiseScreen, bool); 5] = [
        (
            "◷",
            i18n.t("nav-today"),
            MiseScreen::MealPlan,
            snap.screen == MiseScreen::MealPlan,
        ),
        (
            "✓",
            i18n.t("nav-shopping"),
            MiseScreen::Shopping,
            snap.screen == MiseScreen::Shopping,
        ),
        (
            "▤",
            i18n.t("desktop-nav-library"),
            MiseScreen::Library,
            matches!(
                snap.screen,
                MiseScreen::Library | MiseScreen::RecipeDetail | MiseScreen::EditRecipe
            ),
        ),
        (
            "⇣",
            i18n.t("desktop-nav-inbox-sync"),
            MiseScreen::InboxSync,
            snap.screen == MiseScreen::InboxSync,
        ),
        (
            "✦",
            draft_label,
            MiseScreen::DraftReview,
            snap.screen == MiseScreen::DraftReview,
        ),
    ];

    let nav_nodes: Vec<WidgetNode> = nav_items
        .into_iter()
        .map(|(icon, label, target, active)| {
            sidebar_nav_item(icon, label, active, palette, move || {
                sig.update(|st| st.screen = target);
            })
        })
        .collect();

    let nav_section = WidgetNode::container(nav_nodes).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut top_sections = vec![brand, nav_section];

    if !snap.collections.is_empty() {
        let mut col_rows = vec![
            WidgetNode::text(i18n.t("desktop-collections-heading"))
                .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
        ];
        let all_active = snap.selected_collection_id.is_none()
            && matches!(snap.screen, MiseScreen::Library | MiseScreen::RecipeDetail);
        col_rows.push(sidebar_collection_row(
            i18n.t_count("desktop-all-recipes", snap.recipes.len() as i64),
            all_active,
            palette,
            move || {
                sig.update(|st| {
                    st.selected_collection_id = None;
                    st.screen = MiseScreen::Library;
                });
            },
        ));
        for col in &snap.collections {
            let cid = col.id;
            let active = snap.selected_collection_id == Some(cid)
                && matches!(snap.screen, MiseScreen::Library | MiseScreen::RecipeDetail);
            col_rows.push(sidebar_collection_row(
                col.name.clone(),
                active,
                palette,
                move || {
                    sig.update(|st| {
                        st.selected_collection_id = Some(cid);
                        st.screen = MiseScreen::Library;
                    });
                },
            ));
        }

        top_sections.push(WidgetNode::container(col_rows).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::XXS,
                ..FlexLayout::default()
            })),
            padding: Some(Insets::new(Space::SM, 0.0, 0.0, 0.0)),
            width_percent: Some(100.0),
            ..Style::empty()
        }));
    }

    let upper_scroll = WidgetNode::container(top_sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        overflow_y: Some(Overflow::Auto),
        flex_grow: Some(1.0),
        flex_shrink: Some(1.0),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let theme_label = match snap.appearance {
        ThemeAppearance::Light => i18n.t("desktop-theme-to-dark"),
        ThemeAppearance::WarmCharcoalDark => i18n.t("desktop-theme-to-light"),
        ThemeAppearance::System => i18n.t("desktop-theme-system"),
    };

    let next_pref = match snap.locale_preference {
        LocalePreference::System => LocalePreference::Explicit(AppLocale::ZhCn),
        LocalePreference::Explicit(AppLocale::ZhCn) => LocalePreference::Explicit(AppLocale::EnUs),
        LocalePreference::Explicit(AppLocale::EnUs) => LocalePreference::System,
    };
    let lang_label = match snap.locale_preference {
        LocalePreference::System => {
            i18n.t_one("lang-effective-hint", "locale", i18n.locale().native_name())
        }
        LocalePreference::Explicit(loc) => loc.native_name().to_string(),
    };

    let footer_actions = WidgetNode::container(vec![
        PrimaryCta::node(
            i18n.t("desktop-new-recipe"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| {
                    st.selected_recipe_id = None;
                    st.edit_form.title.clear();
                    st.edit_form.notes.clear();
                    st.screen = MiseScreen::EditRecipe;
                });
            },
        ),
        TapPill::outlined(
            lang_label,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || sig.update(|st| st.set_locale_preference(next_pref)),
        ),
        TapPill::outlined(
            theme_label,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || sig.update(|st| st.appearance = st.appearance.cycle()),
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        padding: Some(Insets::new(Space::SM, 0.0, 0.0, 0.0)),
        width_percent: Some(100.0),
        flex_shrink: Some(0.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![upper_scroll, footer_actions])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            background_color: Some(palette.surface),
            border_sides: Some(hairline_right(palette)),
            padding: Some(Insets::all(Space::MD)),
            width: Some(ControlSize::SIDEBAR_WIDTH),
            height_percent: Some(100.0),
            flex_shrink: Some(0.0),
            ..Style::empty()
        })
        .semantics(
            WidgetSemantics::new(
                SemanticKey::new("mise/desktop/sidebar").expect("valid key"),
                SemanticRole::Nav,
            )
            .with_label("Desktop Sidebar"),
        )
}

fn sidebar_nav_item(
    icon: &str,
    label: String,
    active: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    let icon = icon.to_string();
    let fg = if active {
        palette.accent_terracotta
    } else {
        palette.ink_primary
    };
    let bg = if active {
        Some(palette.surface_muted)
    } else {
        None
    };

    TapBox::node(
        move || {
            WidgetNode::container(vec![
                WidgetNode::text(icon.clone()).with_style(Typography::TITLE_SM.with_color(fg)),
                WidgetNode::text(label.clone())
                    .with_style(Typography::CALLOUT_STRONG.with_color(fg)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Center,
                    gap: Space::SM,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        },
        Style {
            background_color: bg,
            corner_radius: Some(Radius::MD),
            padding: Some(Insets::new(Space::XS, Space::SM, Space::XS, Space::SM)),
            min_height: Some(ControlSize::SIDEBAR_ITEM_HEIGHT),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        on_tap,
    )
}

fn sidebar_collection_row(
    label: String,
    active: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    let fg = if active {
        palette.accent_terracotta
    } else {
        palette.ink_secondary
    };
    TapBox::node(
        move || WidgetNode::text(label.clone()).with_style(Typography::CALLOUT.with_color(fg)),
        Style {
            background_color: active.then_some(palette.surface_muted),
            corner_radius: Some(Radius::SM),
            padding: Some(Insets::new(Space::XS, Space::SM, Space::XS, Space::SM)),
            min_height: Some(ControlSize::SIDEBAR_ITEM_HEIGHT),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        on_tap,
    )
}
