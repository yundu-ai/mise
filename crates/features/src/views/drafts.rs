//! Human review of the proposed recipe before any library write.
use crate::{
    AnimClockState, EditRecipeForm, EditorialPalette, LayoutMetrics, MiseUiState, Radius, Space,
    TapPill, Typography,
};
use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;

pub fn draft_review_view(
    sig: Signal<MiseUiState>,
    _anim: Signal<AnimClockState>,
    snap: &MiseUiState,
    p: EditorialPalette,
    _layout: LayoutMetrics,
) -> WidgetNode {
    let t = &snap.i18n;
    let column = || {
        Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: Space::SM,
            ..Default::default()
        }))
    };
    let mut cards = vec![];
    for draft in &snap.pending_drafts {
        let id = draft.id;
        let f = EditRecipeForm::from_recipe(&draft.proposed_recipe, true);
        let mut rows = vec![
            WidgetNode::text(f.title).with_style(Typography::TITLE_MD.with_color(p.ink_primary)),
        ];
        if let Some(raw) = snap.sources.get(&id) {
            rows.push(
                WidgetNode::text(format!("{}\n{}", t.t("draft-source"), raw))
                    .with_style(Typography::CALLOUT.with_color(p.ink_secondary)),
            );
        }
        for (label, value) in [
            ("editor-ingredients", f.ingredients),
            ("editor-steps", f.steps),
        ] {
            rows.push(
                WidgetNode::text(t.t(label))
                    .with_style(Typography::CALLOUT_STRONG.with_color(p.ink_primary)),
            );
            rows.push(
                WidgetNode::text(if value.is_empty() {
                    t.t("editor-check-content")
                } else {
                    value
                })
                .with_style(Typography::BODY.with_color(p.ink_primary)),
            );
        }
        rows.push(
            WidgetNode::text(t.t("draft-allergen-warning"))
                .with_style(Typography::CALLOUT_STRONG.with_color(p.accent_terracotta)),
        );
        rows.push(TapPill::node(
            t.t("draft-edit"),
            p.accent_terracotta,
            p.timer_tray_fg,
            move || sig.update(|s| s.review(id)),
        ));
        rows.push(TapPill::node(
            t.t("draft-discard"),
            p.surface_muted,
            p.ink_primary,
            move || sig.update(|s| s.discard_draft(id)),
        ));
        cards.push(WidgetNode::container(rows).with_style(Style {
            layout: column(),
            background_color: Some(p.surface),
            padding: Some(Insets::all(Space::MD)),
            corner_radius: Some(Radius::MD),
            ..Style::empty()
        }));
    }
    if cards.is_empty() {
        cards.push(
            WidgetNode::text(t.t("draft-empty-list"))
                .with_style(Typography::BODY.with_color(p.ink_secondary)),
        );
    }
    WidgetNode::container(cards).with_style(Style {
        layout: column(),
        ..Style::empty()
    })
}
