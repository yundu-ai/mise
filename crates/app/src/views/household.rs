//! Mise 1.0 household views:
//! - <= 3-step `KitchenProfile` first-run onboarding card (skippable, progressive disclosure)
//! - Weekly `MealPlan` (dinner-focused, one-tap launch into `CookSession`)
//! - `ShoppingList` grouped by supermarket aisle with safe unit display and Reminders export

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{
    AdScreenContext, AisleCategory, CookingRole, NativeAdCard, NativeAdPlacement, NativeAdPolicy,
    ShoppingAmountEntry, format_shopping_list_text,
};

use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography, WindowSizeClass,
};
use crate::views::native_ad_card;

/// Concise <= 3-step onboarding card shown only when `KitchenProfile.onboarding_completed == false`.
pub(crate) fn onboarding_card(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let step = snap.onboarding_step.min(2);
    let step_title = match step {
        0 => "选择你的厨房节奏",
        1 => "平时几口人一起吃饭？",
        _ => "有哪些口味或忌口？（保护家人安全）",
    };

    let s_skip = sig;
    let top_row = WidgetNode::container(vec![
        WidgetNode::text(step_title)
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        TapPill::outlined(
            "跳过",
            palette.surface_muted,
            palette.ink_secondary,
            palette.divider,
            move || {
                s_skip.update(|st| {
                    st.kitchen_profile.onboarding_completed = true;
                });
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let current_role = snap.kitchen_profile.role;
    let current_size = snap.kitchen_profile.household_size;
    let current_tags = &snap.kitchen_profile.dietary_tags;
    let choices: Vec<WidgetNode> = match step {
        0 => vec![
            role_pill(
                sig,
                "家庭备餐主厨（周计划 + 买菜）",
                CookingRole::FamilyPlanner,
                current_role == CookingRole::FamilyPlanner,
                palette,
            ),
            role_pill(
                sig,
                "品质独享生活者（私房库）",
                CookingRole::SoloCook,
                current_role == CookingRole::SoloCook,
                palette,
            ),
            role_pill(
                sig,
                "极客 / AI 玩家（MCP 与插件）",
                CookingRole::GeekBuilder,
                current_role == CookingRole::GeekBuilder,
                palette,
            ),
        ],
        1 => vec![
            size_pill(sig, "1 人", 1, current_size == 1, palette),
            size_pill(sig, "2 人", 2, current_size == 2, palette),
            size_pill(
                sig,
                "3–4 人",
                4,
                current_size == 3 || current_size == 4,
                palette,
            ),
            size_pill(sig, "5+ 人", 6, current_size >= 5, palette),
        ],
        _ => vec![
            tag_pill(
                sig,
                "快手家常",
                current_tags.iter().any(|t| t == "快手家常"),
                palette,
            ),
            tag_pill(
                sig,
                "孩子不吃辣",
                current_tags.iter().any(|t| t == "孩子不吃辣"),
                palette,
            ),
            tag_pill(
                sig,
                "少油轻食",
                current_tags.iter().any(|t| t == "少油轻食"),
                palette,
            ),
            tag_pill(
                sig,
                "海鲜过敏",
                current_tags.iter().any(|t| t == "海鲜过敏"),
                palette,
            ),
        ],
    };

    let choice_row = WidgetNode::container(choices).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let s_next = sig;
    let action_label = if step < 2 {
        "下一步"
    } else {
        "完成进入厨房"
    };
    let footer = TapPill::node(
        action_label,
        palette.accent_terracotta,
        palette.timer_tray_fg,
        move || {
            s_next.update(|st| {
                if st.onboarding_step < 2 {
                    st.onboarding_step += 1;
                } else {
                    st.kitchen_profile.onboarding_completed = true;
                    if st.kitchen_profile.role == CookingRole::FamilyPlanner {
                        st.screen = MiseScreen::MealPlan;
                    }
                }
            });
        },
    );

    WidgetNode::container(vec![top_row, choice_row, footer]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Adaptive `MealPlan` + `ShoppingList` screen (single column on Compact, split pane on Medium+).
pub(crate) fn meal_plan_and_shopping_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let meal_card = build_meal_plan_panel(sig, snap, palette);
    let shop_card = build_shopping_panel(sig, snap, palette);

    let direction = match layout.size_class {
        WindowSizeClass::Compact => FlexDirection::Column,
        _ => FlexDirection::Row,
    };

    let mut sections = vec![
        WidgetNode::container(vec![meal_card, shop_card]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction,
                cross_align: FlexAlign::Start,
                gap: layout.pane_gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        }),
    ];

    if NativeAdPolicy::should_render_ad(
        snap.entitlement,
        AdScreenContext::ShoppingList,
        NativeAdPlacement::ShoppingListFooter,
    ) {
        let card = NativeAdCard::sponsored_sample(NativeAdPlacement::ShoppingListFooter);
        sections.push(native_ad_card(&card, sig, palette));
    }

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_meal_plan_panel(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut rows = vec![
        WidgetNode::text(format!(
            "本周晚餐计划 · 默认 {} 人份",
            snap.kitchen_profile.household_size
        ))
        .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ];

    if snap.meal_plan.is_empty() {
        rows.push(
            WidgetNode::text("还没有排入本周菜谱 — 从私房库选几道常吃菜即可自动生成采购清单。")
                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        );
    } else {
        for entry in &snap.meal_plan {
            let title = snap
                .recipes
                .iter()
                .find(|r| r.id == entry.recipe_id)
                .map(|r| r.title.as_str())
                .unwrap_or("已排菜谱");
            let recipe_id = entry.recipe_id;
            let s_cook = sig;
            rows.push(
                WidgetNode::container(vec![
                    WidgetNode::text(format!(
                        "{} · {}（{}人份）",
                        entry.date, title, entry.servings
                    ))
                    .with_style(Typography::BODY.with_color(palette.ink_primary)),
                    TapPill::node(
                        "开火做菜",
                        palette.accent_sage,
                        palette.timer_tray_fg,
                        move || {
                            s_cook.update(|st| {
                                st.select_recipe(recipe_id);
                                st.screen = MiseScreen::Cooking;
                            });
                        },
                    ),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::SM,
                        ..FlexLayout::default()
                    })),
                    flex_wrap: Some(FlexWrap::Wrap),
                    width_percent: Some(100.0),
                    ..Style::empty()
                }),
            );
        }
    }

    WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        flex_grow: Some(1.0),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_shopping_panel(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut rows = vec![
        WidgetNode::text("超市采购清单")
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ];

    if snap.shopping_list.is_empty() {
        rows.push(
            WidgetNode::text(
                "排好本周菜单后，一键按超市动线合并食材（同量纲累加，异量纲并列不瞎算）。",
            )
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        );
    } else {
        for aisle in AisleCategory::ALL {
            let group: Vec<_> = snap
                .shopping_list
                .iter()
                .filter(|i| i.aisle == aisle && !i.in_pantry)
                .collect();
            if group.is_empty() {
                continue;
            }
            rows.push(
                WidgetNode::text(aisle.label_zh())
                    .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
            );
            for item in group {
                let amount = item
                    .amounts
                    .iter()
                    .map(ShoppingAmountEntry::display_compact)
                    .collect::<Vec<_>>()
                    .join(" + ");
                let prefix = if item.checked { "✓ " } else { "○ " };
                rows.push(
                    WidgetNode::text(format!("{prefix}{} · {amount}", item.ingredient_name))
                        .with_style(Typography::BODY.with_color(palette.ink_primary)),
                );
            }
        }
        let s_exp = sig;
        rows.push(TapPill::outlined(
            "导出提醒事项 / 微信文本",
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || {
                s_exp.update(|st| {
                    let preview = format_shopping_list_text(&st.shopping_list);
                    st.status_banner = Some(if preview.is_empty() {
                        "当前没有待买项需要导出。".into()
                    } else {
                        "采购清单已准备好，可一键同步至 Apple 提醒事项或分享给伴侣。".into()
                    });
                });
            },
        ));
    }

    WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        flex_grow: Some(1.0),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn role_pill(
    sig: Signal<MiseUiState>,
    label: &'static str,
    role: CookingRole,
    selected: bool,
    palette: EditorialPalette,
) -> WidgetNode {
    let on_press = move || {
        sig.update(|st| {
            st.kitchen_profile.role = role;
            if role == CookingRole::GeekBuilder {
                st.kitchen_profile.developer_mode_enabled = true;
            }
        });
    };
    if selected {
        TapPill::node(
            label,
            palette.accent_terracotta,
            palette.timer_tray_fg,
            on_press,
        )
    } else {
        TapPill::outlined(
            label,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            on_press,
        )
    }
}

fn size_pill(
    sig: Signal<MiseUiState>,
    label: &'static str,
    size: u8,
    selected: bool,
    palette: EditorialPalette,
) -> WidgetNode {
    let on_press = move || {
        sig.update(|st| {
            st.kitchen_profile.household_size = size;
        });
    };
    if selected {
        TapPill::node(
            label,
            palette.accent_terracotta,
            palette.timer_tray_fg,
            on_press,
        )
    } else {
        TapPill::outlined(
            label,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            on_press,
        )
    }
}

fn tag_pill(
    sig: Signal<MiseUiState>,
    tag: &'static str,
    selected: bool,
    palette: EditorialPalette,
) -> WidgetNode {
    let on_press = move || {
        sig.update(|st| {
            if let Some(pos) = st
                .kitchen_profile
                .dietary_tags
                .iter()
                .position(|t| t == tag)
            {
                st.kitchen_profile.dietary_tags.remove(pos);
            } else {
                st.kitchen_profile.dietary_tags.push(tag.to_string());
            }
        });
    };
    if selected {
        TapPill::node(tag, palette.accent_sage, palette.timer_tray_fg, on_press)
    } else {
        TapPill::outlined(
            tag,
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            on_press,
        )
    }
}
