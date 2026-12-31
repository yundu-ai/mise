use crate::controls::{TapBox, TapPill, hairline_bottom};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, Elevation, Radius, Space, Typography};
use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style,
};
use ironside_reactivity::Signal;
use mise_core::{AisleCategory, ShoppingAmountEntry, ShoppingListItem};
use mise_i18n::I18nContext;
use mise_runtime::{aisle_label, format_amount_compact};
use std::collections::BTreeSet;
use std::rc::Rc;

pub(super) fn aisle_grouped_section(
    sig: Signal<MiseUiState>,
    fallback: Option<Rc<Vec<ShoppingListItem>>>,
    aisle: AisleCategory,
    group: &[&ShoppingListItem],
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let header = WidgetNode::container(vec![
        WidgetNode::text(aisle_label(aisle, i18n))
            .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
    ])
    .with_style(Style {
        padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
        ..Style::empty()
    });

    let count = group.len();
    let rows: Vec<WidgetNode> = group
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let item_id = item.id;
            let display_name = if item.in_pantry {
                format!(
                    "{} · {}",
                    item.ingredient_name,
                    i18n.t("shopping-pantry-badge")
                )
            } else {
                item.ingredient_name.clone()
            };
            let in_pantry = item.in_pantry;
            let name = item.ingredient_name.clone();
            let checked = item.checked || in_pantry;
            let amount_text = format_quantities(&item.amounts, i18n);
            let subline = collect_sources_and_prep(&item.amounts, i18n);
            let is_last = idx + 1 == count;
            let fallback_list = fallback.clone();

            let row = TapBox::checkbox(
                checked,
                move || {
                    let circle_children = if checked {
                        vec![mise_icon_node(MiseIcon::Check, 14.0, palette.timer_tray_fg)]
                    } else {
                        vec![]
                    };
                    let circle = WidgetNode::container(circle_children).with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Row,
                            main_align: FlexAlign::Center,
                            cross_align: FlexAlign::Center,
                            gap: 0.0,
                        })),
                        width: Some(ControlSize::CHECKBOX_SIZE),
                        height: Some(ControlSize::CHECKBOX_SIZE),
                        corner_radius: Some(Radius::PILL),
                        background_color: Some(if checked {
                            palette.accent_sage
                        } else {
                            palette.surface_muted
                        }),
                        border: (!checked).then_some(Border {
                            width: 1.5,
                            color: palette.divider,
                            style: BorderStyle::Solid,
                        }),
                        flex_shrink: Some(0.0),
                        ..Style::empty()
                    });

                    let mut name_children =
                        vec![WidgetNode::text(display_name.clone()).with_style(
                            Typography::BODY.with_color(if checked {
                                palette.ink_secondary
                            } else {
                                palette.ink_primary
                            }),
                        )];
                    if !subline.is_empty() {
                        name_children.push(
                            WidgetNode::text(subline.clone())
                                .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                        );
                    }
                    let name_col = WidgetNode::container(name_children).with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Column,
                            cross_align: FlexAlign::Start,
                            gap: Space::XXS,
                            ..FlexLayout::default()
                        })),
                        flex_grow: Some(1.0),
                        flex_shrink: Some(1.0),
                        ..Style::empty()
                    });

                    let amount_col = WidgetNode::container(vec![
                        WidgetNode::text(amount_text.clone()).with_style(
                            Typography::CALLOUT_STRONG.with_color(if checked {
                                palette.ink_secondary
                            } else {
                                palette.ink_primary
                            }),
                        ),
                    ])
                    .with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Row,
                            main_align: FlexAlign::End,
                            cross_align: FlexAlign::Center,
                            gap: 0.0,
                        })),
                        flex_shrink: Some(0.0),
                        ..Style::empty()
                    });

                    WidgetNode::container(vec![circle, name_col, amount_col]).with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Row,
                            cross_align: FlexAlign::Center,
                            gap: Space::SM,
                            ..FlexLayout::default()
                        })),
                        width_percent: Some(100.0),
                        ..Style::empty()
                    })
                },
                Style {
                    padding: Some(Insets::new(Space::SM, Space::MD, Space::SM, Space::MD)),
                    min_height: Some(ControlSize::COOK_ACTION_HEIGHT),
                    border_sides: (!is_last).then(|| hairline_bottom(palette)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                },
                move || {
                    sig.update(|st| {
                        if let Some(list) = &fallback_list
                            && st.shopping_list.is_empty()
                        {
                            st.shopping_list = (**list).clone();
                        }
                        if in_pantry {
                            st.set_pantry_staple(&name, false, true);
                        } else if let Some(current) =
                            st.shopping_list.iter().find(|i| i.id == item_id)
                        {
                            st.toggle_shopping_item(item_id, !current.checked);
                        }
                    });
                },
            );
            if snap.shopping_options && !item.is_manual {
                options(row, item, sig, snap, palette)
            } else {
                row
            }
        })
        .collect();

    let group_box = WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: 0.0,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
        overflow: Some(Overflow::Clip),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![header, group_box]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn format_quantities(entries: &[ShoppingAmountEntry], i18n: &I18nContext) -> String {
    entries
        .iter()
        .map(|a| {
            let mut stripped = a.clone();
            if stripped.quantity.is_some() {
                stripped.note = None;
            }
            format_amount_compact(&stripped, i18n)
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

fn collect_sources_and_prep(entries: &[ShoppingAmountEntry], i18n: &I18nContext) -> String {
    let mut names = Vec::new();
    let mut notes = Vec::new();
    for entry in entries {
        for src in entry.merged_aliases.iter().chain(&entry.source_recipes) {
            if !names.contains(src) {
                names.push(src.clone());
            }
        }
        if entry.quantity.is_some()
            && let Some(note) = entry
                .note
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            && !notes.contains(&note.to_string())
        {
            notes.push(note.to_string());
        }
    }
    let sep = if i18n.is_zh() { "、" } else { ", " };
    let mut parts = Vec::new();
    if !names.is_empty() {
        parts.push(names.join(sep));
    }
    if !notes.is_empty() {
        parts.push(notes.join(sep));
    }
    parts.join(" · ")
}

fn options(
    row: WidgetNode,
    item: &ShoppingListItem,
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut nodes = vec![row];
    let i18n = &snap.i18n;
    let pantry = item.in_pantry;
    let name = item.ingredient_name.clone();
    if pantry {
        let name = name.clone();
        nodes.push(TapPill::chip(
            i18n.t("shopping-restore"),
            palette.surface_muted,
            palette.ink_primary,
            move || sig.update(|s| s.set_pantry_staple(&name, false, true)),
        ));
    }
    nodes.push(TapPill::chip(
        i18n.t(if pantry {
            "shopping-unmark"
        } else {
            "shopping-mark"
        }),
        palette.surface_muted,
        palette.ink_primary,
        move || sig.update(|s| s.set_pantry_staple(&name, !pantry, false)),
    ));
    if let Some(target) = item.merge_target(&snap.shopping_list) {
        let name = item.ingredient_name.clone();
        nodes.push(TapPill::chip(
            i18n.t_one("shopping-merge-as", "name", target),
            palette.surface_muted,
            palette.accent_terracotta,
            move || sig.update(|s| s.set_shopping_alias(&name, true)),
        ));
    }
    for name in item
        .amounts
        .iter()
        .flat_map(|a| a.merged_aliases.iter().cloned())
        .collect::<BTreeSet<_>>()
    {
        nodes.push(TapPill::chip(
            i18n.t_one("shopping-unmerge", "name", &name),
            palette.surface_muted,
            palette.accent_terracotta,
            move || sig.update(|s| s.set_shopping_alias(&name, false)),
        ));
    }
    WidgetNode::container(nodes).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        padding: Some(Insets::all(Space::XS)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
