//! Dedicated full-screen <= 3-step `KitchenProfile` onboarding with Mise "鲜 m" brand lockup
//! and borderless soft-glass selection cards (zero nav chrome, zero ads).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style,
};
use ironside_reactivity::Signal;
use mise_core::CookingRole;
use mise_i18n::I18nContext;
use mise_ui::{DotMeter, DotState, OptionTiles, TileOption};

use crate::brand::mise_brand_lockup;
use crate::controls::{PrimaryCta, TapBox, TapPill};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, Elevation, Material, Radius, Space, Typography};

pub fn onboarding_screen(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let step = snap.onboarding_step.min(2);
    let (headline, subtitle) = match step {
        0 => (
            i18n.t("onboarding-step0-title"),
            i18n.t("onboarding-step0-subtitle"),
        ),
        1 => (
            i18n.t("onboarding-step1-title"),
            i18n.t("onboarding-step1-subtitle"),
        ),
        _ => (
            i18n.t("onboarding-step2-title"),
            i18n.t("onboarding-step2-subtitle"),
        ),
    };

    let skip_label = i18n.t("action-skip");
    let skip_btn = TapBox::node(
        move || {
            WidgetNode::text(skip_label.clone())
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary))
        },
        Style {
            padding: Some(Insets::new(Space::XS, Space::SM, Space::XS, Space::SM)),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: 0.0,
                ..FlexLayout::default()
            })),
            ..Style::empty()
        },
        move || sig.update(MiseUiState::skip_onboarding),
    );

    let brand_row = WidgetNode::container(vec![mise_brand_lockup(28.0, palette), skip_btn])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::SpaceBetween,
                cross_align: FlexAlign::Center,
                gap: Space::SM,
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        });

    let dots: Vec<DotState> = (0..3u8)
        .map(|idx| {
            if idx < step {
                DotState::Filled
            } else if idx == step {
                DotState::Accent
            } else {
                DotState::Empty
            }
        })
        .collect();
    let progress_bar = WidgetNode::component(
        DotMeter::new(dots)
            .dot_size(Space::SM)
            .gap(Space::XS)
            .filled_color(palette.accent_terracotta)
            .accent_color(palette.accent_sage)
            .empty_color(palette.divider)
            .semantic_key(SemanticKey::new("mise/onboarding/progress").expect("valid key")),
    );

    let header = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("onboarding-eyebrow"))
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
        WidgetNode::text(headline).with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
        WidgetNode::text(subtitle).with_style(Typography::BODY.with_color(palette.ink_secondary)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let cur_role = snap.kitchen_profile.role;
    let cur_size = snap.kitchen_profile.household_size;
    let cur_tags = &snap.kitchen_profile.dietary_tags;

    let options: Vec<WidgetNode> = match step {
        0 => vec![
            option_card(
                "01",
                &i18n.t("onboarding-role-family-title"),
                &i18n.t("onboarding-role-family-desc"),
                cur_role == CookingRole::FamilyPlanner,
                palette,
                move || sig.update(|st| st.kitchen_profile.role = CookingRole::FamilyPlanner),
            ),
            option_card(
                "02",
                &i18n.t("onboarding-role-solo-title"),
                &i18n.t("onboarding-role-solo-desc"),
                cur_role == CookingRole::SoloCook,
                palette,
                move || sig.update(|st| st.kitchen_profile.role = CookingRole::SoloCook),
            ),
            option_card(
                "03",
                &i18n.t("onboarding-role-geek-title"),
                &i18n.t("onboarding-role-geek-desc"),
                cur_role == CookingRole::GeekBuilder,
                palette,
                move || {
                    sig.update(|st| {
                        st.kitchen_profile.role = CookingRole::GeekBuilder;
                        st.kitchen_profile.developer_mode_enabled = true;
                    });
                },
            ),
        ],
        1 => {
            let sizes: [u8; 4] = [1, 2, 4, 6];
            let selected_idx = match cur_size {
                1 => 0,
                2 => 1,
                3 | 4 => 2,
                _ => 3,
            };
            let tile_options = vec![
                TileOption::new(i18n.t("onboarding-size-1-title"))
                    .subtitle(i18n.t("onboarding-size-1-desc"))
                    .glyph("1"),
                TileOption::new(i18n.t("onboarding-size-2-title"))
                    .subtitle(i18n.t("onboarding-size-2-desc"))
                    .glyph("2"),
                TileOption::new(i18n.t("onboarding-size-4-title"))
                    .subtitle(i18n.t("onboarding-size-4-desc"))
                    .glyph("4"),
                TileOption::new(i18n.t("onboarding-size-6-title"))
                    .subtitle(i18n.t("onboarding-size-6-desc"))
                    .glyph("6+"),
            ];
            vec![WidgetNode::component(
                OptionTiles::new(tile_options, Signal::new(selected_idx))
                    .columns(2)
                    .tile_size(Space::XXL * 2.0 + Space::MD)
                    .accent_color(palette.accent_terracotta)
                    .semantic_key(
                        SemanticKey::new("mise/onboarding/household_size").expect("valid key"),
                    )
                    .on_change(move |idx| {
                        if let Some(&size) = sizes.get(idx) {
                            sig.update(|st| st.kitchen_profile.household_size = size);
                        }
                    }),
            )]
        }
        _ => vec![tag_selector(
            sig,
            cur_tags,
            &[
                "onboarding-tag-weeknight",
                "onboarding-tag-mild",
                "onboarding-tag-light",
                "onboarding-tag-seafood",
                "onboarding-tag-peanut",
                "onboarding-tag-airfryer",
            ],
            i18n,
            palette,
        )],
    };

    let options_stack = WidgetNode::container(options).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        flex_grow: Some(1.0),
        ..Style::empty()
    });

    let cta_label = if step < 2 {
        i18n.t("onboarding-cta-continue")
    } else {
        i18n.t("onboarding-cta-start")
    };
    let cta = PrimaryCta::node(
        cta_label,
        palette.accent_terracotta,
        palette.timer_tray_fg,
        move || {
            sig.update(|st| {
                if st.onboarding_step < 2 {
                    st.onboarding_step += 1;
                } else {
                    st.complete_onboarding();
                }
            });
        },
    );

    WidgetNode::container(vec![brand_row, progress_bar, header, options_stack, cta]).with_style(
        Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::LG,
                ..FlexLayout::default()
            })),
            padding: Some(Insets::new(Space::SM, 0.0, Space::LG, 0.0)),
            max_width: Some(ControlSize::READING_MAX_WIDTH),
            width_percent: Some(100.0),
            flex_grow: Some(1.0),
            ..Style::empty()
        },
    )
}

fn option_card(
    badge: &str,
    title: &str,
    desc: &str,
    selected: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    let badge = badge.to_string();
    let title = title.to_string();
    let desc = desc.to_string();
    TapBox::node(
        move || {
            let icon_box = WidgetNode::container(vec![WidgetNode::text(badge.clone()).with_style(
                Typography::CALLOUT_STRONG.with_color(if selected {
                    palette.timer_tray_fg
                } else {
                    palette.ink_primary
                }),
            )])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::Center,
                    cross_align: FlexAlign::Center,
                    gap: 0.0,
                })),
                background_color: Some(if selected {
                    palette.accent_terracotta
                } else {
                    palette.surface_muted
                }),
                corner_radius: Some(Radius::MD),
                width: Some(ControlSize::TOUCH_MIN_HEIGHT),
                height: Some(ControlSize::TOUCH_MIN_HEIGHT),
                flex_shrink: Some(0.0),
                ..Style::empty()
            });

            let text_col = WidgetNode::container(vec![
                WidgetNode::text(title.clone())
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(desc.clone())
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                flex_grow: Some(1.0),
                ..Style::empty()
            });

            let mut row = vec![icon_box, text_col];
            if selected {
                row.push(mise_icon_node(
                    MiseIcon::Check,
                    20.0,
                    palette.accent_terracotta,
                ));
            }

            WidgetNode::container(row).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Center,
                    gap: Space::MD,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        },
        Style {
            background_color: Some(if selected {
                palette.surface
            } else {
                palette.surface_glass
            }),
            border: Some(if selected {
                Border {
                    width: 2.0,
                    color: palette.accent_terracotta,
                    style: BorderStyle::Solid,
                }
            } else {
                Material::glass_border(palette)
            }),
            box_shadow: Some(Elevation::card(palette)),
            corner_radius: Some(Radius::XL),
            padding: Some(Insets::all(Space::MD)),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        on_tap,
    )
}

fn tag_selector(
    sig: Signal<MiseUiState>,
    selected_tags: &[String],
    preset_keys: &[&str],
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let pills = preset_keys
        .iter()
        .map(|&key| {
            let label = i18n.t(key);
            let active = selected_tags.iter().any(|t| t == &label);
            let tag_str = label.clone();
            if active {
                TapPill::chip(
                    format!("✓ {label}"),
                    palette.accent_terracotta,
                    palette.timer_tray_fg,
                    move || {
                        sig.update(|st| st.kitchen_profile.dietary_tags.retain(|t| t != &tag_str));
                    },
                )
            } else {
                TapPill::chip_outlined(
                    label,
                    palette.surface_glass,
                    palette.ink_primary,
                    palette.glass_border,
                    move || {
                        sig.update(|st| {
                            if !st
                                .kitchen_profile
                                .dietary_tags
                                .iter()
                                .any(|t| t == &tag_str)
                            {
                                st.kitchen_profile.dietary_tags.push(tag_str.clone());
                            }
                        });
                    },
                )
            }
        })
        .collect();

    WidgetNode::container(pills).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
