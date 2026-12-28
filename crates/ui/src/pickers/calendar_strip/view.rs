//! View rendering and pointer interaction helpers for [`CalendarDayStrip`].

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, WidgetNode,
    WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{CursorShape, FlexAlign, FontWeight, GridLayout, GridTrack, Style};
use ironside_core::text::TextAlign;
use ironside_widget::ThemeTokens;
use mise_i18n::{format_date_short, format_month_year, format_weekday_narrow};

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, pad_all, pad_xy, solid_border,
    with_alpha,
};

use super::{CalendarDayStrip, DayEntry, days_in_month, visible_days_for_mode};

struct TapRegion {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Rc<dyn Fn()>,
    semantics: Option<WidgetSemantics>,
}

impl TapRegion {
    fn node(
        child: impl Fn() -> WidgetNode + 'static,
        on_tap: impl Fn() + 'static,
        semantics: Option<WidgetSemantics>,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            child: Rc::new(child),
            on_tap: Rc::new(on_tap),
            semantics,
        })
    }
}

impl Component for TapRegion {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let on_tap = Rc::clone(&self.on_tap);
        ctx.on_event(move |event| match event {
            Event::Pointer(p)
                if p.kind == PointerEventKind::Down && p.button == PointerButton::Left =>
            {
                on_tap();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });
        let node = (self.child)();
        match &self.semantics {
            Some(sem) => node.semantics(sem.clone()),
            None => node,
        }
    }
}

fn entry_card(entry: DayEntry, t: ThemeTokens) -> WidgetNode {
    let mut left = vec![
        WidgetNode::text(entry.title).with_style(
            Style::new()
                .font_size(13.0)
                .font_weight(FontWeight::Medium)
                .color(t.text_primary),
        ),
    ];
    if let Some(sub) = entry.subtitle {
        left.push(
            WidgetNode::text(sub).with_style(Style::new().font_size(11.0).color(t.text_muted)),
        );
    }
    let mut row = vec![
        WidgetNode::container(left).with_style(
            Style::new()
                .flex_col()
                .main_align(FlexAlign::Center)
                .cross_align(FlexAlign::Start)
                .gap(2.0)
                .flex_grow(1.0),
        ),
    ];
    if let Some(tag) = entry.tag {
        row.push(
            WidgetNode::container(vec![
                WidgetNode::text(tag).with_style(
                    Style::new()
                        .font_size(11.0)
                        .font_weight(FontWeight::Medium)
                        .color(t.accent_primary),
                ),
            ])
            .with_style(
                Style::new()
                    .padding(pad_xy(Spacing::XS, 2.0))
                    .radius(Radius::PILL)
                    .bg(with_alpha(t.accent_primary, 24)),
            ),
        );
    }
    WidgetNode::container(row).with_style(
        Style::new()
            .flex_row()
            .main_align(FlexAlign::SpaceBetween)
            .cross_align(FlexAlign::Center)
            .gap(Spacing::XS)
            .padding(pad_xy(Spacing::SM, Spacing::XS))
            .radius(Radius::MD)
            .bg(t.surface_control)
            .border_styled(hairline_border(t, 40)),
    )
}

impl Component for CalendarDayStrip {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let locale = self.i18n.locale();
        let selected = self
            .selected_day
            .get()
            .clamp(1, days_in_month(self.year, self.month));
        let expanded = self.expanded.get();
        let weekdays = self.weekday_labels.clone().unwrap_or_else(|| {
            [1, 2, 3, 4, 5, 6, 0].map(|w| format_weekday_narrow(w, locale).to_string())
        });
        let mut grid_children: Vec<WidgetNode> = weekdays
            .iter()
            .map(|l| {
                WidgetNode::text(l.clone()).with_style(
                    Style::new()
                        .font_size(11.0)
                        .font_weight(FontWeight::Medium)
                        .color(tokens.text_muted)
                        .text_align(TextAlign::Center),
                )
            })
            .collect();

        for slot in visible_days_for_mode(self.year, self.month, selected, expanded) {
            let Some(day) = slot else {
                grid_children.push(WidgetNode::empty().with_style(Style::new().height(38.0)));
                continue;
            };
            let (is_sel, is_today) = (day == selected, self.today == Some(day));
            let mark = self.marks.iter().copied().find(|m| m.day == day);
            let has_rec = mark.is_some_and(|m| m.count > 0);
            let muted = mark.is_some_and(|m| m.muted);
            let (sel_sig, on_sel) = (self.selected_day, self.on_select_day.clone());
            let semantics = self.semantic_key.as_ref().and_then(|parent| {
                SemanticKey::new(format!("{}/day-{day}", parent.as_str()))
                    .ok()
                    .map(|key| {
                        WidgetSemantics::new(key, SemanticRole::Button)
                            .with_label(format_date_short(self.month, day, locale))
                            .with_state(SemanticState {
                                selected: is_sel,
                                ..SemanticState::default()
                            })
                    })
            });
            let cell = TapRegion::node(
                move || {
                    let mut disc = Style::new()
                        .flex_col()
                        .main_align(FlexAlign::Center)
                        .cross_align(FlexAlign::Center)
                        .gap(1.0)
                        .size(34.0, 34.0)
                        .radius(Radius::PILL)
                        .transition(Motion::PRESS.duration_ms, Motion::PRESS.easing)
                        .on_press(Style::new().opacity(0.75));
                    if is_sel {
                        disc = disc.bg(tokens.accent_primary);
                    } else if has_rec {
                        disc = disc.bg(with_alpha(
                            tokens.accent_primary,
                            if muted { 18 } else { 32 },
                        ));
                    }
                    if is_today && !is_sel {
                        disc = disc.border_styled(solid_border(1.5, tokens.accent_primary));
                    }
                    let fg = if is_sel {
                        tokens.text_on_accent
                    } else if muted {
                        tokens.text_muted
                    } else {
                        tokens.text_primary
                    };
                    let mut inner = vec![
                        WidgetNode::text(day.to_string()).with_style(
                            Style::new()
                                .font_size(13.0)
                                .font_weight(if is_sel || is_today {
                                    FontWeight::SemiBold
                                } else {
                                    FontWeight::Normal
                                })
                                .color(fg),
                        ),
                    ];
                    if has_rec {
                        let dot_c = if is_sel {
                            tokens.text_on_accent
                        } else if muted {
                            with_alpha(tokens.text_muted, 160)
                        } else {
                            tokens.accent_primary
                        };
                        inner.push(WidgetNode::empty().with_style(
                            Style::new().size(4.0, 4.0).radius(Radius::PILL).bg(dot_c),
                        ));
                    }
                    WidgetNode::container(vec![WidgetNode::container(inner).with_style(disc)])
                        .with_style(
                            Style::new()
                                .flex_row()
                                .main_align(FlexAlign::Center)
                                .cross_align(FlexAlign::Center)
                                .height(38.0)
                                .cursor(CursorShape::Pointer),
                        )
                },
                move || {
                    if sel_sig.set_if_changed(day) {
                        if let Some(cb) = &on_sel {
                            cb(day);
                        }
                    }
                },
                semantics,
            );
            grid_children.push(cell);
        }

        let grid = WidgetNode::container(grid_children).with_style(
            Style::new()
                .grid(GridLayout {
                    columns: vec![GridTrack::Fr(1.0); 7],
                    rows: Vec::new(),
                    column_gap: 2.0,
                    row_gap: 4.0,
                })
                .width_percent(100.0),
        );

        let (exp_sig, on_toggle) = (self.expanded, self.on_toggle_expand.clone());
        let handle = TapRegion::node(
            move || {
                WidgetNode::container(vec![
                    WidgetNode::empty().with_style(
                        Style::new()
                            .size(38.0, 4.0)
                            .radius(Radius::PILL)
                            .bg(with_alpha(tokens.text_muted, 130)),
                    ),
                ])
                .with_style(
                    Style::new()
                        .flex_row()
                        .main_align(FlexAlign::Center)
                        .cross_align(FlexAlign::Center)
                        .width_percent(100.0)
                        .height(24.0)
                        .cursor(CursorShape::Pointer),
                )
            },
            move || {
                let next = !exp_sig.get_untracked();
                exp_sig.set(next);
                if let Some(cb) = &on_toggle {
                    cb(next);
                }
            },
            None,
        );

        let entries = match &self.entries_provider {
            Some(provider) => provider(selected),
            None => self.static_entries.clone(),
        };
        let entry_nodes: Vec<WidgetNode> = if entries.is_empty() {
            let date = format_date_short(self.month, selected, locale);
            vec![
                WidgetNode::text(self.i18n.t_one("widget-strip-empty-day", "date", &date))
                    .with_style(
                        Style::new()
                            .font_size(12.0)
                            .color(tokens.text_muted)
                            .padding(pad_xy(Spacing::SM, Spacing::XS)),
                    ),
            ]
        } else {
            entries.into_iter().map(|e| entry_card(e, tokens)).collect()
        };

        let mut root = WidgetNode::container(vec![
            grid,
            handle,
            WidgetNode::container(entry_nodes).with_style(
                Style::new()
                    .flex_col()
                    .main_align(FlexAlign::Start)
                    .cross_align(FlexAlign::Stretch)
                    .gap(Spacing::XS)
                    .width_percent(100.0),
            ),
        ])
        .with_style(
            Style::new()
                .flex_col()
                .main_align(FlexAlign::Start)
                .cross_align(FlexAlign::Stretch)
                .gap(Spacing::XS)
                .padding(pad_all(Spacing::SM))
                .radius(Radius::LG)
                .bg(tokens.surface_panel)
                .border_styled(hairline_border(tokens, 50))
                .transition(Motion::SPRING.duration_ms, Motion::SPRING.easing),
        );
        if let Some(key) = &self.semantic_key {
            root = root.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Grid)
                    .with_label(format_month_year(self.year, self.month, locale))
                    .with_state(SemanticState {
                        expanded: Some(expanded),
                        ..SemanticState::default()
                    }),
            );
        }
        root
    }
}
