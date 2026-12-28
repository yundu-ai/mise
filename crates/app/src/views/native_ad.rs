//! X/Twitter-style pure-native in-feed sponsored card rendered strictly with Mise editorial
//! Design Tokens (zero WebView, zero popups, never mounted in `CookSession` or cold splash).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{EntitlementTier, NativeAdCard};

use crate::controls::{TapPill, card_border};
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Elevation, Radius, Space, Typography};

/// Renders a calm editorial native sponsored card matching surrounding feed cards,
/// always carrying an explicit disclosure badge and a one-tap Pro upgrade cue.
pub(crate) fn native_ad_card(
    card: &NativeAdCard,
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
) -> WidgetNode {
    let header = WidgetNode::container(vec![
        WidgetNode::text(card.headline.clone())
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::container(vec![
            WidgetNode::text(card.badge_label.clone())
                .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
        ])
        .with_style(Style {
            background_color: Some(palette.surface_muted),
            corner_radius: Some(Radius::XS),
            padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let sig_upgrade = sig;
    let footer = WidgetNode::container(vec![
        WidgetNode::text(card.subtitle.clone())
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::outlined(
            card.upgrade_cta_label.clone(),
            palette.surface_muted,
            palette.accent_terracotta,
            palette.divider,
            move || {
                sig_upgrade.update(|st| {
                    st.entitlement = EntitlementTier::Pro {
                        family_shared: false,
                    };
                    st.status_banner = Some("Mise Pro 已启用：全应用已切换为无广告模式。".into());
                });
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![header, footer]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
