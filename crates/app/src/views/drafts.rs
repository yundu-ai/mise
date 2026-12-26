//! AI `RecipeDraft` approval studio (ADR-0003):
//! - Aurora generation card via `mise_ui::surfaces::GenerationCard`
//! - Recipe card / receipt scanner preview via `mise_ui::overlays::ScanFrame`
//! - Progressive safety checklist via `mise_ui::overlays::VerificationSheet`
//!
//! Animated cards live inside an isolated [`AnimatedDraftPreview`] `Component` that subscribes
//! only to `Signal<AnimClockState>` so 30fps aurora/scan frames never rebuild the parent shell.

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::{Badge, Tone};
use mise_ui::overlays::{CheckStep, ScanFrame, StepState, VerificationSheet};
use mise_ui::surfaces::{CardAction, GenerationCard, GenerationPhase};

use crate::controls::{TapPill, card_border};
use crate::state::{AnimClockState, MiseScreen, MiseUiState};
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Radius, Space, Typography};

const GEN_CARD_W: f32 = 240.0;
const GEN_CARD_H: f32 = 220.0;
const SCAN_W: f32 = 260.0;
const SCAN_H: f32 = 220.0;

pub(crate) fn draft_review_view(
    sig: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let preview_row = WidgetNode::component(AnimatedDraftPreview {
        anim,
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
    palette: EditorialPalette,
    layout: LayoutMetrics,
}

impl Component for AnimatedDraftPreview {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let clock = self.anim.get();
        let palette = self.palette;
        let layout = self.layout;

        let phase = if clock.generation_done {
            GenerationPhase::Done
        } else if clock.generation_progress >= 1.0 {
            GenerationPhase::Revealing {
                progress: clock.generation_reveal,
            }
        } else {
            GenerationPhase::Pending {
                progress: clock.generation_progress,
                status: "Balancing miso glaze...".into(),
            }
        };

        let anim_toggle = self.anim.clone();
        let preview_content = WidgetNode::container(vec![
            WidgetNode::text("AI CHEF PREVIEW")
                .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
            WidgetNode::text("味噌黄油烤三文鱼")
                .with_style(Typography::TITLE_SM.with_color(palette.timer_tray_fg)),
            WidgetNode::text("200°C · 14 min · 2 servings")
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
            .actions(vec![CardAction::new("↻", "Replay Aurora", move || {
                anim_toggle.update(|st| {
                    st.generation_done = false;
                    st.generation_progress = 0.05;
                    st.generation_reveal = 0.0;
                });
            })])
            .semantic_key(SemanticKey::new("mise/drafts/generation_card").expect("valid key"))
            .into_node();

        let anim_reveal = self.anim.clone();
        let gen_column = WidgetNode::container(vec![
            gen_card,
            TapPill::outlined(
                if clock.generation_done {
                    "Replay Aurora"
                } else {
                    "Reveal Draft Preview"
                },
                palette.surface,
                palette.ink_primary,
                palette.divider,
                move || {
                    anim_reveal.update(|st| {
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
            WidgetNode::text("HANDWRITTEN RECIPE")
                .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
            WidgetNode::text("White Miso · 2 tbsp\nUnsalted Butter · 20 g\nSalmon Fillet · 320 g")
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
            .status("Detected")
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
    if snap.pending_drafts.is_empty() {
        return WidgetNode::text("No pending AI drafts — your cookbook is up to date.")
            .with_style(Typography::BODY.with_color(palette.ink_secondary));
    }

    let cards: Vec<WidgetNode> = snap
        .pending_drafts
        .iter()
        .map(|d| {
            let draft_id = d.id;
            let proposed = d.proposed_recipe.clone();
            let s_accept = sig.clone();
            let s_discard = sig.clone();
            let s_verify = sig.clone();

            let final_state = if snap.draft_verified {
                StepState::Passed
            } else {
                StepState::Checking
            };
            let steps = vec![
                CheckStep::new("Ingredients parsed & units normalized,", StepState::Passed),
                CheckStep::new(
                    "original cookbook untouched (CoW guard),",
                    StepState::Passed,
                ),
                CheckStep::new("ready for chef approval.", final_state),
            ];

            let build_action_row = || {
                let s_accept = s_accept.clone();
                let s_discard = s_discard.clone();
                let proposed = proposed.clone();
                WidgetNode::container(vec![
                    TapPill::node(
                        "Accept to Library",
                        palette.accent_sage,
                        palette.timer_tray_fg,
                        move || {
                            s_accept.update(|st| {
                                st.recipes.push(proposed.clone());
                                st.pending_drafts.retain(|item| item.id != draft_id);
                                st.screen = MiseScreen::Library;
                            });
                        },
                    ),
                    TapPill::outlined(
                        "Discard",
                        palette.surface,
                        palette.ink_primary,
                        palette.divider,
                        move || {
                            s_discard.update(|st| {
                                st.pending_drafts.retain(|item| item.id != draft_id);
                            });
                        },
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

            let sheet =
                VerificationSheet::new(format!("Draft: {}", d.proposed_recipe.title), steps)
                    .background(palette.surface)
                    .success(build_action_row())
                    .semantic_key(
                        SemanticKey::new("mise/drafts/verification_sheet").expect("valid key"),
                    )
                    .into_node();

            let mut card_nodes = vec![
                WidgetNode::component(Badge::new("AI Proposal").tone(Tone::Warning)),
                WidgetNode::text(format!("Proposed by {} · {}", d.proposed_by, d.rationale))
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                sheet,
            ];

            if !snap.draft_verified {
                card_nodes.push(
                    WidgetNode::container(vec![
                        TapPill::node(
                            "Confirm Safety Check",
                            palette.accent_terracotta,
                            palette.timer_tray_fg,
                            move || {
                                s_verify.update(|st| st.draft_verified = true);
                            },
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
