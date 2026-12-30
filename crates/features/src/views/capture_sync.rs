//! `RecipeInbox` multi-source capture & LAN QR `DeviceSyncSession` view with progressive
//! disclosure for developer tools (ADR-0008 & ADR-0009).

use crate::views::PlatformNative;
use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::geometry::Insets;
use ironside_core::native_control::{KeyboardKind, ReturnKeyKind};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_core::text::TextEditor;
use ironside_reactivity::Signal;
use ironside_widget::{MediaKind, MediaPicker, TextInput, TextInputMode};
use mise_i18n::{AppLocale, LocalePreference};

use crate::adaptive::card_grid;
use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};

struct InboxCaptureCard {
    sig: Signal<MiseUiState>,
    initial: String,
    title: String,
    desc: String,
    placeholder: String,
    submit_label: String,
    scan_photo_label: String,
    photo_ready_banner: String,
    review_label: String,
    palette: EditorialPalette,
    field_w: f32,
}

impl Component for InboxCaptureCard {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let sig = self.sig;
        let initial = self.initial.clone();
        let editor_sig = ctx.use_state("mise_inbox_capture_ed", move || {
            let mut ed = TextEditor::new();
            ed.text = initial;
            ed.cursor_position = ed.text.len();
            Signal::new(ed)
        });
        let input = WidgetNode::component(
            TextInput::new(editor_sig)
                .mode(TextInputMode::MultiLine)
                .placeholder(self.placeholder.clone())
                .width(self.field_w)
                .height(ControlSize::TEXTAREA_HEIGHT)
                .keyboard_kind(KeyboardKind::Default)
                .return_key(ReturnKeyKind::Done)
                .semantic_key(SemanticKey::new("mise/inbox/capture_input").expect("valid key"))
                .label(self.title.clone())
                .on_change(move |val| sig.update(|st| st.inbox_draft_input = val.to_string()))
                .platform_native(),
        );
        let actions = WidgetNode::container(vec![
            TapPill::node(
                self.submit_label.clone(),
                self.palette.accent_terracotta,
                self.palette.timer_tray_fg,
                move || {
                    let raw = editor_sig.get().text;
                    sig.update(|st| st.submit_inbox_capture(&raw));
                    if sig.with_untracked(|s| s.screen != MiseScreen::DraftReview) {
                        return;
                    }
                    editor_sig.update(|ed| {
                        ed.text.clear();
                        ed.cursor_position = 0;
                    });
                },
            ),
            {
                if cfg!(target_env = "ohos") {
                    WidgetNode::container(vec![])
                } else {
                    let photo_banner = self.photo_ready_banner.clone();
                    WidgetNode::component(
                        MediaPicker::new(self.scan_photo_label.clone())
                            .accept(MediaKind::CameraOrPhotos)
                            .semantic_key(
                                SemanticKey::new("mise/inbox/photo_picker").expect("valid key"),
                            )
                            .on_trigger(move || {
                                let msg = photo_banner.clone();
                                sig.update(|st| {
                                    if let Some(rt) = st.runtime.as_ref() {
                                        rt.trigger_haptic("selection");
                                        rt.request_media_picker("camera_or_photos");
                                    }
                                    st.status_banner = Some(msg.clone());
                                });
                            })
                            .platform_native(),
                    )
                }
            },
            TapPill::outlined(
                self.review_label.clone(),
                self.palette.surface_muted,
                self.palette.ink_primary,
                self.palette.divider,
                move || sig.update(|st| st.screen = MiseScreen::DraftReview),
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
        });
        WidgetNode::container(vec![
            WidgetNode::text(self.title.clone())
                .with_style(Typography::TITLE_SM.with_color(self.palette.ink_primary)),
            WidgetNode::text(self.desc.clone())
                .with_style(Typography::CALLOUT.with_color(self.palette.ink_secondary)),
            input,
            actions,
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Start,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            background_color: Some(self.palette.surface),
            border: Some(card_border(self.palette)),
            box_shadow: Some(Elevation::card(self.palette)),
            corner_radius: Some(Radius::LG),
            padding: Some(Insets::all(Space::MD)),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    }
}

pub fn inbox_and_sync_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;

    let field_w =
        (layout.viewport_width - layout.page_margin * 2.0 - Space::MD * 2.0).clamp(220.0, 560.0);
    let inbox_card = WidgetNode::component(InboxCaptureCard {
        sig,
        initial: snap.inbox_draft_input.clone(),
        title: i18n.t("inbox-card-title"),
        desc: i18n.t("inbox-card-desc"),
        placeholder: i18n.t("inbox-input-ph"),
        submit_label: i18n.t("inbox-submit-btn"),
        scan_photo_label: i18n.t("inbox-scan-photo"),
        photo_ready_banner: i18n.t("inbox-photo-ready-banner"),
        review_label: i18n.t("inbox-view-drafts"),
        palette,
        field_w,
    });

    let code = if let Some(id) = snap.qr {
        WidgetNode::image_with_alt(id, i18n.t("sync-card-title")).with_style(Style {
            width: Some(248.0),
            height: Some(248.0),
            ..Style::empty()
        })
    } else {
        WidgetNode::container(vec![])
    };
    let allow_qr = mise_runtime::pairing::enabled();
    let mut actions = Vec::new();
    if allow_qr {
        actions.push(TapPill::outlined(
            i18n.t(if snap.pairing {
                "pair-busy"
            } else if cfg!(any(target_os = "ios", target_env = "ohos")) {
                "pair-scan"
            } else {
                "sync-generate-qr"
            }),
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || {
                sig.update(|st| {
                    if st.pairing {
                        return;
                    }
                    st.pairing = st.runtime.as_ref().is_some_and(|rt| rt.request_pairing());
                    st.status_banner = Some(st.i18n.t(if st.pairing {
                        "pair-busy"
                    } else {
                        "pair-failed"
                    }));
                });
            },
        ));
    }
    actions.extend([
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
            palette.ink_secondary,
            palette.divider,
            move || sig.update(MiseUiState::reload_starter_pack),
        ),
    ]);
    let mut description = i18n.t(if allow_qr {
        "sync-card-desc"
    } else {
        "sync-local-desc"
    });
    if let Some(when) = snap.runtime.as_ref().and_then(|rt| rt.last_qr_transfer()) {
        description.push('\n');
        description.push_str(&i18n.t_one("pair-last", "time", &when));
    }
    if mise_runtime::MiseRuntime::cloud_enabled()
        && let Some(rt) = snap.runtime.as_ref()
    {
        description.push('\n');
        description.push_str(&i18n.t("cloud-desc"));
        if let Some(count) = rt.pending_cloud_changes() {
            description.push('\n');
            description.push_str(&i18n.t_one("cloud-count", "count", &count.to_string()));
        }
        if let Some(when) = rt.last_cloud_sync() {
            description.push('\n');
            description.push_str(&i18n.t_one("cloud-last", "time", &when));
        }
        actions.push(TapPill::outlined(
            i18n.t(if snap.cloud_pending.is_some() {
                "cloud-busy"
            } else {
                "cloud-start"
            }),
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || {
                sig.update(|st| {
                    if st.cloud_pending.is_some() {
                        return;
                    }
                    st.cloud_pending = st.runtime.as_ref().and_then(|rt| rt.request_cloud_sync());
                    st.status_banner = Some(st.i18n.t(if st.cloud_pending.is_some() {
                        "cloud-busy"
                    } else {
                        "cloud-failed"
                    }));
                })
            },
        ));
    }
    let qr_card = WidgetNode::container(vec![
        code,
        WidgetNode::text(i18n.t(if allow_qr {
            "sync-card-title"
        } else {
            "sync-local-title"
        }))
        .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(description)
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        WidgetNode::container(actions).with_style(Style {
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
