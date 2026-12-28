//! Mise 1.0 dedicated household experience:
//! - Full-screen calm <= 3-step `KitchenProfile` onboarding (zero clutter, zero ads)
//! - `MealPlan` screen with "今晚吃什么" Hero card, weekly schedule, and one-tap shopping generation
//! - Dedicated `ShoppingList` screen grouped by supermarket aisle with tap-to-check & native ad card

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{
    AdScreenContext, AisleCategory, CookingRole, MealPlanEntry, MealSlot, NativeAdCard,
    NativeAdPlacement, NativeAdPolicy, ShoppingAmountEntry, build_shopping_list,
    format_shopping_list_text,
};

use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
    WindowSizeClass,
};
use crate::views::native_ad_card;

/// Full-screen dedicated first-run onboarding (<= 3 steps, skippable, zero chrome clutter).
pub(crate) fn onboarding_screen(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let step = snap.onboarding_step.min(2);
    let (headline, subtitle) = match step {
        0 => (
            "先告诉 Mise 你家的做饭习惯",
            "不同场景自动匹配默认首页、份量与推荐菜谱，随时可改。",
        ),
        1 => (
            "平时几口人一起吃饭？",
            "排周计划与进厨房做菜时，食材用量会自动按人数换算。",
        ),
        _ => (
            "有哪些口味偏好或忌口？",
            "AI 推荐或改编菜谱时会优先避开过敏原与忌口食材。",
        ),
    };

    let top_bar = WidgetNode::container(vec![
        WidgetNode::text("Mise").with_style(Typography::TITLE_MD.with_color(palette.ink_primary)),
        TapPill::outlined(
            "跳过",
            palette.surface,
            palette.ink_secondary,
            palette.divider,
            move || {
                sig.update(|st| {
                    st.kitchen_profile.onboarding_completed = true;
                    st.screen = default_landing_screen(st.kitchen_profile.role);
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
        width_percent: Some(100.0),
        ..Style::empty()
    });

    // Minimal 3-segment progress bar (pure visual rhythm, no noisy 01/02 numbers).
    let progress_bar = WidgetNode::container(
        (0..3u8)
            .map(|idx| {
                let active = idx <= step;
                WidgetNode::container(vec![]).with_style(Style {
                    background_color: Some(if active {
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
            .collect(),
    )
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let hero_copy = WidgetNode::container(vec![
        WidgetNode::text(headline).with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
        WidgetNode::text(subtitle).with_style(Typography::BODY.with_color(palette.ink_secondary)),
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

    let cur_role = snap.kitchen_profile.role;
    let cur_size = snap.kitchen_profile.household_size;
    let cur_tags = &snap.kitchen_profile.dietary_tags;

    let option_cards: Vec<WidgetNode> = match step {
        0 => vec![
            choice_card(
                "家庭备餐主厨",
                "每周快速排好工作日晚饭，一键合并超市采购清单",
                cur_role == CookingRole::FamilyPlanner,
                palette,
                move || {
                    sig.update(|st| st.kitchen_profile.role = CookingRole::FamilyPlanner);
                },
            ),
            choice_card(
                "品质独享生活者",
                "安静沉淀私房菜谱、实时缩放份量与沉浸式做菜",
                cur_role == CookingRole::SoloCook,
                palette,
                move || {
                    sig.update(|st| st.kitchen_profile.role = CookingRole::SoloCook);
                },
            ),
            choice_card(
                "极客与 AI 玩家",
                "开启 MCP 协议、沙箱插件与 .mise 开放菜谱包工具",
                cur_role == CookingRole::GeekBuilder,
                palette,
                move || {
                    sig.update(|st| {
                        st.kitchen_profile.role = CookingRole::GeekBuilder;
                        st.kitchen_profile.developer_mode_enabled = true;
                    });
                },
            ),
        ],
        1 => vec![
            choice_card(
                "1 人食",
                "独享精做，不剩菜不浪费",
                cur_size == 1,
                palette,
                move || {
                    sig.update(|st| st.kitchen_profile.household_size = 1);
                },
            ),
            choice_card(
                "2 人世界",
                "两菜一汤刚刚好",
                cur_size == 2,
                palette,
                move || {
                    sig.update(|st| st.kitchen_profile.household_size = 2);
                },
            ),
            choice_card(
                "3–4 口小家庭",
                "双职工家庭工作日快手晚饭与周末采买",
                cur_size == 3 || cur_size == 4,
                palette,
                move || sig.update(|st| st.kitchen_profile.household_size = 4),
            ),
            choice_card(
                "5 人及以上",
                "大家庭聚餐自动大份量换算",
                cur_size >= 5,
                palette,
                move || sig.update(|st| st.kitchen_profile.household_size = 6),
            ),
        ],
        _ => vec![tag_choice_row(
            sig,
            cur_tags,
            &[
                "快手家常",
                "孩子不吃辣",
                "少油轻食",
                "海鲜过敏",
                "花生过敏",
                "空气炸锅",
            ],
            palette,
        )],
    };

    let options_stack = WidgetNode::container(option_cards).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let cta_label = if step < 2 {
        "继续"
    } else {
        "进入我的厨房"
    };
    let primary_cta = TapPill::node(
        cta_label,
        palette.accent_terracotta,
        palette.timer_tray_fg,
        move || {
            sig.update(|st| {
                if st.onboarding_step < 2 {
                    st.onboarding_step += 1;
                } else {
                    st.kitchen_profile.onboarding_completed = true;
                    seed_tonight_preview_if_empty(st);
                    st.screen = default_landing_screen(st.kitchen_profile.role);
                }
            });
        },
    );

    WidgetNode::container(vec![
        top_bar,
        progress_bar,
        hero_copy,
        options_stack,
        primary_cta,
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::LG,
            ..FlexLayout::default()
        })),
        padding: Some(Insets::new(Space::MD, Space::XXS, Space::XL, Space::XXS)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Tab 1: Weekly `MealPlan` centered around "今晚吃什么" Hero card + weekly dinner timeline.
pub(crate) fn meal_plan_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let tonight_card = build_tonight_hero_card(sig, snap, palette);
    let week_card = build_week_schedule_card(sig, snap, palette);

    let direction = match layout.size_class {
        WindowSizeClass::Compact => FlexDirection::Column,
        _ => FlexDirection::Row,
    };

    WidgetNode::container(vec![tonight_card, week_card]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction,
            cross_align: FlexAlign::Start,
            gap: layout.pane_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Tab 2: Dedicated supermarket `ShoppingList` screen grouped by aisle with tap-to-check.
pub(crate) fn shopping_list_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let pending_count = snap
        .shopping_list
        .iter()
        .filter(|i| !i.checked && !i.in_pantry)
        .count();
    let done_count = snap.shopping_list.iter().filter(|i| i.checked).count();

    let summary_bar = WidgetNode::container(vec![
        WidgetNode::container(vec![
            WidgetNode::text(format!("待买 {pending_count} 项 · 已购 {done_count} 项"))
                .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
            WidgetNode::text("同量纲自动相加，异量纲与“少许”并列保留来源菜名")
                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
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
        }),
        TapPill::node(
            "导出提醒事项",
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| {
                    let text = format_shopping_list_text(&st.shopping_list);
                    st.status_banner = Some(if text.is_empty() {
                        "还没有待买项，先从本周计划生成采购清单吧。".into()
                    } else {
                        "已准备好采购清单，可一键导入 Apple 提醒事项或转发给伴侣。".into()
                    });
                });
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut sections = vec![summary_bar];

    if snap.shopping_list.is_empty() {
        sections.push(
            WidgetNode::container(vec![
                WidgetNode::text("清单还是空的")
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(
                    "把本周想吃的菜排进「周计划」，点一下即可按超市分区汇总所有用料。",
                )
                .with_style(Typography::BODY.with_color(palette.ink_secondary)),
                TapPill::node(
                    "从当前菜谱生成示例清单",
                    palette.accent_sage,
                    palette.timer_tray_fg,
                    move || {
                        sig.update(|st| {
                            seed_tonight_preview_if_empty(st);
                            regenerate_shopping_from_plan(st);
                        });
                    },
                ),
            ])
            .with_style(Style {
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
                padding: Some(Insets::all(Space::LG)),
                width_percent: Some(100.0),
                ..Style::empty()
            }),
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
            let mut rows = vec![
                WidgetNode::text(aisle.label_zh())
                    .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
            ];
            for item in group {
                let item_id = item.id;
                let amount = item
                    .amounts
                    .iter()
                    .map(ShoppingAmountEntry::display_compact)
                    .collect::<Vec<_>>()
                    .join(" + ");
                let mark = if item.checked { "✓" } else { "○" };
                let label = format!("{mark}  {} · {amount}", item.ingredient_name);
                rows.push(TapPill::outlined(
                    label,
                    if item.checked {
                        palette.surface_muted
                    } else {
                        palette.surface
                    },
                    if item.checked {
                        palette.ink_secondary
                    } else {
                        palette.ink_primary
                    },
                    palette.divider,
                    move || {
                        sig.update(|st| {
                            if let Some(target) =
                                st.shopping_list.iter_mut().find(|i| i.id == item_id)
                            {
                                target.checked = !target.checked;
                            }
                        });
                    },
                ));
            }
            sections.push(WidgetNode::container(rows).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Stretch,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface),
                border: Some(card_border(palette)),
                box_shadow: Some(Elevation::card(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            }));
        }
    }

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

fn build_tonight_hero_card(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let tonight = snap.meal_plan.first();
    let mut rows = vec![
        WidgetNode::text("今晚吃什么")
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
    ];

    if let Some(entry) = tonight {
        let recipe = snap.recipes.iter().find(|r| r.id == entry.recipe_id);
        let title = recipe.map(|r| r.title.as_str()).unwrap_or("今日计划菜");
        let mins = recipe
            .and_then(|r| r.total_duration_secs)
            .map(|s| format!("约 {} 分钟", (s / 60).max(1)))
            .unwrap_or_else(|| "快手家常".into());
        let recipe_id = entry.recipe_id;
        rows.push(
            WidgetNode::text(title)
                .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
        );
        rows.push(
            WidgetNode::text(format!("{} · {} 人份", mins, entry.servings))
                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        );
        rows.push(
            WidgetNode::container(vec![
                TapPill::node(
                    "开始做菜",
                    palette.accent_sage,
                    palette.timer_tray_fg,
                    move || {
                        sig.update(|st| {
                            st.select_recipe(recipe_id);
                            st.screen = MiseScreen::Cooking;
                        });
                    },
                ),
                TapPill::outlined(
                    "查看配方",
                    palette.surface_muted,
                    palette.ink_primary,
                    palette.divider,
                    move || {
                        sig.update(|st| {
                            st.select_recipe(recipe_id);
                            st.screen = MiseScreen::RecipeDetail;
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
                ..Style::empty()
            }),
        );
    } else {
        rows.push(
            WidgetNode::text("今晚还没定菜单")
                .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
        );
        rows.push(
            WidgetNode::text(format!(
                "默认按 {} 人份排菜，点一下立刻把私房快手菜排进今晚。",
                snap.kitchen_profile.household_size
            ))
            .with_style(Typography::BODY.with_color(palette.ink_secondary)),
        );
        rows.push(TapPill::node(
            "一键排入今晚晚餐",
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| {
                    seed_tonight_preview_if_empty(st);
                });
            },
        ));
    }

    WidgetNode::container(rows).with_style(Style {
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
        padding: Some(Insets::all(Space::LG)),
        flex_grow: Some(1.0),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_week_schedule_card(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut rows = vec![
        WidgetNode::text("本周晚餐安排")
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ];
    for entry in &snap.meal_plan {
        let title = snap
            .recipes
            .iter()
            .find(|r| r.id == entry.recipe_id)
            .map(|r| r.title.as_str())
            .unwrap_or("已排菜谱");
        rows.push(
            WidgetNode::text(format!(
                "{} · {}（{}人份）",
                entry.date, title, entry.servings
            ))
            .with_style(Typography::BODY.with_color(palette.ink_primary)),
        );
    }
    rows.push(TapPill::node(
        "一键生成本周采购清单",
        palette.accent_terracotta,
        palette.timer_tray_fg,
        move || {
            sig.update(|st| {
                seed_tonight_preview_if_empty(st);
                regenerate_shopping_from_plan(st);
                st.screen = MiseScreen::Shopping;
            });
        },
    ));

    WidgetNode::container(rows).with_style(Style {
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
        flex_grow: Some(1.0),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn choice_card(
    title: &'static str,
    desc: &'static str,
    selected: bool,
    palette: EditorialPalette,
    on_press: impl Fn() + 'static,
) -> WidgetNode {
    let prefix = if selected { "✓  " } else { "" };
    let label = format!("{prefix}{title} · {desc}");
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
            palette.surface,
            palette.ink_primary,
            palette.divider,
            on_press,
        )
    }
}

fn tag_choice_row(
    sig: Signal<MiseUiState>,
    current: &[String],
    tags: &[&'static str],
    palette: EditorialPalette,
) -> WidgetNode {
    let pills = tags
        .iter()
        .map(|&tag| {
            let selected = current.iter().any(|t| t == tag);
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
                    palette.surface,
                    palette.ink_primary,
                    palette.divider,
                    on_press,
                )
            }
        })
        .collect();

    WidgetNode::container(pills).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn default_landing_screen(role: CookingRole) -> MiseScreen {
    match role {
        CookingRole::FamilyPlanner => MiseScreen::MealPlan,
        CookingRole::SoloCook | CookingRole::GeekBuilder => MiseScreen::Library,
    }
}

fn seed_tonight_preview_if_empty(st: &mut MiseUiState) {
    if !st.meal_plan.is_empty() {
        return;
    }
    let servings = st.kitchen_profile.default_servings();
    for (idx, recipe) in st.recipes.iter().take(2).enumerate() {
        let date = if idx == 0 { "2026-12-28" } else { "2026-12-29" };
        if let Ok(entry) = MealPlanEntry::new(
            date,
            MealSlot::Dinner,
            recipe.id,
            servings,
            (idx + 1) as f64 * 1024.0,
            1_000,
        ) {
            st.meal_plan.push(entry);
        }
    }
}

fn regenerate_shopping_from_plan(st: &mut MiseUiState) {
    let mut planned = Vec::new();
    for entry in &st.meal_plan {
        if let Some(recipe) = st.recipes.iter().find(|r| r.id == entry.recipe_id).cloned() {
            planned.push((recipe, entry.servings));
        }
    }
    if !planned.is_empty() {
        st.shopping_list = build_shopping_list(&planned, &[], 2_000);
    }
}
