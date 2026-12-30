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
        let f = snap
            .draft_edits
            .get(&id)
            .cloned()
            .unwrap_or_else(|| EditRecipeForm::from_recipe(&draft.proposed_recipe, true));
        let preview = snap
            .draft_edits
            .get(&id)
            .and_then(|form| form.preview(draft.proposed_recipe.clone()));
        let recipe = preview.as_ref().unwrap_or(&draft.proposed_recipe);
        let warnings = review_notices(recipe, snap, p);
        let readiness = if draft.proposed_by == "recipe-inbox:manual"
            && f.ingredients.trim().is_empty()
            && f.steps.trim().is_empty()
        {
            "draft-source-only"
        } else if missing_content(recipe)
            || f.title.trim().is_empty()
            || (snap.draft_edits.contains_key(&id) && preview.is_none())
        {
            "draft-incomplete"
        } else {
            "draft-ready"
        };
        let mut rows = vec![
            WidgetNode::text(t.t(readiness))
                .with_style(Typography::CALLOUT_STRONG.with_color(p.ink_secondary)),
            WidgetNode::text(f.title).with_style(Typography::TITLE_MD.with_color(p.ink_primary)),
        ];
        rows.extend(warnings);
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
            if value.is_empty() {
                continue;
            }
            rows.push(
                WidgetNode::text(t.t(label))
                    .with_style(Typography::CALLOUT_STRONG.with_color(p.ink_primary)),
            );
            rows.push(
                WidgetNode::text(value).with_style(Typography::BODY.with_color(p.ink_primary)),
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

fn missing_content(recipe: &mise_core::Recipe) -> bool {
    recipe.ingredients.is_empty()
        || recipe.steps.is_empty()
        || recipe.ingredients.iter().any(|line| !line.has_amount())
}

pub(super) fn review_notices(
    recipe: &mise_core::Recipe,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> Vec<WidgetNode> {
    let mut notices = Vec::new();
    let mut warn = |text: String| {
        notices.push(
            WidgetNode::text(text)
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.accent_terracotta)),
        )
    };
    let t = &snap.i18n;
    if recipe.ingredients.is_empty() {
        warn(t.t("draft-missing-ingredients"));
    }
    if recipe.steps.is_empty() {
        warn(t.t("draft-missing-steps"));
    }
    for line in &recipe.ingredients {
        if !line.has_amount() {
            warn(t.t_one("draft-missing-amount", "name", &line.name));
        }
        if snap.kitchen_profile.flags_ingredient(&line.name) {
            warn(t.t_one("draft-dietary-match", "name", &line.name));
        }
    }
    notices
}
