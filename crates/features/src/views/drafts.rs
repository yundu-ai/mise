//! Human review of proposed `RecipeDraft` items before any library write:
//! - Per-draft isolated source text and readiness state (`source-only` / `incomplete` / `ready`)
//! - Side-by-side source + extracted fields on wide screens; expandable source on compact phones

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_ui::{CheckStep, StepState, VerificationSheet};

use crate::theme::Elevation;
use crate::{
    ControlSize, EditRecipeForm, EditorialPalette, LayoutMetrics, MiseUiState, Radius, Space,
    TapPill, Typography,
};

pub fn draft_review_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    p: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let t = &snap.i18n;
    let wide = layout.uses_split_detail;
    let mut cards = Vec::new();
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

        let badge = WidgetNode::container(vec![WidgetNode::text(t.t(readiness)).with_style(
            Typography::CAPTION.with_color(if readiness == "draft-ready" {
                p.accent_sage
            } else {
                p.accent_terracotta
            }),
        )])
        .with_style(Style {
            background_color: Some(p.surface_muted),
            corner_radius: Some(Radius::PILL),
            padding: Some(Insets::new(Space::XXS, Space::SM, Space::XXS, Space::SM)),
            ..Style::empty()
        });

        let mut extracted_rows = vec![
            badge,
            WidgetNode::text(if f.title.trim().is_empty() {
                t.t("meal-untitled-recipe")
            } else {
                f.title.clone()
            })
            .with_style(Typography::TITLE_MD.with_color(p.ink_primary)),
            build_verification_panel(recipe, &f.title, snap, p),
        ];
        extracted_rows.extend(warnings);
        for (label, value) in [
            ("editor-ingredients", f.ingredients),
            ("editor-steps", f.steps),
        ] {
            if value.trim().is_empty() {
                continue;
            }
            extracted_rows.push(
                WidgetNode::text(t.t(label))
                    .with_style(Typography::CALLOUT_STRONG.with_color(p.ink_primary)),
            );
            extracted_rows.push(
                WidgetNode::text(value).with_style(Typography::BODY.with_color(p.ink_primary)),
            );
        }
        extracted_rows.push(
            WidgetNode::text(t.t("draft-allergen-warning"))
                .with_style(Typography::CALLOUT_STRONG.with_color(p.accent_terracotta)),
        );

        let action_row = WidgetNode::container(vec![
            TapPill::node(
                t.t("draft-edit"),
                p.accent_terracotta,
                p.timer_tray_fg,
                move || sig.update(|s| s.review(id)),
            ),
            TapPill::outlined(
                t.t("draft-discard"),
                p.surface_muted,
                p.ink_primary,
                p.divider,
                move || sig.update(|s| s.discard_draft(id)),
            ),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::SM,
                ..Default::default()
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            ..Style::empty()
        });
        extracted_rows.push(action_row);

        let extracted_col = WidgetNode::container(extracted_rows).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Start,
                gap: Space::SM,
                ..Default::default()
            })),
            flex_grow: Some(1.0),
            flex_shrink: Some(1.0),
            flex_basis: Some(0.0),
            width_percent: Some(100.0),
            ..Style::empty()
        });

        let source_panel = snap.sources.get(&id).map(|raw| {
            let expanded = wide || snap.expanded_draft_source == Some(id);
            let mut source_nodes = Vec::new();
            if !wide {
                source_nodes.push(TapPill::chip_outlined(
                    t.t(if expanded {
                        "draft-source-toggle-hide"
                    } else {
                        "draft-source-toggle-show"
                    }),
                    p.surface_muted,
                    p.ink_primary,
                    p.divider,
                    move || {
                        sig.update(|st| {
                            st.expanded_draft_source =
                                (st.expanded_draft_source != Some(id)).then_some(id);
                        });
                    },
                ));
            }
            if expanded {
                source_nodes.push(
                    WidgetNode::text(t.t("draft-source"))
                        .with_style(Typography::CAPTION.with_color(p.ink_secondary)),
                );
                source_nodes.push(
                    WidgetNode::text(raw.clone())
                        .with_style(Typography::CALLOUT.with_color(p.ink_secondary)),
                );
            }
            WidgetNode::container(source_nodes).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XS,
                    ..Default::default()
                })),
                background_color: expanded.then_some(p.surface_muted),
                corner_radius: Some(Radius::MD),
                padding: expanded.then(|| Insets::all(Space::MD)),
                width: wide.then_some(ControlSize::DETAIL_SUPPORT_PANE_WIDTH),
                width_percent: (!wide).then_some(100.0),
                flex_shrink: Some(0.0),
                ..Style::empty()
            })
        });

        let card_body = if wide && let Some(source) = source_panel {
            WidgetNode::container(vec![extracted_col, source]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Start,
                    gap: Space::LG,
                    ..Default::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        } else {
            let mut stacked = vec![extracted_col];
            if let Some(source) = source_panel {
                stacked.push(source);
            }
            WidgetNode::container(stacked).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Stretch,
                    gap: Space::SM,
                    ..Default::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        };

        cards.push(WidgetNode::container(vec![card_body]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::SM,
                ..Default::default()
            })),
            background_color: Some(p.surface),
            box_shadow: Some(Elevation::card(p)),
            padding: Some(Insets::all(Space::LG)),
            corner_radius: Some(Radius::XL),
            width_percent: Some(100.0),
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
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::MD,
            ..Default::default()
        })),
        max_width: Some(ControlSize::CONTENT_MAX_WIDTH),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_verification_panel(
    recipe: &mise_core::Recipe,
    title: &str,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let t = &snap.i18n;
    let has_title = !title.trim().is_empty();
    let has_ingredients = !recipe.ingredients.is_empty();
    let has_amounts = has_ingredients && recipe.ingredients.iter().all(|line| line.has_amount());
    let has_steps = !recipe.steps.is_empty();
    let dietary_safe = !recipe
        .ingredients
        .iter()
        .any(|line| snap.kitchen_profile.flags_ingredient(&line.name));

    let step_of = |ok: bool| {
        if ok {
            StepState::Passed
        } else {
            StepState::Failed
        }
    };
    let steps = vec![
        CheckStep::new(t.t("editor-field-title"), step_of(has_title)),
        CheckStep::new(t.t("editor-ingredients"), step_of(has_ingredients)),
        CheckStep::new(t.t("detail-ingredients-heading"), step_of(has_amounts)),
        CheckStep::new(t.t("editor-steps"), step_of(has_steps)),
        CheckStep::new(t.t("draft-allergen-warning"), step_of(dietary_safe)),
    ];
    let ready_label = t.t("draft-ready");
    let incomplete_label = t.t("draft-incomplete");
    let all_ok = has_title && has_ingredients && has_amounts && has_steps && dietary_safe;

    VerificationSheet::new(t.t("nav-draft-review"), steps)
        .subtitle_fn(move |_, _| {
            if all_ok {
                ready_label.clone()
            } else {
                incomplete_label.clone()
            }
        })
        .background(palette.surface_muted)
        .semantic_key(SemanticKey::new("mise/drafts/verification").expect("valid key"))
        .into_node()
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
