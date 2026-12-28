//! Persistent editorial shell chrome: top header bar (with `ActionFan`), primary navigation bar
//! (`SegmentedPills`), persistent global timer tray, and bottom `FloatingDock`.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::Divider;
use mise_core::CookingTimer;
use mise_ui::inputs::{SegmentStyle, SegmentedPills};
use mise_ui::overlays::{ActionFan, DockItem, FanAction, FloatingDock};

use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{ControlSize, EditorialPalette, Elevation, Radius, Space, Typography};

pub(crate) fn header_bar(
    sig: Signal<MiseUiState>,
    fan_open: Signal<bool>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let subtitle = match snap.screen {
        MiseScreen::Library => "私房菜谱库",
        MiseScreen::RecipeDetail => "菜谱详情",
        MiseScreen::Cooking => "沉浸式做菜",
        MiseScreen::EditRecipe => "编辑菜谱",
        MiseScreen::DraftReview => "AI 草稿审阅",
        MiseScreen::MealPlan => "本周晚餐与采购",
        MiseScreen::InboxSync => "收件箱与扫码同步",
    };
    let mode_label = match snap.appearance {
        crate::theme::ThemeAppearance::Light => "外观：浅色",
        crate::theme::ThemeAppearance::WarmCharcoalDark => "外观：暖炭",
        crate::theme::ThemeAppearance::System => "外观：自动",
    };
    let sig_theme = sig.clone();

    let brand_stack = WidgetNode::container(vec![
        WidgetNode::text("Mise").with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
        WidgetNode::text(subtitle)
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    let sig_new = sig.clone();
    let sig_scan = sig.clone();
    let sig_cook = sig.clone();
    let sig_timer = sig.clone();
    let sig_dismiss = sig.clone();
    let action_fan = ActionFan::new(
        fan_open,
        vec![
            FanAction::new("✎", "New\nRecipe", move || {
                sig_new.update(|s| {
                    s.action_fan_open = false;
                    s.screen = MiseScreen::EditRecipe;
                });
            }),
            FanAction::new("⌕", "Scan\nCard", move || {
                sig_scan.update(|s| {
                    s.action_fan_open = false;
                    s.screen = MiseScreen::DraftReview;
                });
            }),
            FanAction::new("♨", "Kitchen\nFocus", move || {
                sig_cook.update(|s| {
                    s.action_fan_open = false;
                    s.screen = MiseScreen::Cooking;
                });
            }),
            FanAction::new("⏱", "Quick\n3m Timer", move || {
                if let Ok(timer) = CookingTimer::start("Quick Simmer", 180, None, None, 4_000) {
                    sig_timer.update(|s| {
                        s.action_fan_open = false;
                        s.tray_timers.push(timer);
                    });
                }
            }),
        ],
    )
    .progress(snap.action_fan_progress)
    .on_dismiss(move || {
        sig_dismiss.update(|s| s.action_fan_open = false);
    })
    .semantic_key(SemanticKey::new("mise/shell/action_fan").expect("valid key"));

    let right_controls = WidgetNode::container(vec![
        TapPill::outlined(
            mode_label,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || {
                sig_theme.update(|s| {
                    s.appearance = s.appearance.cycle();
                });
            },
        ),
        WidgetNode::component(action_fan),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    WidgetNode::container(vec![brand_stack, right_controls]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        width_percent: Some(100.0),
        flex_wrap: Some(FlexWrap::Wrap),
        ..Style::empty()
    })
}

pub(crate) fn nav_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let is_compact = snap.layout_metrics().size_class == crate::theme::WindowSizeClass::Compact;
    let (labels, screens): (Vec<String>, Vec<MiseScreen>) = if is_compact {
        (
            vec![
                "私房库".into(),
                "周计划".into(),
                "做菜".into(),
                "收件箱".into(),
                "草稿".into(),
            ],
            vec![
                MiseScreen::Library,
                MiseScreen::MealPlan,
                MiseScreen::Cooking,
                MiseScreen::InboxSync,
                MiseScreen::DraftReview,
            ],
        )
    } else {
        (
            vec![
                "私房库".into(),
                "周计划".into(),
                "详情".into(),
                "做菜".into(),
                "编辑".into(),
                "收件箱".into(),
                "草稿".into(),
            ],
            vec![
                MiseScreen::Library,
                MiseScreen::MealPlan,
                MiseScreen::RecipeDetail,
                MiseScreen::Cooking,
                MiseScreen::EditRecipe,
                MiseScreen::InboxSync,
                MiseScreen::DraftReview,
            ],
        )
    };
    let active_idx = screens.iter().position(|&s| s == snap.screen).unwrap_or(0);
    let selected = Signal::new(active_idx);
    let pills = SegmentedPills::new(labels, selected)
        .style(SegmentStyle::Track)
        .track_color(palette.surface_muted)
        .active_color(palette.accent_terracotta)
        .text_color(palette.ink_secondary)
        .active_text_color(palette.timer_tray_fg)
        .semantic_key(SemanticKey::new("mise/shell/nav_pills").expect("valid key"))
        .on_change(move |idx| {
            if let Some(&target) = screens.get(idx) {
                sig.update(|st| st.screen = target);
            }
        });

    WidgetNode::container(vec![
        WidgetNode::component(pills),
        WidgetNode::component(Divider::horizontal()),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

pub(crate) fn floating_dock_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let active_idx = match snap.screen {
        MiseScreen::Library => Some(0),
        MiseScreen::RecipeDetail => Some(1),
        MiseScreen::EditRecipe => Some(2),
        MiseScreen::Cooking => Some(3),
        MiseScreen::DraftReview => Some(4),
        MiseScreen::MealPlan | MiseScreen::InboxSync => None,
    };
    let s_lib = sig.clone();
    let s_det = sig.clone();
    let s_edit = sig.clone();
    let s_cook = sig.clone();
    let s_draft = sig;

    let dock = FloatingDock::new(
        vec![
            DockItem::new("⌂", "Library", move || {
                s_lib.update(|st| st.screen = MiseScreen::Library);
            }),
            DockItem::new("☰", "Recipe", move || {
                s_det.update(|st| st.screen = MiseScreen::RecipeDetail);
            }),
        ],
        DockItem::new("+", "Edit Recipe", move || {
            s_edit.update(|st| st.screen = MiseScreen::EditRecipe);
        }),
        vec![
            DockItem::new("♨", "Cook", move || {
                s_cook.update(|st| st.screen = MiseScreen::Cooking);
            }),
            DockItem::new("✦", "AI Drafts", move || {
                s_draft.update(|st| st.screen = MiseScreen::DraftReview);
            }),
        ],
    )
    .selected(Signal::new(active_idx))
    .background(palette.surface)
    .primary_color(palette.accent_terracotta)
    .icon_color(palette.ink_secondary)
    .selected_color(palette.ink_primary)
    .semantic_key(SemanticKey::new("mise/shell/floating_dock").expect("valid key"));

    WidgetNode::container(vec![WidgetNode::component(dock)]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::Center,
            cross_align: FlexAlign::Center,
            gap: 0.0,
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

pub(crate) fn global_timer_tray(snap: &MiseUiState, palette: EditorialPalette) -> WidgetNode {
    let mut pills = vec![
        WidgetNode::text("TIMERS")
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
    ];
    for t in &snap.tray_timers {
        let secs = t.remaining_ms / 1_000;
        let mins = secs / 60;
        let rem = secs % 60;
        pills.push(
            WidgetNode::text(format!("{} · {:02}:{:02}", t.label, mins, rem))
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.timer_tray_fg)),
        );
    }

    WidgetNode::container(pills).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        background_color: Some(palette.timer_tray_bg),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::floating_tray(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::new(Space::SM, Space::MD, Space::SM, Space::MD)),
        min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
