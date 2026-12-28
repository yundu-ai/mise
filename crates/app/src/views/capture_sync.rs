//! `RecipeInbox` multi-source capture & LAN QR `DeviceSyncSession` view with progressive
//! disclosure for developer tools (ADR-0008 & ADR-0009).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;

use crate::controls::{TapPill, card_border};
use crate::persistence::{import_bundle_in_state, reload_starter_pack_in_state};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography};

pub(crate) fn inbox_and_sync_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let s_drafts = sig;
    let inbox_card = WidgetNode::container(vec![
        WidgetNode::text("极速菜谱收件箱")
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(
            "粘贴小红书/微信文本、公开网页链接或拍照截图，自动解析为待审草稿；公开标准网页零 AI 成本直取。",
        )
        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::node(
            "查看待审菜谱草稿",
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                s_drafts.update(|st| st.screen = MiseScreen::DraftReview);
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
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
    });

    let s_qr = sig;
    let qr_card = WidgetNode::container(vec![
        WidgetNode::text("跨设备扫码同步（局域网直连）")
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(
            "在 iPhone 选好厨房画像与菜谱后，在 Mac 直接扫码即可端到端加密同步全部历史与高清图片，与 iCloud 自动同步无缝共存。",
        )
        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        WidgetNode::container(vec![
            TapPill::outlined(
                "生成短时效同步二维码",
                palette.surface_muted,
                palette.ink_primary,
                palette.divider,
                move || {
                    s_qr.update(|st| {
                        st.status_banner = Some(
                            "局域网加密同步会话就绪（120 秒有效）；若 Wi-Fi 受限可随时改用 .mise 菜谱包互传。"
                                .into(),
                        );
                    });
                },
            ),
            TapPill::outlined(
                "导入菜谱包",
                palette.surface,
                palette.ink_primary,
                palette.divider,
                move || sig.update(|st| import_bundle_in_state(st, None)),
            ),
            TapPill::outlined(
                "重载预置菜谱",
                palette.surface,
                palette.accent_sage,
                palette.divider,
                move || sig.update(reload_starter_pack_in_state),
            ),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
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
    });

    let mut sections = vec![inbox_card, qr_card];

    // Progressive disclosure (ADR-0008): only expose MCP / CLI / plugin developer tools for B role or opted-in users.
    if snap.developer_mode_visible() {
        sections.push(
            WidgetNode::container(vec![
                WidgetNode::text("开发者与 AI Agent 开放工具")
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(
                    "已开启开发者模式：可通过 mise-cli mcp（stdio / Streamable HTTP /mcp）接入外部 Agent，并管理沙箱插件与 .mise v2 菜谱包。",
                )
                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::SM,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface_muted),
                border: Some(card_border(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            }),
        );
    }

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
