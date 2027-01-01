//! Distraction-free immersive `CookSession` mode (100% ad-free, high-legibility kitchen focus
//! with large arm's-length typography, mutually exclusive timer controls, and wide-screen
//! side-by-side step + ingredients layout).

mod panels;

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::CookingTimer;
use mise_i18n::{FluentArgs, I18nContext};
use mise_plugins::UiSlotId;
use mise_ui::{DotMeter, DotState};

use crate::controls::{PrimaryCta, TapBox, TapPill};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Material, Radius, Space, Typography,
};
use crate::views::render_ui_slot_panel;

use panels::{build_ingredients_panel, build_timer_row};

pub fn cook_session_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let Some(recipe) = snap.selected_recipe() else {
        return empty_cook_state(sig, i18n, palette);
    };

    let total = recipe.steps.len().max(1);
    let idx = snap.active_cook_step.min(total - 1);
    let current_step = recipe.steps.get(idx);
    let current_step_id = current_step.map(|s| s.id);

    let top_bar = build_top_bar(sig, idx, total, i18n, palette);
    let progress_bar = build_progress_bar(idx, total, palette);

    let mut lbl_args = FluentArgs::new();
    lbl_args.set("step", (idx + 1) as i64);
    lbl_args.set("title", recipe.title.as_str());
    let expected_step_label = i18n.t_args("detail-step-timer-label", &lbl_args);

    let (current_timers, other_timers): (Vec<&CookingTimer>, Vec<&CookingTimer>) =
        snap.tray_timers.iter().partition(|timer| {
            let same_session = snap.cooking_id.is_some() && timer.session_id == snap.cooking_id;
            let same_step = (current_step_id.is_some() && timer.step_id == current_step_id)
                || (timer.step_id.is_none() && timer.label == expected_step_label);
            same_session && same_step
        });

    let mut step_children = vec![
        WidgetNode::text(recipe.title.clone())
            .with_style(Typography::CALLOUT_STRONG.with_color(palette.accent_terracotta)),
        WidgetNode::text(
            current_step
                .map(|s| s.instruction.clone())
                .unwrap_or_else(|| i18n.t("cook-step-ready")),
        )
        .with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
    ];

    let wide = layout.uses_split_detail;
    let mut ingredients_panel = (!recipe.ingredients.is_empty()).then(|| {
        build_ingredients_panel(
            sig,
            recipe,
            current_step
                .map(|s| s.ingredient_ids.as_slice())
                .unwrap_or(&[]),
            snap.detail_servings.max(0.5),
            snap.cook_show_all_ingredients,
            wide,
            i18n,
            palette,
        )
    });

    if !wide && let Some(panel) = ingredients_panel.take() {
        step_children.push(panel);
    }

    // Mutually exclusive timer state machine for the active step:
    // show Start only when no active timer exists for this step.
    if current_timers.is_empty() {
        if let Some(secs) = current_step.and_then(|s| s.suggested_duration_secs) {
            let mins = (secs / 60).max(1);
            let mut btn_args = FluentArgs::new();
            btn_args.set("mins", mins as i64);
            let timer_label = expected_step_label.clone();
            step_children.push(TapPill::cook_action(
                i18n.t_args("detail-start-timer", &btn_args),
                palette.accent_sage,
                palette.timer_tray_fg,
                move || {
                    sig.update(|st| st.start_step_timer(&timer_label, secs));
                },
            ));
        }
    } else {
        for timer in &current_timers {
            step_children.push(build_timer_row(sig, timer, false, i18n, palette));
        }
    }

    if !other_timers.is_empty() {
        let mut other_rows = vec![
            WidgetNode::text(i18n.t("cook-other-timers"))
                .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
        ];
        for timer in &other_timers {
            other_rows.push(build_timer_row(sig, timer, true, i18n, palette));
        }
        step_children.push(WidgetNode::container(other_rows).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::XS,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        }));
    }

    let step_card = WidgetNode::container(step_children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::LG,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        box_shadow: Some(Elevation::card(palette)),
        inset_shadow: Some(Material::glass_highlight(palette)),
        corner_radius: Some(Radius::XL),
        padding: Some(Insets::all(Space::XL)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let body = if wide && let Some(panel) = ingredients_panel {
        let primary = WidgetNode::container(vec![step_card]).with_style(Style {
            flex_grow: Some(1.0),
            flex_shrink: Some(1.0),
            flex_basis: Some(0.0),
            ..Style::empty()
        });
        let supporting = WidgetNode::container(vec![panel]).with_style(Style {
            width: Some(ControlSize::DETAIL_SUPPORT_PANE_WIDTH),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        WidgetNode::container(vec![primary, supporting]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Start,
                gap: layout.pane_gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    } else {
        step_card
    };

    let bottom_controls = build_bottom_controls(sig, idx, total, i18n, palette);

    let mut sections = vec![top_bar, progress_bar, body];
    if snap.developer_mode_visible()
        && let Some(overlay_slot) = render_ui_slot_panel(
            UiSlotId::CookSessionOverlay,
            &snap.cook_overlay_slots,
            sig,
            i18n,
            palette,
        )
    {
        sections.push(overlay_slot);
    }
    sections.push(bottom_controls);

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::LG,
            ..FlexLayout::default()
        })),
        max_width: Some(if wide {
            ControlSize::CONTENT_MAX_WIDTH
        } else {
            ControlSize::READING_MAX_WIDTH
        }),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn empty_cook_state(
    sig: Signal<MiseUiState>,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    WidgetNode::container(vec![
        WidgetNode::text(i18n.t("cook-empty-title"))
            .with_style(Typography::TITLE_MD.with_color(palette.ink_primary)),
        PrimaryCta::node(
            i18n.t("cook-back-library"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || sig.update(|st| st.screen = MiseScreen::Library),
        ),
    ])
    .with_style(Style {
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

fn build_top_bar(
    sig: Signal<MiseUiState>,
    idx: usize,
    total: usize,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut prog_args = FluentArgs::new();
    prog_args.set("current", (idx + 1) as i64);
    prog_args.set("total", total as i64);
    WidgetNode::container(vec![
        TapPill::chip_outlined(
            i18n.t("cook-exit"),
            palette.surface_glass,
            palette.ink_primary,
            palette.glass_border,
            move || sig.update(MiseUiState::exit_cooking),
        ),
        WidgetNode::container(vec![
            mise_icon_node(MiseIcon::Flame, 16.0, palette.accent_terracotta),
            WidgetNode::text(i18n.t_args("cook-step-progress", &prog_args))
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary)),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::XXS,
                ..FlexLayout::default()
            })),
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_progress_bar(idx: usize, total: usize, palette: EditorialPalette) -> WidgetNode {
    if total <= 12 {
        let dots: Vec<DotState> = (0..total)
            .map(|i| {
                if i < idx {
                    DotState::Filled
                } else if i == idx {
                    DotState::Accent
                } else {
                    DotState::Empty
                }
            })
            .collect();
        return WidgetNode::component(
            DotMeter::new(dots)
                .dot_size(Space::SM)
                .gap(Space::XS)
                .filled_color(palette.accent_terracotta)
                .accent_color(palette.accent_sage)
                .empty_color(palette.divider)
                .semantic_key(SemanticKey::new("mise/cook/step_progress").expect("valid key")),
        );
    }
    let segments = (0..total)
        .map(|i| {
            WidgetNode::container(vec![]).with_style(Style {
                background_color: Some(if i <= idx {
                    palette.accent_terracotta
                } else {
                    palette.surface_muted
                }),
                corner_radius: Some(Radius::PILL),
                height: Some(Space::XXS),
                flex_grow: Some(1.0),
                ..Style::empty()
            })
        })
        .collect();
    WidgetNode::container(segments).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_bottom_controls(
    sig: Signal<MiseUiState>,
    idx: usize,
    total: usize,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let is_last = idx + 1 >= total;
    let next_label = if is_last {
        i18n.t("cook-finish")
    } else {
        i18n.t("action-next")
    };
    let next_bg = if is_last {
        palette.accent_sage
    } else {
        palette.accent_terracotta
    };
    let next_cta = TapBox::node(
        move || {
            WidgetNode::text(next_label.clone())
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.timer_tray_fg))
        },
        Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: Space::XS,
            })),
            background_color: Some(next_bg),
            corner_radius: Some(Radius::PILL),
            min_height: Some(ControlSize::COOK_ACTION_HEIGHT),
            padding: Some(Insets::new(Space::SM, Space::LG, Space::SM, Space::LG)),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || {
            sig.update(|st| {
                st.cook_show_all_ingredients = false;
                if is_last {
                    st.finish_cooking();
                } else {
                    st.active_cook_step = (st.active_cook_step + 1).min(total - 1);
                }
            });
        },
    );

    let mut nav_buttons = Vec::new();
    if idx > 0 {
        nav_buttons.push(TapPill::chip_outlined(
            i18n.t("cook-prev-step"),
            palette.surface_glass,
            palette.ink_primary,
            palette.glass_border,
            move || {
                sig.update(|st| {
                    st.cook_show_all_ingredients = false;
                    st.active_cook_step = st.active_cook_step.saturating_sub(1);
                });
            },
        ));
    }
    nav_buttons.push(WidgetNode::container(vec![next_cta]).with_style(Style {
        flex_grow: Some(1.0),
        ..Style::empty()
    }));

    WidgetNode::container(nav_buttons).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
