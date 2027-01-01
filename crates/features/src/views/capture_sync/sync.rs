use super::*;
pub(super) fn card(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let code = if let Some(id) = snap.qr {
        let frame_size = ControlSize::PAIRING_CODE_SIZE + Space::LG;
        let qr_img = WidgetNode::image_with_alt(id, i18n.t("sync-card-title")).with_style(Style {
            width: Some(ControlSize::PAIRING_CODE_SIZE),
            height: Some(ControlSize::PAIRING_CODE_SIZE),
            ..Style::empty()
        });
        mise_ui::ScanFrame::new(qr_img)
            .size(frame_size, frame_size)
            .corner_color(palette.accent_terracotta)
            .status(i18n.t(if snap.pairing {
                "pair-busy"
            } else {
                "sync-card-title"
            }))
            .scan_progress(snap.pairing.then_some(0.45))
            .semantic_key(SemanticKey::new("mise/sync/qr_scan_frame").expect("valid key"))
            .into_node()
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
    if let Some(rt) = snap.runtime.as_ref() {
        let obs = rt.sync_observability();
        if let Some(when) = obs.qr.last_success_local {
            description.push('\n');
            description.push_str(&i18n.t_one("pair-last", "time", &when));
        }
        if let Some(err) = obs.qr.last_error {
            description.push('\n');
            description.push_str(&err);
        }
        if obs.cloud.enabled {
            description.push('\n');
            description.push_str(&i18n.t("cloud-desc"));
            if let Some(count) = obs.cloud.pending_changes {
                description.push('\n');
                description.push_str(&i18n.t_one("cloud-count", "count", &count.to_string()));
            }
            if let Some(when) = obs.cloud.last_success_local {
                description.push('\n');
                description.push_str(&i18n.t_one("cloud-last", "time", &when));
            }
            if let Some(err) = obs.cloud.last_error {
                description.push('\n');
                description.push_str(&err);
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
                        st.cloud_pending =
                            st.runtime.as_ref().and_then(|rt| rt.request_cloud_sync());
                        st.status_banner = Some(st.i18n.t(if st.cloud_pending.is_some() {
                            "cloud-busy"
                        } else {
                            "cloud-failed"
                        }));
                    })
                },
            ));
        }
    }
    WidgetNode::container(vec![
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
    })
}
