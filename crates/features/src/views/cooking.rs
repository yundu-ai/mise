//! Distraction-free immersive `CookSession` mode (100% ad-free, high-legibility kitchen focus).

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_i18n::FluentArgs;
use mise_plugins::UiSlotId;

use crate::controls::{PrimaryCta, TapPill, card_border};
use crate::icons::MiseIcon;
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Radius, Space, Typography};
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
        TapPill::outlined_with_icon(
            MiseIcon::Close,
            i18n.t("cook-exit"),
            palette.surface,
            palette.ink_primary,
            palette.divider,
            move || {
                sig.update(|st| {
                    if let Some(rt) = st.runtime.as_ref() {
                        rt.set_screen_keep_awake(false);
                    }
                    st.screen = MiseScreen::RecipeDetail;
                });
            },
        ),
        WidgetNode::text(i18n.t_args("cook-step-progress", &prog_args))
            .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary)),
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
            gap: Space::XXS,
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
        .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
    ];

    if let Some(secs) = current_step.and_then(|s| s.suggested_duration_secs) {
        let mins = (secs / 60).max(1);
        let mut lbl_args = FluentArgs::new();
        lbl_args.set("step", (idx + 1) as i64);
        lbl_args.set("title", recipe.title.as_str());
        let timer_label = i18n.t_args("detail-step-timer-label", &lbl_args);
        let mut btn_args = FluentArgs::new();
        btn_args.set("mins", mins as i64);
        step_children.push(TapPill::cook_action_with_icon(
            MiseIcon::Clock,
            i18n.t_args("detail-start-timer", &btn_args),
            palette.accent_sage,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| st.start_step_timer(&timer_label, secs));
            },
        ));
    }

    if let Some(timer) = snap.tray_timers.last() {
        let rem = timer.remaining_ms / 1_000;
        step_children.push(
            WidgetNode::container(vec![
                WidgetNode::text(i18n.t_one("cook-timer-running", "label", &timer.label))
                    .with_style(Typography::CALLOUT.with_color(palette.timer_tray_fg)),
                WidgetNode::text(format!("{:02}:{:02}", rem / 60, rem % 60)).with_style(Style {
                    flex_shrink: Some(0.0),
                    ..Typography::TITLE_MD.with_color(palette.timer_tray_fg)
                }),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::SM,
                })),
                background_color: Some(palette.timer_tray_bg),
                corner_radius: Some(Radius::MD),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            }),
        );
    }

    let step_card = WidgetNode::container(step_children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::LG)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let is_last = idx + 1 >= total;
    let finished_banner = i18n.t("cook-finished-banner");
    let next_cta = PrimaryCta::node(
        if is_last {
            i18n.t("cook-finish")
        } else {
            i18n.t("action-next")
        },
        if is_last {
            palette.accent_sage
        } else {
            palette.accent_terracotta
        },
        palette.timer_tray_fg,
        move || {
            let banner = finished_banner.clone();
            sig.update(|st| {
                if is_last {
                    if let Some(rt) = st.runtime.as_ref() {
                        rt.set_screen_keep_awake(false);
                    }
                    st.status_banner = Some(banner.clone());
                    st.screen = MiseScreen::MealPlan;
                } else {
                    st.active_cook_step = (st.active_cook_step + 1).min(total - 1);
                }
            });
        },
    );

    let mut nav_buttons = vec![next_cta];
    if idx > 0 {
        nav_buttons.push(TapPill::outlined(
            i18n.t("cook-prev-step"),
            palette.surface,
            palette.ink_primary,
            palette.divider,
            move || {
                sig.update(|st| st.active_cook_step = st.active_cook_step.saturating_sub(1));
            },
        ));
    }

    let bottom_controls = WidgetNode::container(nav_buttons).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut sections = vec![top_bar, progress_bar, step_card];
    if let Some(overlay_slot) = render_ui_slot_panel(
        UiSlotId::CookSessionOverlay,
        &snap.cook_overlay_slots,
        sig,
        i18n,
        palette,
    ) {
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
