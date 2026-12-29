//! Quiet X/Twitter-style native in-feed sponsored card rendered strictly with Mise tokens
//! (zero WebView, zero popups, never mounted in `CookSession` or cold launch splash).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::NativeAdSlot;
use mise_core::{EntitlementTier, NativeAdCard, NativeAdPlacement};
use mise_i18n::I18nContext;

use crate::controls::{TapBox, card_border};
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Radius, Space, Typography};

pub fn native_ad_card(
    card: &NativeAdCard,
    sig: Signal<MiseUiState>,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let badge_label = card.badge_label.clone();
    let upgrade_label = card.upgrade_cta_label.clone();
    let headline = card.headline.clone();
    let subtitle = card.subtitle.clone();
    let pro_banner = i18n.t("ad-pro-activated-banner");
    let placement_tag = match card.placement {
        NativeAdPlacement::RecipeFeed => "recipe_feed",
        NativeAdPlacement::CookLogTimeline => "cook_log_timeline",
        NativeAdPlacement::ShoppingListFooter => "shopping_list_footer",
        NativeAdPlacement::AiQuotaExhausted => "ai_quota_exhausted",
    };
    let key = SemanticKey::new(format!("mise/native_ad/{placement_tag}"))
        .expect("valid native ad semantic key");
    WidgetNode::component(
        NativeAdSlot::new(placement_tag, move || {
            let upgrade_text = upgrade_label.clone();
            let banner_msg = pro_banner.clone();
            let top_row = WidgetNode::container(vec![
                WidgetNode::container(vec![
                    WidgetNode::text(badge_label.clone())
                        .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                ])
                .with_style(Style {
                    background_color: Some(palette.surface_muted),
                    corner_radius: Some(Radius::XS),
                    padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
                    ..Style::empty()
                }),
                TapBox::node(
                    move || {
                        WidgetNode::text(upgrade_text.clone())
                            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta))
                    },
                    Style {
                        padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
                        ..Style::empty()
                    },
                    move || {
                        let msg = banner_msg.clone();
                        sig.update(|st| {
                            st.set_entitlement(EntitlementTier::Pro {
                                family_shared: false,
                            });
                            st.status_banner = Some(msg.clone());
                        });
                    },
                ),
            ])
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

            WidgetNode::container(vec![
                top_row,
                WidgetNode::text(headline.clone())
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(subtitle.clone())
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface),
                border: Some(card_border(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .corner_radius(Radius::LG)
        .semantic_key(key)
        .native(),
    )
}
