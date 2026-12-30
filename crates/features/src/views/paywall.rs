//! Consumer-grade `Mise Pro` paywall inspired by top Apple Design Award & `before.click`
//! flows: brand lockup hero, 3 crisp value pillars, Annual vs. Lifetime tier cards, and
//! single-tap trial CTA with Apple Family Sharing clarity.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style,
};
use ironside_reactivity::Signal;

use crate::adaptive::card_grid;
use crate::brand::mise_brand_lockup;
use crate::controls::{PrimaryCta, TapBox, TapPill};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Material, Radius, Space, Typography,
};

pub fn paywall_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    if !snap.commerce_preview() {
        return TapPill::chip_outlined(
            snap.i18n.t("paywall-close"),
            palette.surface_glass,
            palette.ink_secondary,
            palette.glass_border,
            move || sig.update(|st| st.screen = MiseScreen::Library),
        );
    }
    let i18n = &snap.i18n;
    let annual = snap.pro_billing_annual;

    let top_row = WidgetNode::container(vec![
        mise_brand_lockup(28.0, palette),
        TapPill::chip_outlined(
            i18n.t("paywall-close"),
            palette.surface_glass,
            palette.ink_secondary,
            palette.glass_border,
            move || sig.update(|st| st.screen = MiseScreen::Library),
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let badge = WidgetNode::container(vec![
        mise_icon_node(MiseIcon::Sparkles, 14.0, palette.accent_terracotta),
        WidgetNode::text(i18n.t("paywall-badge"))
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.accent_tint),
        corner_radius: Some(Radius::PILL),
        padding: Some(Insets::new(Space::XXS, Space::SM, Space::XXS, Space::SM)),
        ..Style::empty()
    });

    let hero = WidgetNode::container(vec![
        badge,
        WidgetNode::text(i18n.t("paywall-title"))
            .with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("paywall-subtitle"))
            .with_style(Typography::BODY.with_color(palette.ink_secondary)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_gradient: Some(Material::pro_hero_gradient(palette)),
        border: Some(Material::glass_border(palette)),
        inset_shadow: Some(Material::glass_highlight(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let benefits = WidgetNode::container(vec![benefit_row(
        MiseIcon::Check,
        i18n.t("paywall-feat-noads-title"),
        i18n.t("paywall-feat-noads-desc"),
        palette,
    )])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut plans = Vec::new();
    if let Some(price) = &snap.annual_price {
        plans.push(plan_card(
            i18n.t("paywall-plan-annual-title"),
            i18n.t("paywall-plan-annual-badge"),
            price.clone(),
            snap.trial
                .clone()
                .unwrap_or_else(|| i18n.t("paywall-plan-annual-note")),
            annual,
            palette,
            move || sig.update(|st| st.pro_billing_annual = true),
        ));
    }
    if let Some(price) = &snap.lifetime_price {
        plans.push(plan_card(
            i18n.t("paywall-plan-lifetime-title"),
            i18n.t("paywall-plan-lifetime-badge"),
            price.clone(),
            i18n.t("paywall-plan-lifetime-note"),
            !annual,
            palette,
            move || sig.update(|st| st.pro_billing_annual = false),
        ));
    }
    let available = if annual {
        snap.annual_price.is_some()
    } else {
        snap.lifetime_price.is_some()
    };
    let plan_cards = if plans.is_empty() {
        WidgetNode::text(i18n.t("store-unavailable"))
            .with_style(Typography::BODY.with_color(palette.ink_primary))
    } else {
        let cols = if layout.is_compact() { 1 } else { plans.len() };
        card_grid(plans, cols, Space::SM)
    };
    let mut actions = vec![];
    if snap.purchase_pending {
        actions.push(
            WidgetNode::text(i18n.t("store-busy"))
                .with_style(Typography::BODY.with_color(palette.ink_primary)),
        );
    } else if available && !snap.entitlement.is_pro() {
        actions.push(PrimaryCta::node(
            i18n.t(if annual {
                "paywall-cta-annual"
            } else {
                "paywall-cta-lifetime"
            }),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| {
                    if st.purchase_pending {
                        return;
                    }
                    if let Some(rt) = st.runtime.as_ref() {
                        st.purchase_pending = true;
                        rt.request_pro_purchase(if annual {
                            "com.mise.pro.annual"
                        } else {
                            "com.mise.pro.lifetime"
                        });
                    }
                })
            },
        ));
    }

    let restore_label = i18n.t("paywall-restore");
    let restore = TapBox::node(
        move || {
            WidgetNode::text(restore_label.clone())
                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary))
        },
        Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || {
            sig.update(|st| {
                if let Some(rt) = st.runtime.as_ref() {
                    if st.purchase_pending {
                        return;
                    }
                    st.purchase_pending = true;
                    rt.request_restore_purchases();
                } else {
                    st.screen = MiseScreen::Library;
                }
            });
        },
    );

    let legal_note = WidgetNode::text(i18n.t("paywall-legal-note"))
        .with_style(Typography::CAPTION.with_color(palette.ink_secondary));

    if !cfg!(target_env = "ohos") {
        actions.extend([restore, legal_note]);
    }
    let footer = WidgetNode::container(actions).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![top_row, hero, benefits, plan_cards, footer]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        max_width: Some(ControlSize::READING_MAX_WIDTH),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn benefit_row(
    icon: MiseIcon,
    title: String,
    desc: String,
    palette: EditorialPalette,
) -> WidgetNode {
    let icon_badge =
        WidgetNode::container(vec![mise_icon_node(icon, 18.0, palette.accent_terracotta)])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::Center,
                    cross_align: FlexAlign::Center,
                    gap: 0.0,
                })),
                background_color: Some(palette.accent_tint),
                corner_radius: Some(Radius::PILL),
                width: Some(ControlSize::TOUCH_MIN_HEIGHT),
                height: Some(ControlSize::TOUCH_MIN_HEIGHT),
                flex_shrink: Some(0.0),
                ..Style::empty()
            });

    let copy = WidgetNode::container(vec![
        WidgetNode::text(title).with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(desc).with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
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

    WidgetNode::container(vec![icon_badge, copy]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn plan_card(
    title: String,
    badge: String,
    price: String,
    note: String,
    selected: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    TapBox::node(
        move || {
            let header = WidgetNode::container(vec![
                WidgetNode::text(title.clone())
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::container(vec![WidgetNode::text(badge.clone()).with_style(
                    Typography::CAPTION.with_color(if selected {
                        palette.timer_tray_fg
                    } else {
                        palette.accent_terracotta
                    }),
                )])
                .with_style(Style {
                    background_color: Some(if selected {
                        palette.accent_terracotta
                    } else {
                        palette.accent_tint
                    }),
                    corner_radius: Some(Radius::PILL),
                    padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
                    ..Style::empty()
                }),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::XS,
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            });

            WidgetNode::container(vec![
                header,
                WidgetNode::text(price.clone())
                    .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
                WidgetNode::text(note.clone())
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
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
            })
        },
        Style {
            background_color: Some(palette.surface),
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
