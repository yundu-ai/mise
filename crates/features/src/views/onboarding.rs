//! Dedicated full-screen <= 3-step `KitchenProfile` onboarding (zero nav chrome, zero ads).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style,
};
use ironside_reactivity::Signal;
use mise_core::CookingRole;
use mise_i18n::I18nContext;

use crate::controls::{PrimaryCta, TapBox, TapPill, card_border};
use crate::icons::{MiseIcon, icon_node};
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, Radius, Space, Typography};

/// Leading badge of an onboarding option card: a vector role icon or a numeric portion label.
#[derive(Clone, Copy)]
enum Badge {
    Icon(MiseIcon),
    Label(&'static str),
}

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

    let progress_bar = WidgetNode::container(
        (0..3u8)
            .map(|idx| {
                WidgetNode::container(vec![]).with_style(Style {
                    background_color: Some(if idx <= step {
                        palette.accent_terracotta
                    } else {
                        palette.surface_muted
                    }),
                    corner_radius: Some(Radius::PILL),
                    height: Some(Space::XXS),
                    flex_grow: Some(1.0),
                    ..Style::empty()
                })
            })
            .collect(),
    )
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_grow: Some(1.0),
        ..Style::empty()
    });

    let skip_label = i18n.t("action-skip");
    let skip_btn = TapBox::node(
        move || {
            WidgetNode::text(skip_label.clone())
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary))
        },
        Style {
            padding: Some(Insets::new(Space::XS, 0.0, Space::XS, Space::MD)),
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

    let top_row = WidgetNode::container(vec![progress_bar, skip_btn]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let header = WidgetNode::container(vec![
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
                Badge::Icon(MiseIcon::Home),
                &i18n.t("onboarding-role-family-title"),
                &i18n.t("onboarding-role-family-desc"),
                cur_role == CookingRole::FamilyPlanner,
                palette,
                move || sig.update(|st| st.kitchen_profile.role = CookingRole::FamilyPlanner),
            ),
            option_card(
                Badge::Icon(MiseIcon::Sparkle),
                &i18n.t("onboarding-role-solo-title"),
                &i18n.t("onboarding-role-solo-desc"),
                cur_role == CookingRole::SoloCook,
                palette,
                move || sig.update(|st| st.kitchen_profile.role = CookingRole::SoloCook),
            ),
            option_card(
                Badge::Icon(MiseIcon::Terminal),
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
        1 => vec![
            option_card(
                Badge::Label("1"),
                &i18n.t("onboarding-size-1-title"),
                &i18n.t("onboarding-size-1-desc"),
                cur_size == 1,
                palette,
                move || sig.update(|st| st.kitchen_profile.household_size = 1),
            ),
            option_card(
                Badge::Label("2"),
                &i18n.t("onboarding-size-2-title"),
                &i18n.t("onboarding-size-2-desc"),
                cur_size == 2,
                palette,
                move || sig.update(|st| st.kitchen_profile.household_size = 2),
            ),
            option_card(
                Badge::Label("4"),
                &i18n.t("onboarding-size-4-title"),
                &i18n.t("onboarding-size-4-desc"),
                cur_size == 3 || cur_size == 4,
                palette,
                move || sig.update(|st| st.kitchen_profile.household_size = 4),
            ),
            option_card(
                Badge::Label("6"),
                &i18n.t("onboarding-size-6-title"),
                &i18n.t("onboarding-size-6-desc"),
                cur_size >= 5,
                palette,
                move || sig.update(|st| st.kitchen_profile.household_size = 6),
            ),
        ],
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

    WidgetNode::container(vec![top_row, header, options_stack, cta]).with_style(Style {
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
    })
}

fn option_card(
    badge: Badge,
    title: &str,
    desc: &str,
    selected: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    let title = title.to_string();
    let desc = desc.to_string();
    let border = if selected {
        Border {
            width: 2.0,
            color: palette.accent_terracotta,
            style: BorderStyle::Solid,
        }
    } else {
        card_border(palette)
    };
    TapBox::node(
        move || {
            let badge_fg = if selected {
                palette.timer_tray_fg
            } else {
                palette.ink_primary
            };
            let badge_node = match badge {
                Badge::Icon(icon) => icon_node(icon, badge_fg, 22.0),
                Badge::Label(text) => {
                    WidgetNode::text(text).with_style(Typography::TITLE_SM.with_color(badge_fg))
                }
            };
            let icon_box = WidgetNode::container(vec![badge_node]).with_style(Style {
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

            let check = WidgetNode::text(if selected { "✓" } else { "" })
                .with_style(Typography::TITLE_MD.with_color(palette.accent_terracotta));

            WidgetNode::container(vec![icon_box, text_col, check]).with_style(Style {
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
            background_color: Some(palette.surface),
            border: Some(border),
            corner_radius: Some(Radius::LG),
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
                TapPill::node(
                    format!("✓ {label}"),
                    palette.accent_terracotta,
                    palette.timer_tray_fg,
                    move || {
                        sig.update(|st| st.kitchen_profile.dietary_tags.retain(|t| t != &tag_str));
                    },
                )
            } else {
                TapPill::outlined(
                    label,
                    palette.surface,
                    palette.ink_primary,
                    palette.divider,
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
