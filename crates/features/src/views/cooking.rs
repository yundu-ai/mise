//! Distraction-free immersive `CookSession` mode (100% ad-free, high-legibility kitchen focus
//! with large arm's-length typography, frosted glass exit pill, and ergonomic bottom controls).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::scale_ingredients;
use mise_i18n::FluentArgs;
use mise_plugins::UiSlotId;

use crate::controls::{PrimaryCta, TapBox, TapPill};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Material, Radius, Space, Typography,
};
use crate::views::render_ui_slot_panel;

pub fn cook_session_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    _layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let Some(recipe) = snap.selected_recipe() else {
        return WidgetNode::container(vec![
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
        });
    };

    let total = recipe.steps.len().max(1);
    let idx = snap.active_cook_step.min(total - 1);
    let current_step = recipe.steps.get(idx);

    let mut prog_args = FluentArgs::new();
    prog_args.set("current", (idx + 1) as i64);
    prog_args.set("total", total as i64);
    let top_bar = WidgetNode::container(vec![
        TapPill::chip_outlined(
            i18n.t("cook-exit"),
            palette.surface_glass,
            palette.ink_primary,
            palette.glass_border,
            move || {
                sig.update(MiseUiState::exit_cooking);
            },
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
    });

    let progress_segments: Vec<WidgetNode> = (0..total)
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

    let progress_bar = WidgetNode::container(progress_segments).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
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

    if !recipe.ingredients.is_empty() {
        let scaled = scale_ingredients(
            &recipe.ingredients,
            recipe.base_servings,
            snap.detail_servings.max(0.5),
        )
        .unwrap_or_default();
        let referenced = current_step
            .map(|step| step.ingredient_ids.as_slice())
            .unwrap_or_default();
        let linked = scaled.iter().any(|line| referenced.contains(&line.id));
        let mut srv_args = FluentArgs::new();
        srv_args.set("servings", snap.detail_servings.max(0.5));
        let chips: Vec<WidgetNode> = scaled
            .iter()
            .filter(|line| !linked || referenced.contains(&line.id))
            .map(|ing| {
                let qty = mise_runtime::format_ingredient_amount(
                    ing.scaled_quantity,
                    ing.unit.as_deref(),
                    ing.note.as_deref(),
                    i18n,
                );
                let label = format!("{} · {qty}", ing.name);
                WidgetNode::container(vec![
                    WidgetNode::text(label)
                        .with_style(Typography::CAPTION.with_color(palette.ink_primary)),
                ])
                .with_style(Style {
                    background_color: Some(palette.surface_muted),
                    corner_radius: Some(Radius::PILL),
                    padding: Some(Insets::new(Space::XXS, Space::SM, Space::XXS, Space::SM)),
                    ..Style::empty()
                })
            })
            .collect();
        step_children.push(
            WidgetNode::container(vec![
                WidgetNode::text(i18n.t_args("cook-ingredients-strip", &srv_args))
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                WidgetNode::container(chips).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
                        ..FlexLayout::default()
                    })),
                    flex_wrap: Some(FlexWrap::Wrap),
                    width_percent: Some(100.0),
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
            }),
        );
    }

    if let Some(secs) = current_step.and_then(|s| s.suggested_duration_secs) {
        let mins = (secs / 60).max(1);
        let mut lbl_args = FluentArgs::new();
        lbl_args.set("step", (idx + 1) as i64);
        lbl_args.set("title", recipe.title.as_str());
        let timer_label = i18n.t_args("detail-step-timer-label", &lbl_args);
        let mut btn_args = FluentArgs::new();
        btn_args.set("mins", mins as i64);
        step_children.push(TapPill::cook_action(
            i18n.t_args("detail-start-timer", &btn_args),
            palette.accent_sage,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| st.start_step_timer(&timer_label, secs));
            },
        ));
    }

    for timer in &snap.tray_timers {
        let id = timer.id;
        let rem = timer.remaining_ms / 1_000;
        step_children.push(
            WidgetNode::container(vec![
                WidgetNode::container(vec![
                    mise_icon_node(MiseIcon::Timer, 18.0, palette.accent_terracotta),
                    WidgetNode::text(i18n.t_one(
                        if rem == 0 {
                            "cook-timer-completed"
                        } else {
                            "cook-timer-running"
                        },
                        "label",
                        &timer.label,
                    ))
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.timer_tray_fg)),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
                        ..FlexLayout::default()
                    })),
                    ..Style::empty()
                }),
                WidgetNode::text(format!("{:02}:{:02}", rem / 60, rem % 60))
                    .with_style(Typography::TITLE_LG.with_color(palette.timer_tray_fg)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::SM,
                })),
                background_color: Some(palette.timer_tray_bg),
                border: Some(Material::glass_border(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            }),
        );
        if timer.session_id != snap.cooking_id && timer.session_id.is_some() {
            step_children.push(TapPill::cook_action(
                i18n.t("cook-timer-return"),
                palette.accent_sage,
                palette.timer_tray_fg,
                move || sig.update(|st| st.open_timer(id)),
            ));
        }
        step_children.push(TapPill::cook_action(
            i18n.t(if rem == 0 {
                "cook-timer-dismiss"
            } else {
                "cook-timer-cancel"
            }),
            palette.surface_muted,
            palette.ink_primary,
            move || sig.update(|st| st.cancel_timer(id)),
        ));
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
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT + Space::XS),
            padding: Some(Insets::new(Space::SM, Space::LG, Space::SM, Space::LG)),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || {
            sig.update(|st| {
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
                sig.update(|st| st.active_cook_step = st.active_cook_step.saturating_sub(1));
            },
        ));
    }
    nav_buttons.push(WidgetNode::container(vec![next_cta]).with_style(Style {
        flex_grow: Some(1.0),
        ..Style::empty()
    }));

    let bottom_controls = WidgetNode::container(nav_buttons).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut sections = vec![top_bar, progress_bar, step_card];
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
        max_width: Some(ControlSize::READING_MAX_WIDTH),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
