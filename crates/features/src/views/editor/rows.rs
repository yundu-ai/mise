//! Structured `IngredientLine` and `CookStep` row editors (add/remove, quantity steppers,
//! suggested timer duration, and step-to-ingredient link toggles) synced with natural-text inputs.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_core::text::TextEditor;
use ironside_reactivity::Signal;
use mise_i18n::FluentArgs;

use crate::controls::{TapPill, hairline_bottom};
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Elevation, Radius, Space, Typography};

pub(super) fn structured_rows_panel(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    ingredients_ed: Signal<TextEditor>,
    steps_ed: Signal<TextEditor>,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let mut sections = vec![
        WidgetNode::text(i18n.t("editor-structured-heading"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ];

    sections.push(build_ingredient_rows(sig, snap, palette, ingredients_ed));
    sections.push(build_step_rows(sig, snap, palette, steps_ed));

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn sync_text_editor(ed: Signal<TextEditor>, text: String) {
    ed.update(|state| {
        state.text = text;
        state.cursor_position = state.text.len();
    });
}

fn build_ingredient_rows(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    ingredients_ed: Signal<TextEditor>,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let count = snap.edit_form.ingredient_rows.len();
    let mut rows: Vec<WidgetNode> = snap
        .edit_form
        .ingredient_rows
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let amount = mise_runtime::format_ingredient_amount(
                line.quantity,
                line.unit.as_deref(),
                line.note.as_deref(),
                i18n,
            );
            let is_last = idx + 1 == count;
            let info = WidgetNode::container(vec![
                WidgetNode::text(line.name.clone())
                    .with_style(Typography::BODY.with_color(palette.ink_primary)),
                WidgetNode::text(amount)
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                flex_grow: Some(1.0),
                ..Style::empty()
            });

            let controls = WidgetNode::container(vec![
                TapPill::chip_outlined(
                    "-",
                    palette.surface_muted,
                    palette.ink_primary,
                    palette.divider,
                    move || {
                        sig.update(|s| {
                            s.update_editor(|f| f.adjust_ingredient_quantity(idx, -10.0))
                        });
                        sync_text_editor(
                            ingredients_ed,
                            sig.with_untracked(|s| s.edit_form.ingredients.clone()),
                        );
                    },
                ),
                TapPill::chip_outlined(
                    "+",
                    palette.surface_muted,
                    palette.ink_primary,
                    palette.divider,
                    move || {
                        sig.update(|s| {
                            s.update_editor(|f| f.adjust_ingredient_quantity(idx, 10.0))
                        });
                        sync_text_editor(
                            ingredients_ed,
                            sig.with_untracked(|s| s.edit_form.ingredients.clone()),
                        );
                    },
                ),
                TapPill::chip_outlined(
                    i18n.t("editor-remove-row"),
                    palette.surface_muted,
                    palette.ink_secondary,
                    palette.divider,
                    move || {
                        sig.update(|s| s.update_editor(|f| f.remove_ingredient_row(idx)));
                        sync_text_editor(
                            ingredients_ed,
                            sig.with_untracked(|s| s.edit_form.ingredients.clone()),
                        );
                    },
                ),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Center,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                flex_shrink: Some(0.0),
                ..Style::empty()
            });

            WidgetNode::container(vec![info, controls]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::SM,
                })),
                padding: Some(Insets::new(Space::XS, Space::MD, Space::XS, Space::MD)),
                border_sides: (!is_last).then(|| hairline_bottom(palette)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .collect();

    let default_name = i18n.t("editor-new-ingredient-default");
    rows.push(
        WidgetNode::container(vec![TapPill::chip_outlined(
            i18n.t("editor-add-ingredient"),
            palette.surface_muted,
            palette.accent_terracotta,
            palette.divider,
            move || {
                let name = default_name.clone();
                sig.update(|s| {
                    s.update_editor(|f| f.add_ingredient_row(&name, Some(100.0), Some("g"), None))
                });
                sync_text_editor(
                    ingredients_ed,
                    sig.with_untracked(|s| s.edit_form.ingredients.clone()),
                );
            },
        )])
        .with_style(Style {
            padding: Some(Insets::all(Space::SM)),
            ..Style::empty()
        }),
    );

    WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: 0.0,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_step_rows(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    steps_ed: Signal<TextEditor>,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let count = snap.edit_form.step_rows.len();
    let ingredients = &snap.edit_form.ingredient_rows;

    let mut rows: Vec<WidgetNode> = snap
        .edit_form
        .step_rows
        .iter()
        .enumerate()
        .map(|(step_idx, step)| {
            let is_last = step_idx + 1 == count;
            let dur_label = match step.suggested_duration_secs {
                Some(secs) if secs > 0 => {
                    let mut args = FluentArgs::new();
                    args.set("mins", (secs / 60).max(1) as i64);
                    i18n.t_args("editor-step-timer-mins", &args)
                }
                _ => i18n.t("editor-step-timer-none"),
            };

            let header = WidgetNode::container(vec![
                WidgetNode::text(format!("{}. {}", step_idx + 1, step.instruction))
                    .with_style(Typography::BODY.with_color(palette.ink_primary)),
                WidgetNode::container(vec![
                    WidgetNode::text(dur_label)
                        .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                    TapPill::chip_outlined(
                        "-1m",
                        palette.surface_muted,
                        palette.ink_primary,
                        palette.divider,
                        move || {
                            sig.update(|s| {
                                s.update_editor(|f| f.adjust_step_duration(step_idx, -60))
                            })
                        },
                    ),
                    TapPill::chip_outlined(
                        "+1m",
                        palette.surface_muted,
                        palette.ink_primary,
                        palette.divider,
                        move || {
                            sig.update(|s| {
                                s.update_editor(|f| f.adjust_step_duration(step_idx, 60))
                            })
                        },
                    ),
                    TapPill::chip_outlined(
                        i18n.t("editor-remove-row"),
                        palette.surface_muted,
                        palette.ink_secondary,
                        palette.divider,
                        move || {
                            sig.update(|s| s.update_editor(|f| f.remove_step_row(step_idx)));
                            sync_text_editor(
                                steps_ed,
                                sig.with_untracked(|s| s.edit_form.steps.clone()),
                            );
                        },
                    ),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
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
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            });

            let mut step_nodes = vec![header];
            if !ingredients.is_empty() {
                let chips: Vec<WidgetNode> = ingredients
                    .iter()
                    .map(|ing| {
                        let ing_id = ing.id;
                        let linked = step.ingredient_ids.contains(&ing_id);
                        TapPill::chip_outlined(
                            ing.name.clone(),
                            if linked {
                                palette.accent_tint
                            } else {
                                palette.surface_muted
                            },
                            if linked {
                                palette.accent_terracotta
                            } else {
                                palette.ink_secondary
                            },
                            if linked {
                                palette.accent_terracotta
                            } else {
                                palette.divider
                            },
                            move || {
                                sig.update(|s| {
                                    s.update_editor(|f| f.toggle_step_ingredient(step_idx, ing_id))
                                })
                            },
                        )
                    })
                    .collect();
                step_nodes.push(WidgetNode::container(chips).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
                        ..FlexLayout::default()
                    })),
                    flex_wrap: Some(FlexWrap::Wrap),
                    width_percent: Some(100.0),
                    ..Style::empty()
                }));
            }

            WidgetNode::container(step_nodes).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                padding: Some(Insets::all(Space::MD)),
                border_sides: (!is_last).then(|| hairline_bottom(palette)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .collect();

    let default_step = i18n.t("editor-new-step-default");
    rows.push(
        WidgetNode::container(vec![TapPill::chip_outlined(
            i18n.t("editor-add-step"),
            palette.surface_muted,
            palette.accent_terracotta,
            palette.divider,
            move || {
                let text = default_step.clone();
                sig.update(|s| s.update_editor(|f| f.add_step_row(&text, Some(180))));
                sync_text_editor(steps_ed, sig.with_untracked(|s| s.edit_form.steps.clone()));
            },
        )])
        .with_style(Style {
            padding: Some(Insets::all(Space::SM)),
            ..Style::empty()
        }),
    );

    WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: 0.0,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
