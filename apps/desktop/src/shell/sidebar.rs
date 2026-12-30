//! Native macOS-inspired warm-stone desktop sidebar:
//! - "鲜 m" horizontal vector brand lockup at top
//! - Clean glass-pill active navigation + count badge for pending drafts
//! - Collection filters + subtle Mise Pro upgrade card + compact bottom utility icon bar

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};
use ironside_reactivity::Signal;
use mise_core::EntitlementTier;
use mise_features::{
    ControlSize, EditorialPalette, Elevation, Material, MiseIcon, MiseScreen, MiseUiState, Radius,
    Space, TapBox, ThemeAppearance, Typography, hairline_right, hairline_top, mise_brand_lockup,
    mise_icon_node,
};
use mise_i18n::{AppLocale, LocalePreference};

pub(super) fn desktop_sidebar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let brand = WidgetNode::container(vec![mise_brand_lockup(28.0, palette)]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        padding: Some(Insets::new(Space::XS, Space::SM, Space::MD, Space::SM)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let draft_count = snap.pending_drafts.len();
    let nav_items: [(MiseIcon, String, MiseScreen, bool, Option<usize>); 5] = [
        (
            MiseIcon::Today,
            i18n.t("nav-today"),
            MiseScreen::MealPlan,
            snap.screen == MiseScreen::MealPlan,
            None,
        ),
        (
            MiseIcon::Shopping,
            i18n.t("nav-shopping"),
            MiseScreen::Shopping,
            snap.screen == MiseScreen::Shopping,
            None,
        ),
        (
            MiseIcon::Recipes,
            i18n.t("desktop-nav-library"),
            MiseScreen::Library,
            matches!(
                snap.screen,
                MiseScreen::Library | MiseScreen::RecipeDetail | MiseScreen::EditRecipe
            ),
            None,
        ),
        (
            MiseIcon::Inbox,
            i18n.t("desktop-nav-inbox-sync"),
            MiseScreen::InboxSync,
            snap.screen == MiseScreen::InboxSync,
            None,
        ),
        (
            MiseIcon::Drafts,
            i18n.t("desktop-nav-drafts"),
            MiseScreen::DraftReview,
            snap.screen == MiseScreen::DraftReview,
            (draft_count > 0).then_some(draft_count),
        ),
    ];

    let nav_section = WidgetNode::container(
        nav_items
            .into_iter()
            .map(|(icon, label, target, active, badge)| {
                sidebar_nav_item(icon, label, active, badge, palette, move || {
                    sig.update(|st| st.screen = target);
                })
            })
            .collect(),
    )
    .with_style(Style {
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
            WidgetNode::container(vec![
                WidgetNode::text(i18n.t("desktop-collections-heading"))
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                padding: Some(Insets::new(Space::XXS, Space::SM, Space::XXS, Space::SM)),
                ..Style::empty()
            }),
        ];
        let all_active = snap.selected_collection_id.is_none()
            && matches!(snap.screen, MiseScreen::Library | MiseScreen::RecipeDetail);
        col_rows.push(sidebar_collection_row(
            i18n.t_count("desktop-all-recipes", snap.recipes.len() as i64),
            all_active,
            palette,
            move || {
                sig.update(|st| {
                    st.library_limit = MiseUiState::LIBRARY_BATCH;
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
                        st.library_limit = MiseUiState::LIBRARY_BATCH;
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

    let pro_card = snap
        .commerce_preview()
        .then(|| pro_sidebar_card(sig, snap, palette));

    let theme_icon = match snap.appearance {
        ThemeAppearance::Light => MiseIcon::Moon,
        ThemeAppearance::WarmCharcoalDark => MiseIcon::Sun,
        ThemeAppearance::System => MiseIcon::SystemTheme,
    };
    let next_pref = match snap.locale_preference {
        LocalePreference::System => LocalePreference::Explicit(AppLocale::ZhCn),
        LocalePreference::Explicit(AppLocale::ZhCn) => LocalePreference::Explicit(AppLocale::EnUs),
        LocalePreference::Explicit(AppLocale::EnUs) => LocalePreference::System,
    };
    let lang_short = if i18n.is_zh() { "中" } else { "EN" };

    let utility_bar = WidgetNode::container(vec![
        utility_chip(
            MiseIcon::Globe,
            Some(lang_short.to_string()),
            palette,
            move || {
                sig.update(|st| st.set_locale_preference(next_pref));
            },
        ),
        utility_chip(theme_icon, None, palette, move || {
            sig.update(|st| st.appearance = st.appearance.cycle());
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
        })),
        border_sides: Some(hairline_top(palette)),
        padding: Some(Insets::new(Space::SM, Space::XXS, 0.0, Space::XXS)),
        width_percent: Some(100.0),
        flex_shrink: Some(0.0),
        ..Style::empty()
    });

    let footer = WidgetNode::container(pro_card.into_iter().chain([utility_bar]).collect())
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });

    WidgetNode::container(vec![upper_scroll, footer])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            background_color: Some(palette.surface_sidebar),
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

fn pro_sidebar_card(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let is_pro = matches!(snap.entitlement, EntitlementTier::Pro { .. });
    let title = if is_pro {
        i18n.t("sidebar-pro-active")
    } else {
        i18n.t("sidebar-pro-title")
    };
    let desc = i18n.t("sidebar-pro-desc");

    TapBox::node(
        move || {
            let mut rows = vec![
                WidgetNode::container(vec![
                    mise_icon_node(MiseIcon::Sparkles, 16.0, palette.accent_terracotta),
                    WidgetNode::text(title.clone())
                        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary)),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
                        ..FlexLayout::default()
                    })),
                    ..Style::empty()
                }),
            ];
            if !is_pro {
                rows.push(
                    WidgetNode::text(desc.clone())
                        .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                );
            }
            WidgetNode::container(rows).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        },
        Style {
            background_color: Some(palette.surface_glass),
            border: Some(Material::glass_border(palette)),
            inset_shadow: Some(Material::glass_highlight(palette)),
            backdrop_blur: Some(Material::BLUR_GLASS),
            corner_radius: Some(Radius::MD),
            padding: Some(Insets::all(Space::SM)),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || sig.update(|st| st.screen = MiseScreen::Paywall),
    )
}

fn utility_chip(
    icon: MiseIcon,
    label: Option<String>,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    TapBox::node(
        move || {
            let mut items = vec![mise_icon_node(icon, 16.0, palette.ink_secondary)];
            if let Some(text) = &label {
                items.push(
                    WidgetNode::text(text.clone())
                        .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                );
            }
            WidgetNode::container(items).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::Center,
                    cross_align: FlexAlign::Center,
                    gap: Space::XXS,
                })),
                ..Style::empty()
            })
        },
        Style {
            background_color: Some(palette.surface_glass),
            border: Some(Material::glass_border(palette)),
            corner_radius: Some(Radius::PILL),
            padding: Some(Insets::new(Space::XS, Space::SM, Space::XS, Space::SM)),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            ..Style::empty()
        },
        on_tap,
    )
}

fn sidebar_nav_item(
    icon: MiseIcon,
    label: String,
    active: bool,
    badge: Option<usize>,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    let fg = if active {
        palette.accent_terracotta
    } else {
        palette.ink_primary
    };
    let icon_fg = if active {
        palette.accent_terracotta
    } else {
        palette.ink_secondary
    };

    TapBox::node(
        move || {
            let leading = WidgetNode::container(vec![
                mise_icon_node(icon, 18.0, icon_fg),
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
                flex_grow: Some(1.0),
                ..Style::empty()
            });

            let mut row = vec![leading];
            if let Some(count) = badge {
                row.push(
                    WidgetNode::container(vec![
                        WidgetNode::text(count.to_string())
                            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
                    ])
                    .with_style(Style {
                        background_color: Some(palette.accent_tint),
                        corner_radius: Some(Radius::PILL),
                        padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
                        ..Style::empty()
                    }),
                );
            }

            WidgetNode::container(row).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::XS,
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        },
        Style {
            background_color: active.then_some(palette.surface_glass),
            border: active.then(|| Material::glass_border(palette)),
            box_shadow: active.then(|| Elevation::card(palette)),
            inset_shadow: active.then(|| Material::glass_highlight(palette)),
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
        palette.ink_primary
    } else {
        palette.ink_secondary
    };
    TapBox::node(
        move || WidgetNode::text(label.clone()).with_style(Typography::CALLOUT.with_color(fg)),
        Style {
            background_color: active.then_some(palette.surface_glass),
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
