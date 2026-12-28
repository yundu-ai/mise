//! Minimal Apple HIG editorial shell chrome:
//! - Calm title-first header (no stacked redundant chrome on mobile)
//! - Bottom `FloatingDock` mapped directly to Mise 1.0's 4 core loops + central "+" capture button
//! - Persistent global timer tray during active cooking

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
    let (title, eyebrow) = match snap.screen {
        MiseScreen::MealPlan => ("本周计划", "家庭备餐"),
        MiseScreen::Shopping => ("采购清单", "超市动线"),
        MiseScreen::Library => ("私房菜谱", "我的食谱库"),
        MiseScreen::RecipeDetail => ("菜谱详情", "配方与步骤"),
        MiseScreen::Cooking => ("沉浸式做菜", "厨房免打扰"),
        MiseScreen::EditRecipe => ("编辑菜谱", "私房配方"),
        MiseScreen::DraftReview => ("AI 草稿审阅", "人工确认守卫"),
        MiseScreen::InboxSync => ("收件箱与同步", "多源收录"),
    };

    let theme_icon = match snap.appearance {
        crate::theme::ThemeAppearance::Light => "☀",
        crate::theme::ThemeAppearance::WarmCharcoalDark => "☾",
        crate::theme::ThemeAppearance::System => "◐",
    };

    let mut title_children = vec![
        WidgetNode::text(eyebrow)
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
        WidgetNode::text(title).with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
    ];
    if snap.screen == MiseScreen::Cooking {
        let s_back = sig;
        title_children.insert(
            0,
            TapPill::outlined(
                "← 退出做菜",
                palette.surface_muted,
                palette.ink_primary,
                palette.divider,
                move || s_back.update(|st| st.screen = MiseScreen::MealPlan),
            ),
        );
    }

    let title_stack = WidgetNode::container(title_children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    let action_fan = ActionFan::new(
        fan_open,
        vec![
            FanAction::new("📥", "收录\n链接", move || {
                sig.update(|s| {
                    s.action_fan_open = false;
                    s.screen = MiseScreen::InboxSync;
                });
            }),
            FanAction::new("✎", "新建\n菜谱", move || {
                sig.update(|s| {
                    s.action_fan_open = false;
                    s.screen = MiseScreen::EditRecipe;
                });
            }),
            FanAction::new("✦", "审阅\n草稿", move || {
                sig.update(|s| {
                    s.action_fan_open = false;
                    s.screen = MiseScreen::DraftReview;
                });
            }),
            FanAction::new("⏱", "快捷\n3分计时", move || {
                if let Ok(timer) = CookingTimer::start("快捷计时", 180, None, None, 4_000) {
                    sig.update(|s| {
                        s.action_fan_open = false;
                        s.tray_timers.push(timer);
                    });
                }
            }),
        ],
    )
    .progress(snap.action_fan_progress)
    .on_dismiss(move || {
        sig.update(|s| s.action_fan_open = false);
    })
    .semantic_key(SemanticKey::new("mise/shell/action_fan").expect("valid key"));

    let right_controls = WidgetNode::container(vec![
        TapPill::outlined(
            theme_icon,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || {
                sig.update(|s| {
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

    WidgetNode::container(vec![title_stack, right_controls]).with_style(Style {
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

/// Wide-screen (Medium / Expanded) top navigation bar; hidden on Compact mobile where
/// the bottom `FloatingDock` is the single clean navigation bar.
pub(crate) fn nav_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let screens = [
        MiseScreen::MealPlan,
        MiseScreen::Shopping,
        MiseScreen::Library,
        MiseScreen::RecipeDetail,
        MiseScreen::Cooking,
        MiseScreen::InboxSync,
        MiseScreen::DraftReview,
    ];
    let labels = vec![
        "周计划".into(),
        "采购清单".into(),
        "私房库".into(),
        "菜谱详情".into(),
        "做菜".into(),
        "收件箱与同步".into(),
        "草稿".into(),
    ];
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

/// Primary bottom floating capsule dock covering Mise 1.0's 4 core tabs + central "+" button.
pub(crate) fn floating_dock_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let active_idx = match snap.screen {
        MiseScreen::MealPlan => Some(0),
        MiseScreen::Shopping => Some(1),
        MiseScreen::EditRecipe => Some(2),
        MiseScreen::Library | MiseScreen::RecipeDetail => Some(3),
        MiseScreen::InboxSync | MiseScreen::DraftReview => Some(4),
        MiseScreen::Cooking => None,
    };

    let dock = FloatingDock::new(
        vec![
            DockItem::new("◷", "周计划", move || {
                sig.update(|st| st.screen = MiseScreen::MealPlan);
            }),
            DockItem::new("☑", "买菜", move || {
                sig.update(|st| st.screen = MiseScreen::Shopping);
            }),
        ],
        DockItem::new("+", "新建菜谱", move || {
            sig.update(|st| st.screen = MiseScreen::EditRecipe);
        }),
        vec![
            DockItem::new("⌂", "私房库", move || {
                sig.update(|st| st.screen = MiseScreen::Library);
            }),
            DockItem::new("⇄", "收件箱", move || {
                sig.update(|st| st.screen = MiseScreen::InboxSync);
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
        WidgetNode::text("计时中")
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
