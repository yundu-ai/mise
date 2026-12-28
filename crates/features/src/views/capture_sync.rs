//! `RecipeInbox` multi-source capture & LAN QR `DeviceSyncSession` view with progressive
//! disclosure for developer tools (ADR-0008 & ADR-0009).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, LocalePreference};

use crate::adaptive::card_grid;
use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography};

pub fn inbox_and_sync_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let qr_banner = i18n.t("sync-qr-ready-banner");

    let inbox_card = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("inbox-card-title"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("inbox-card-desc"))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::node(
            i18n.t("inbox-view-drafts"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || sig.update(|st| st.screen = MiseScreen::DraftReview),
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

    let qr_card = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("sync-card-title"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("sync-card-desc"))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        WidgetNode::container(vec![
            TapPill::outlined(
                i18n.t("sync-generate-qr"),
                palette.surface_muted,
                palette.ink_primary,
                palette.divider,
                move || {
                    let msg = qr_banner.clone();
                    sig.update(|st| {
                        st.status_banner = Some(msg.clone());
                    });
                },
            ),
            TapPill::outlined(
                i18n.t("sync-import-bundle"),
                palette.surface,
                palette.ink_primary,
                palette.divider,
                move || sig.update(|st| st.import_bundle(None)),
            ),
            TapPill::outlined(
                i18n.t("sync-reload-starter"),
                palette.surface,
                palette.accent_sage,
                palette.divider,
                move || sig.update(MiseUiState::reload_starter_pack),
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

    let pref = snap.locale_preference;
    let lang_options = [
        (LocalePreference::System, i18n.t("lang-option-system")),
        (
            LocalePreference::Explicit(AppLocale::ZhCn),
            i18n.t("lang-option-zh-cn"),
        ),
        (
            LocalePreference::Explicit(AppLocale::EnUs),
            i18n.t("lang-option-en-us"),
        ),
    ];
    let lang_pills: Vec<WidgetNode> = lang_options
        .into_iter()
        .map(|(option, label)| {
            if pref == option {
                TapPill::node(
                    label,
                    palette.accent_terracotta,
                    palette.timer_tray_fg,
                    move || sig.update(|st| st.set_locale_preference(option)),
                )
            } else {
                TapPill::outlined(
                    label,
                    palette.surface_muted,
                    palette.ink_primary,
                    palette.divider,
                    move || sig.update(|st| st.set_locale_preference(option)),
                )
            }
        })
        .collect();

    let language_card = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("lang-card-title"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("lang-card-desc"))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        WidgetNode::container(lang_pills).with_style(Style {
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

    let cols = if layout.uses_split_detail { 2 } else { 1 };
    let mut sections = vec![
        card_grid(vec![inbox_card, qr_card], cols, layout.pane_gap),
        language_card,
    ];

    if snap.developer_mode_visible() {
        sections.push(
            WidgetNode::container(vec![
                WidgetNode::text(i18n.t("dev-card-title"))
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(i18n.t("dev-card-desc"))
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
