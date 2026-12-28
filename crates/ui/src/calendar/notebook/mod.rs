//! [`NotebookCalendar`]: spiral-bound monthly notebook calendar with stacked event
//! badges and an inline detail drawer that expands directly under the active week row.

mod cell;
mod drawer;
mod rings;

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{BorderSides, Color, FlexAlign, FontWeight, Position, Style};
use ironside_core::text::TextAlign;
use ironside_reactivity::Signal;
use mise_i18n::{
    AppLocale, FluentArgs, FluentValue, I18nContext, format_month_name, format_month_year,
    format_weekday_narrow,
};

use crate::theme::{Radius, Spacing, active_tokens, hairline_border, pad_xy, soft_shadow};

use self::drawer::render_drawer;
use self::rings::RING_STRIP_HEIGHT;
pub use self::rings::build_spiral_rings;

type SummaryFormatter = Rc<dyn Fn(&NotebookDay) -> String>;
type DaysProvider = Rc<dyn Fn(i32, u32) -> Vec<NotebookDay>>;

/// Single event badge shown inside a day cell dot stack and expanded week drawer.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarEventBadge {
    pub id: String,
    pub title: String,
    pub detail: Option<String>,
    pub value_text: Option<String>,
    pub accent: Option<Color>,
}

impl CalendarEventBadge {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
            value_text: None,
            accent: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.value_text = Some(text.into());
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
}

/// One cell in the 7-column [`NotebookCalendar`] grid.
#[derive(Debug, Clone, PartialEq)]
pub struct NotebookDay {
    pub day: u32,
    pub in_current_month: bool,
    pub events: Vec<CalendarEventBadge>,
}

impl NotebookDay {
    pub fn new(day: u32, in_current_month: bool) -> Self {
        Self {
            day,
            in_current_month,
            events: Vec::new(),
        }
    }

    pub fn events(mut self, events: Vec<CalendarEventBadge>) -> Self {
        self.events = events;
        self
    }
}

/// Returns the 0-based week row index containing `target_day` within the current month.
///
/// Days belonging to neighbouring months (`in_current_month == false`) are ignored.
pub fn week_row_for_day(days: &[NotebookDay], target_day: u32) -> Option<usize> {
    days.iter()
        .position(|d| d.in_current_month && d.day == target_day)
        .map(|idx| idx / 7)
}

/// Shifts `(year, month)` by `delta` months across year boundaries.
pub fn shift_year_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let idx = i64::from(year) * 12 + i64::from(month.clamp(1, 12) - 1) + i64::from(delta);
    (idx.div_euclid(12) as i32, idx.rem_euclid(12) as u32 + 1)
}

/// Spiral-bound monthly notebook calendar with inline weekly event drawer.
pub struct NotebookCalendar {
    pub(super) shown: Signal<(i32, u32)>,
    pub(super) selected_day: Signal<Option<u32>>,
    static_days: Vec<NotebookDay>,
    days_provider: Option<DaysProvider>,
    pub(super) today: Option<u32>,
    ring_count: usize,
    width: f32,
    pub(super) i18n: I18nContext,
    weekday_labels: Option<[String; 7]>,
    summary_formatter: Option<SummaryFormatter>,
    on_prev_month: Option<Rc<dyn Fn(i32, u32)>>,
    on_next_month: Option<Rc<dyn Fn(i32, u32)>>,
    pub(super) on_select_day: Option<Rc<dyn Fn(Option<u32>)>>,
    pub(super) semantic_key: Option<SemanticKey>,
}

impl NotebookCalendar {
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            shown: Signal::new((year, month.clamp(1, 12))),
            selected_day: Signal::new(None),
            static_days: Vec::new(),
            days_provider: None,
            today: None,
            ring_count: 11,
            width: 344.0,
            i18n: I18nContext::new(AppLocale::ZhCn),
            weekday_labels: None,
            summary_formatter: None,
            on_prev_month: None,
            on_next_month: None,
            on_select_day: None,
            semantic_key: None,
        }
    }

    pub fn shown(mut self, shown: Signal<(i32, u32)>) -> Self {
        self.shown = shown;
        self
    }
    pub fn selected_day(mut self, selected: Signal<Option<u32>>) -> Self {
        self.selected_day = selected;
        self
    }
    pub fn days(mut self, days: Vec<NotebookDay>) -> Self {
        self.static_days = days;
        self
    }
    pub fn days_provider(
        mut self,
        provider: impl Fn(i32, u32) -> Vec<NotebookDay> + 'static,
    ) -> Self {
        self.days_provider = Some(Rc::new(provider));
        self
    }
    pub fn today(mut self, day: Option<u32>) -> Self {
        self.today = day;
        self
    }
    pub fn ring_count(mut self, count: usize) -> Self {
        self.ring_count = count;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(240.0);
        }
        self
    }
    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn weekday_labels(mut self, labels: [impl Into<String>; 7]) -> Self {
        self.weekday_labels = Some(labels.map(Into::into));
        self
    }
    pub fn summary_formatter(mut self, f: impl Fn(&NotebookDay) -> String + 'static) -> Self {
        self.summary_formatter = Some(Rc::new(f));
        self
    }
    pub fn on_prev_month(mut self, f: impl Fn(i32, u32) + 'static) -> Self {
        self.on_prev_month = Some(Rc::new(f));
        self
    }
    pub fn on_next_month(mut self, f: impl Fn(i32, u32) + 'static) -> Self {
        self.on_next_month = Some(Rc::new(f));
        self
    }
    pub fn on_select_day(mut self, f: impl Fn(Option<u32>) + 'static) -> Self {
        self.on_select_day = Some(Rc::new(f));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}

impl Component for NotebookCalendar {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let (year, month) = self.shown.get();
        let selected = self.selected_day.get();
        let days = match &self.days_provider {
            Some(provider) => provider(year, month),
            None => self.static_days.clone(),
        };
        let active_row = selected.and_then(|d| week_row_for_day(&days, d));
        let locale = self.i18n.locale();
        let weekdays = self.weekday_labels.clone().unwrap_or_else(|| {
            [1, 2, 3, 4, 5, 6, 0].map(|w| format_weekday_narrow(w, locale).to_string())
        });

        let header = WidgetNode::container(vec![
            self.arrow("‹", -1, self.on_prev_month.clone(), t),
            WidgetNode::text(format_month_year(year, month, locale)).with_style(
                Style::new()
                    .font_size(18.0)
                    .font_weight(FontWeight::Bold)
                    .color(t.text_title)
                    .text_align(TextAlign::Center)
                    .flex_grow(1.0),
            ),
            self.arrow("›", 1, self.on_next_month.clone(), t),
        ])
        .with_style(
            Style::new()
                .flex_row()
                .main_align(FlexAlign::SpaceBetween)
                .cross_align(FlexAlign::Center)
                .gap(Spacing::XS),
        );

        let weekday_row = WidgetNode::container(
            weekdays
                .iter()
                .map(|l| {
                    WidgetNode::text(l.clone()).with_style(
                        Style::new()
                            .font_size(11.0)
                            .font_weight(FontWeight::Medium)
                            .color(t.text_muted)
                            .text_align(TextAlign::Center)
                            .flex_grow(1.0),
                    )
                })
                .collect(),
        )
        .with_style(
            Style::new()
                .flex_row()
                .main_align(FlexAlign::Start)
                .cross_align(FlexAlign::Center)
                .gap(2.0)
                .padding(pad_xy(0.0, Spacing::XXS))
                .border_sides(BorderSides {
                    bottom: Some(hairline_border(t, 55)),
                    ..BorderSides::default()
                }),
        );

        let mut body_rows = vec![header, weekday_row];
        for (row_idx, chunk) in days.chunks(7).enumerate() {
            let mut row_cells: Vec<WidgetNode> = chunk
                .iter()
                .map(|item| self.day_cell(item, month, selected, t))
                .collect();
            while row_cells.len() < 7 {
                row_cells.push(WidgetNode::empty().with_style(Style::new().flex_grow(1.0)));
            }
            body_rows.push(
                WidgetNode::container(row_cells).with_style(
                    Style::new()
                        .flex_row()
                        .main_align(FlexAlign::Start)
                        .cross_align(FlexAlign::Stretch)
                        .gap(3.0),
                ),
            );
            if active_row == Some(row_idx) {
                if let Some(active_day) = chunk
                    .iter()
                    .find(|d| d.in_current_month && selected == Some(d.day))
                {
                    let summary = match &self.summary_formatter {
                        Some(f) => f(active_day),
                        None => self
                            .i18n
                            .t_count("widget-notebook-summary", active_day.events.len() as i64),
                    };
                    body_rows.push(render_drawer(month, active_day, summary, &self.i18n, t));
                }
            }
        }

        let rings = WidgetNode::vector_graphic(Arc::new(build_spiral_rings(
            self.width,
            self.ring_count,
            Color::rgb(164, 170, 178),
            Color::rgba(0, 0, 0, 82),
        )))
        .with_style(
            Style::new()
                .position(Position::Absolute)
                .size(self.width, RING_STRIP_HEIGHT)
                .z_index(1),
        );

        let paper = WidgetNode::container(body_rows).with_style(
            Style::new()
                .flex_col()
                .main_align(FlexAlign::Start)
                .cross_align(FlexAlign::Stretch)
                .gap(Spacing::XS)
                .width(self.width)
                .margin(Insets::new(RING_STRIP_HEIGHT * 0.45, 0.0, 0.0, 0.0))
                .padding(Insets::new(
                    RING_STRIP_HEIGHT * 0.55 + Spacing::XS,
                    Spacing::SM,
                    Spacing::SM,
                    Spacing::SM,
                ))
                .radius(Radius::LG)
                .bg(t.surface_panel)
                .border_styled(hairline_border(t, 55))
                .shadow(soft_shadow(6.0, 20.0, 22)),
        );

        let mut root = WidgetNode::container(vec![paper, rings])
            .with_style(Style::new().stack().width(self.width).flex_shrink(0.0));
        if let Some(key) = &self.semantic_key {
            let mut args = FluentArgs::new();
            args.set("year", year.to_string());
            args.set(
                "month",
                if locale == AppLocale::ZhCn {
                    FluentValue::from(month)
                } else {
                    FluentValue::from(format_month_name(month, locale))
                },
            );
            root = root.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Grid)
                    .with_label(self.i18n.t_args("widget-notebook-month-aria", &args)),
            );
        }
        root
    }
}
