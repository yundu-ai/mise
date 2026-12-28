//! Day cells, month navigation arrows, and pointer tap wrapper for [`NotebookCalendar`].

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, WidgetNode,
    WidgetSemantics,
};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{Color, CursorShape, FlexAlign, FontWeight, Style};
use ironside_widget::ThemeTokens;
use mise_i18n::format_date_short;

use crate::theme::{
    Motion, Radius, Spacing, hairline_border, pad_all, pad_xy, solid_border, with_alpha,
};

use super::{NotebookCalendar, NotebookDay, shift_year_month};

struct TapBox {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Rc<dyn Fn()>,
    semantics: Option<WidgetSemantics>,
}

impl TapBox {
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

impl Component for TapBox {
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

impl NotebookCalendar {
    pub(super) fn arrow(
        &self,
        glyph: &'static str,
        delta: i32,
        cb: Option<Rc<dyn Fn(i32, u32)>>,
        t: ThemeTokens,
    ) -> WidgetNode {
        let (shown, sel) = (self.shown, self.selected_day);
        TapBox::node(
            move || {
                WidgetNode::container(vec![
                    WidgetNode::text(glyph).with_style(
                        Style::new()
                            .font_size(20.0)
                            .font_weight(FontWeight::Medium)
                            .color(t.text_primary),
                    ),
                ])
                .with_style(
                    Style::new()
                        .flex_row()
                        .main_align(FlexAlign::Center)
                        .cross_align(FlexAlign::Center)
                        .size(32.0, 32.0)
                        .radius(Radius::PILL)
                        .bg(t.surface_control)
                        .cursor(CursorShape::Pointer)
                        .on_press(Style::new().opacity(0.72)),
                )
            },
            move || {
                let (cy, cm) = shown.get_untracked();
                let (y, m) = shift_year_month(cy, cm, delta);
                shown.set((y, m));
                sel.set(None);
                if let Some(f) = &cb {
                    f(y, m);
                }
            },
            None,
        )
    }

    pub(super) fn day_cell(
        &self,
        item: &NotebookDay,
        month: u32,
        selected: Option<u32>,
        t: ThemeTokens,
    ) -> WidgetNode {
        let is_sel = item.in_current_month && selected == Some(item.day);
        let is_today = item.in_current_month && self.today == Some(item.day);
        let count = item.events.len();
        let dot_colors: Vec<Color> = item
            .events
            .iter()
            .take(3)
            .map(|e| e.accent.unwrap_or(t.accent_primary))
            .collect();
        let (day_num, in_month) = (item.day, item.in_current_month);
        let (sel_sig, on_sel) = (self.selected_day, self.on_select_day.clone());

        let semantics = match (&self.semantic_key, in_month) {
            (Some(parent), true) => SemanticKey::new(format!("{}/day-{day_num}", parent.as_str()))
                .ok()
                .map(|key| {
                    WidgetSemantics::new(key, SemanticRole::Button)
                        .with_label(format_date_short(month, day_num, self.i18n.locale()))
                        .with_state(SemanticState {
                            selected: is_sel,
                            ..SemanticState::default()
                        })
                }),
            _ => None,
        };
        TapBox::node(
            move || {
                let mut num_row = vec![
                    WidgetNode::text(day_num.to_string()).with_style(
                        Style::new()
                            .font_size(13.0)
                            .font_weight(if is_sel || is_today {
                                FontWeight::Bold
                            } else if in_month {
                                FontWeight::Medium
                            } else {
                                FontWeight::Normal
                            })
                            .color(if !in_month {
                                with_alpha(t.text_muted, 110)
                            } else if is_sel {
                                t.accent_primary
                            } else {
                                t.text_primary
                            }),
                    ),
                ];
                if count > 0 && in_month {
                    num_row.push(
                        WidgetNode::text(count.to_string()).with_style(
                            Style::new()
                                .font_size(9.0)
                                .font_weight(FontWeight::SemiBold)
                                .color(t.text_on_accent)
                                .padding(pad_xy(3.0, 0.5))
                                .radius(Radius::PILL)
                                .bg(t.accent_primary),
                        ),
                    );
                }
                let dots: Vec<WidgetNode> = dot_colors
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let mut s = Style::new()
                            .size(7.0, 7.0)
                            .radius(Radius::PILL)
                            .bg(*c)
                            .border_styled(solid_border(1.0, t.surface_panel));
                        if i > 0 {
                            s = s.margin(Insets::new(0.0, 0.0, 0.0, -3.0));
                        }
                        WidgetNode::empty().with_style(s)
                    })
                    .collect();
                WidgetNode::container(vec![
                    WidgetNode::container(num_row).with_style(
                        Style::new()
                            .flex_row()
                            .main_align(FlexAlign::SpaceBetween)
                            .cross_align(FlexAlign::Center)
                            .gap(2.0)
                            .width_percent(100.0),
                    ),
                    WidgetNode::container(dots).with_style(
                        Style::new()
                            .flex_row()
                            .main_align(FlexAlign::Center)
                            .cross_align(FlexAlign::Center)
                            .min_height(8.0),
                    ),
                ])
                .with_style(
                    Style::new()
                        .flex_col()
                        .main_align(FlexAlign::SpaceBetween)
                        .cross_align(FlexAlign::Stretch)
                        .gap(4.0)
                        .flex_grow(1.0)
                        .min_height(46.0)
                        .padding(pad_all(Spacing::XXS))
                        .radius(Radius::SM)
                        .bg(if is_sel {
                            with_alpha(t.accent_primary, 26)
                        } else {
                            Color::transparent()
                        })
                        .border_styled(if is_sel {
                            solid_border(1.5, t.accent_primary)
                        } else if is_today {
                            solid_border(1.0, with_alpha(t.accent_primary, 130))
                        } else {
                            hairline_border(t, 28)
                        })
                        .cursor(if in_month {
                            CursorShape::Pointer
                        } else {
                            CursorShape::Default
                        })
                        .transition(Motion::PRESS.duration_ms, Motion::PRESS.easing),
                )
            },
            move || {
                if !in_month {
                    return;
                }
                let next = if sel_sig.get_untracked() == Some(day_num) {
                    None
                } else {
                    Some(day_num)
                };
                sel_sig.set(next);
                if let Some(cb) = &on_sel {
                    cb(next);
                }
            },
            semantics,
        )
    }
}
