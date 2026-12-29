//! AI `RecipeDraft` approval studio (ADR-0003) with isolated `AnimClockState` preview signal.

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::{Badge, Tone};
use mise_i18n::{FluentArgs, I18nContext};
use mise_ui::overlays::{CheckStep, ScanFrame, StepState, VerificationSheet};
use mise_ui::surfaces::{CardAction, GenerationCard, GenerationPhase};

use crate::controls::{TapPill, card_border};
use crate::state::{AnimClockState, MiseUiState};
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Radius, Space, Typography};

const GEN_CARD_W: f32 = 240.0;
const GEN_CARD_H: f32 = 220.0;
const SCAN_W: f32 = 260.0;
const SCAN_H: f32 = 220.0;

pub fn draft_review_view(
    sig: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let preview_row = WidgetNode::component(AnimatedDraftPreview {
        anim,
        i18n: snap.i18n.clone(),
        palette,
        layout,
    });
    let approval_cards = build_approval_sheets(sig, snap, palette, layout);

    WidgetNode::container(vec![preview_row, approval_cards]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        max_width: Some(ControlSize::READING_MAX_WIDTH),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

struct AnimatedDraftPreview {
    anim: Signal<AnimClockState>,
    i18n: I18nContext,
    palette: EditorialPalette,
    layout: LayoutMetrics,
}

impl Component for AnimatedDraftPreview {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let clock = self.anim.get();
        let i18n = &self.i18n;
        let palette = self.palette;
        let layout = self.layout;
        let anim = self.anim;

        let phase = if clock.generation_done {
            GenerationPhase::Done
        } else if clock.generation_progress >= 1.0 {
            GenerationPhase::Revealing {
                progress: clock.generation_reveal,
            }
        } else {
            GenerationPhase::Pending {
                progress: clock.generation_progress,
                status: i18n.t("draft-phase-status"),
            }
        };

        let preview_content = WidgetNode::container(vec![
            WidgetNode::text(i18n.t("draft-preview-eyebrow"))
                .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
            WidgetNode::text(i18n.t("draft-preview-title"))
                .with_style(Typography::TITLE_SM.with_color(palette.timer_tray_fg)),
            WidgetNode::text(i18n.t("draft-preview-meta"))
                .with_style(Typography::CALLOUT.with_color(palette.timer_tray_fg)),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::End,
                cross_align: FlexAlign::Start,
                gap: Space::XS,
            })),
            padding: Some(Insets::all(Space::MD)),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        });

        let gen_card = GenerationCard::new(phase)
            .size(GEN_CARD_W, GEN_CARD_H)
            .content(preview_content)
            .aurora_phase(clock.clock_secs * 0.18)
            .stars(7, 20)
            .actions(vec![CardAction::new(
                "重播",
                i18n.t("draft-replay-aurora"),
                move || {
                    anim.update(|st| {
                        st.generation_done = false;
                        st.generation_progress = 0.05;
                        st.generation_reveal = 0.0;
                    });
                },
            )])
            .semantic_key(SemanticKey::new("mise/drafts/generation_card").expect("valid key"))
            .into_node();

        let gen_column = WidgetNode::container(vec![
            gen_card,
            TapPill::outlined(
                if clock.generation_done {
                    i18n.t("draft-replay-aurora")
                } else {
                    i18n.t("draft-reveal-preview")
                },
                palette.surface,
                palette.ink_primary,
                palette.divider,
                move || {
                    anim.update(|st| {
                        if st.generation_done {
                            st.generation_done = false;
                            st.generation_progress = 0.05;
                            st.generation_reveal = 0.0;
                        } else {
                            st.generation_progress = 1.0;
                            st.generation_reveal = 0.0;
                        }
                    });
                },
            ),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Start,
                gap: Space::XS,
                ..FlexLayout::default()
            })),
            ..Style::empty()
        });

        let scan_paper = WidgetNode::container(vec![
            WidgetNode::text(i18n.t("draft-scan-eyebrow"))
                .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
            WidgetNode::text(i18n.t("draft-scan-sample").replace("\\n", "\n"))
                .with_style(Typography::CALLOUT.with_color(palette.ink_primary)),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Start,
                gap: Space::XS,
            })),
            background_color: Some(palette.surface),
            border: Some(card_border(palette)),
            corner_radius: Some(Radius::MD),
            padding: Some(Insets::all(Space::MD)),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        });

        let scan_frame = ScanFrame::new(scan_paper)
            .status(i18n.t("draft-scan-status"))
            .corner_color(palette.accent_terracotta)
            .scan_progress(Some(clock.scan_progress))
            .size(SCAN_W, SCAN_H)
            .semantic_key(SemanticKey::new("mise/drafts/scan_frame").expect("valid key"))
            .into_node();

        WidgetNode::container(vec![gen_column, scan_frame]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: if layout.is_compact() {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                cross_align: FlexAlign::Start,
                gap: layout.pane_gap,
                ..FlexLayout::default()
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    }
}

fn build_approval_sheets(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    if snap.pending_drafts.is_empty() {
        return WidgetNode::text(i18n.t("draft-empty-list"))
            .with_style(Typography::BODY.with_color(palette.ink_secondary));
    }

    let cards: Vec<WidgetNode> = snap
        .pending_drafts
        .iter()
        .map(|d| {
            let draft_id = d.id;
            let final_state = if snap.draft_verified {
                StepState::Passed
            } else {
                StepState::Checking
            };
            let steps = vec![
                CheckStep::new(i18n.t("draft-check-ingredients"), StepState::Passed),
                CheckStep::new(i18n.t("draft-check-cow"), StepState::Passed),
                CheckStep::new(i18n.t("draft-check-ready"), final_state),
            ];

            let accept_label = i18n.t("draft-accept");
            let discard_label = i18n.t("draft-discard");
            let build_action_row = || {
                WidgetNode::container(vec![
                    TapPill::node(
                        accept_label.clone(),
                        palette.accent_sage,
                        palette.timer_tray_fg,
                        move || sig.update(|st| st.accept_draft(draft_id)),
                    ),
                    TapPill::outlined(
                        discard_label.clone(),
                        palette.surface,
                        palette.ink_primary,
                        palette.divider,
                        move || sig.update(|st| st.discard_draft(draft_id)),
                    ),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        gap: Space::XS,
                        ..FlexLayout::default()
                    })),
                    flex_wrap: Some(FlexWrap::Wrap),
                    ..Style::empty()
                })
            };

            let sheet = VerificationSheet::new(
                i18n.t_one("draft-sheet-title", "title", &d.proposed_recipe.title),
                steps,
            )
            .background(palette.surface)
            .success(build_action_row())
            .semantic_key(SemanticKey::new("mise/drafts/verification_sheet").expect("valid key"))
            .into_node();

            let mut prop_args = FluentArgs::new();
            prop_args.set("by", d.proposed_by.as_str());
            prop_args.set("rationale", d.rationale.as_str());
            let mut card_nodes = vec![
                WidgetNode::component(Badge::new(i18n.t("draft-badge-ai")).tone(Tone::Warning)),
                WidgetNode::text(i18n.t("draft-allergen-warning"))
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.accent_terracotta)),
                WidgetNode::text(i18n.t_args("draft-proposed-by", &prop_args))
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                sheet,
            ];

            if !snap.draft_verified {
                card_nodes.push(
                    WidgetNode::container(vec![
                        TapPill::node(
                            i18n.t("draft-confirm-safety"),
                            palette.accent_terracotta,
                            palette.timer_tray_fg,
                            move || sig.update(|st| st.draft_verified = true),
                        ),
                        build_action_row(),
                    ])
                    .with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Row,
                            gap: Space::XS,
                            ..FlexLayout::default()
                        })),
                        flex_wrap: Some(FlexWrap::Wrap),
                        ..Style::empty()
                    }),
                );
            }

            WidgetNode::container(card_nodes).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    gap: Space::SM,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface_muted),
                border: Some(card_border(palette)),
                corner_radius: Some(Radius::MD),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .collect();

    WidgetNode::container(cards).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: layout.card_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
