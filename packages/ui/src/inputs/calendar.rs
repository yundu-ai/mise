//! [`MonthCalendar`]: month grid with today / selected / marked / badge states.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    Border, BorderStyle, Color, FlexAlign, FlexDirection, FlexLayout, FontWeight, GridLayout,
    GridTrack, LayoutMode, Style,
};
use ironside_core::text::TextAlign;
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::dates::{
    CalendarCell, Weekday, YearMonthDay, add_days, month_grid, month_name, shift_month,
};
use super::interact::{TOUCH_MIN, Tap, child_key, cursor, press_states};

/// Shared navigation state captured by event handlers.
#[derive(Clone)]
struct Nav {
    shown: Signal<(i32, u32)>,
    selected: Signal<Option<YearMonthDay>>,
    on_select: Option<Rc<dyn Fn(YearMonthDay)>>,
    on_month_change: Option<Rc<dyn Fn(i32, u32)>>,
}

impl Nav {
    fn show(&self, year: i32, month: u32) {
        if self.shown.set_if_changed((year, month))
            && let Some(cb) = &self.on_month_change
        {
            cb(year, month);
        }
    }

    fn select(&self, date: YearMonthDay) {
        if self.selected.set_if_changed(Some(date))
            && let Some(cb) = &self.on_select
        {
            cb(date);
        }
        self.show(date.0, date.1);
    }
}

/// Month view with header arrows; dates are plain `(year, month, day)` tuples.
pub struct MonthCalendar {
    nav: Nav,
    today: Option<YearMonthDay>,
    marked: Vec<YearMonthDay>,
    badges: Vec<(YearMonthDay, String)>,
    week_start: Weekday,
    weekday_labels: [String; 7],
    title_format: Rc<dyn Fn(i32, u32) -> String>,
    cell_size: f32,
    accent: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl MonthCalendar {
    /// Calendar initially showing `month` (`1..=12`) of `year`.
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            nav: Nav {
                shown: Signal::new((year, month.clamp(1, 12))),
                selected: Signal::new(None),
                on_select: None,
                on_month_change: None,
            },
            today: None,
            marked: Vec::new(),
            badges: Vec::new(),
            week_start: Weekday::Monday,
            weekday_labels: ["M", "T", "W", "T", "F", "S", "S"].map(String::from),
            title_format: Rc::new(|y, m| format!("{} {y}", month_name(m))),
            cell_size: TOUCH_MIN,
            accent: None,
            semantic_key: None,
        }
    }

    /// Binds the displayed `(year, month)` to an external signal.
    pub fn displayed(mut self, shown: Signal<(i32, u32)>) -> Self {
        self.nav.shown = shown;
        self
    }

    /// Date drawn as a filled circle.
    pub fn today(mut self, year: i32, month: u32, day: u32) -> Self {
        self.today = Some((year, month, day));
        self
    }

    /// Selected date (outlined circle) bound to a signal.
    pub fn selected(mut self, selected: Signal<Option<YearMonthDay>>) -> Self {
        self.nav.selected = selected;
        self
    }

    /// Dates drawn with a soft tinted circle.
    pub fn marked(mut self, dates: Vec<YearMonthDay>) -> Self {
        self.marked = dates;
        self
    }

    /// Small caption text drawn under specific dates.
    pub fn badges(mut self, badges: Vec<(YearMonthDay, String)>) -> Self {
        self.badges = badges;
        self
    }

    /// First weekday column.
    pub fn week_start(mut self, start: Weekday) -> Self {
        self.week_start = start;
        self
    }

    /// Weekday header labels, always given Monday-first; rotated for Sunday starts.
    pub fn weekday_labels(mut self, labels: [String; 7]) -> Self {
        self.weekday_labels = labels;
        self
    }

    /// Header title formatter (`year`, `month`).
    pub fn title_format(mut self, f: impl Fn(i32, u32) -> String + 'static) -> Self {
        self.title_format = Rc::new(f);
        self
    }

    /// Edge of each day cell in px (minimum 44).
    pub fn cell_size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.cell_size = size.max(TOUCH_MIN);
        }
        self
    }

    /// Today fill / selection outline colour (defaults to `text_primary`).
    pub fn accent_color(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    /// Called when a day is chosen by tap or keyboard.
    pub fn on_select(mut self, f: impl Fn(YearMonthDay) + 'static) -> Self {
        self.nav.on_select = Some(Rc::new(f));
        self
    }

    /// Called when the displayed month changes.
    pub fn on_month_change(mut self, f: impl Fn(i32, u32) + 'static) -> Self {
        self.nav.on_month_change = Some(Rc::new(f));
        self
    }

    /// Exposes the calendar as a `Grid` with one `Button` per day.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Weekday header labels in display order.
    pub fn header_labels(&self) -> Vec<String> {
        let mut labels = self.weekday_labels.to_vec();
        if self.week_start == Weekday::Sunday {
            labels.rotate_right(1);
        }
        labels
    }

    fn arrow(&self, glyph: &'static str, delta: i32, color: Color) -> WidgetNode {
        let nav = self.nav.clone();
        let on_tap: Rc<dyn Fn()> = Rc::new(move || {
            let (y, m) = nav.shown.get_untracked();
            let (y, m) = shift_month(y, m, delta);
            nav.show(y, m);
        });
        Tap::node(
            move || {
                WidgetNode::text(glyph).with_style(Style {
                    font_size: Some(22.0),
                    color: Some(color),
                    width: Some(TOUCH_MIN),
                    height: Some(TOUCH_MIN),
                    text_align: Some(TextAlign::Center),
                    line_height: Some(TOUCH_MIN),
                    cursor: cursor(true),
                    states: press_states(),
                    ..Style::empty()
                })
            },
            Some(on_tap),
        )
    }

    fn cell(&self, cell: CalendarCell, has_badges: bool) -> WidgetNode {
        let t = current_theme_tokens();
        let accent = self.accent.unwrap_or(t.text_primary);
        let date = cell.date();
        let is_today = self.today == Some(date);
        let is_selected = self.nav.selected.get() == Some(date);
        let is_marked = self.marked.contains(&date);
        let badge = self
            .badges
            .iter()
            .find(|(d, _)| *d == date)
            .map(|(_, b)| b.clone());
        let (bg, fg) = if is_today {
            (Some(accent), t.surface_canvas)
        } else if is_marked {
            (Some(t.surface_control), t.text_primary)
        } else if cell.in_month {
            (None, t.text_primary)
        } else {
            (None, t.text_muted)
        };
        let ring = (is_selected && !is_today).then_some(Border {
            width: 1.5,
            color: accent,
            style: BorderStyle::Solid,
        });
        let size = self.cell_size;
        let disc = size - 8.0;
        let height = if has_badges { size + 12.0 } else { size };
        let nav = self.nav.clone();
        let on_tap: Rc<dyn Fn()> = Rc::new(move || nav.select(date));
        let mut node = Tap::node(
            move || {
                let num = WidgetNode::text(cell.day.to_string()).with_style(Style {
                    font_size: Some(15.0),
                    font_weight: Some(if cell.in_month {
                        FontWeight::SemiBold
                    } else {
                        FontWeight::Normal
                    }),
                    color: Some(fg),
                    ..Style::empty()
                });
                let circle = WidgetNode::container(vec![num]).with_style(Style {
                    layout: Some(centered(FlexDirection::Row)),
                    width: Some(disc),
                    height: Some(disc),
                    corner_radius: Some(disc * 0.5),
                    background_color: bg,
                    border: ring,
                    ..Style::empty()
                });
                let mut parts = vec![circle];
                if let Some(text) = &badge {
                    parts.push(WidgetNode::text(text.clone()).with_style(Style {
                        font_size: Some(9.0),
                        color: Some(t.text_muted),
                        ..Style::empty()
                    }));
                }
                WidgetNode::container(parts).with_style(Style {
                    layout: Some(centered(FlexDirection::Column)),
                    width: Some(size),
                    height: Some(height),
                    cursor: cursor(true),
                    states: press_states(),
                    ..Style::empty()
                })
            },
            Some(on_tap),
        );
        if let Some(key) = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, format!("{:04}-{:02}-{:02}", date.0, date.1, date.2)))
        {
            node = node.semantics(
                WidgetSemantics::new(key, SemanticRole::Button)
                    .with_label(format!("{} {} {}", month_name(date.1), date.2, date.0))
                    .with_state(SemanticState {
                        selected: is_selected,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}

fn centered(direction: FlexDirection) -> LayoutMode {
    LayoutMode::Flex(FlexLayout {
        direction,
        main_align: FlexAlign::Center,
        cross_align: FlexAlign::Center,
        gap: 1.0,
    })
}

/// Selection after a navigation key, starting from `anchor`; `None` when unhandled.
pub fn calendar_after_key(anchor: YearMonthDay, key: &Key) -> Option<YearMonthDay> {
    let shift = |delta: i32| {
        let (y, m) = shift_month(anchor.0, anchor.1, delta);
        (y, m, anchor.2.min(super::dates::days_in_month(y, m)))
    };
    Some(match key {
        Key::ArrowRight => add_days(anchor, 1),
        Key::ArrowLeft => add_days(anchor, -1),
        Key::ArrowDown => add_days(anchor, 7),
        Key::ArrowUp => add_days(anchor, -7),
        Key::PageDown => shift(1),
        Key::PageUp => shift(-1),
        _ => return None,
    })
}

impl Component for MonthCalendar {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let nav = self.nav.clone();
        let today = self.today;
        ctx.on_event(move |event| {
            let Event::Keyboard(k) = event else {
                return EventPropagation::Continue;
            };
            let (y, m) = nav.shown.get_untracked();
            let anchor = nav.selected.get_untracked().or(today).unwrap_or((y, m, 1));
            match calendar_after_key(anchor, &k.key) {
                Some(date) => {
                    nav.select(date);
                    EventPropagation::Stop
                }
                None => EventPropagation::Continue,
            }
        });

        let t = current_theme_tokens();
        let (year, month) = self.nav.shown.get();
        let title = WidgetNode::text((self.title_format)(year, month)).with_style(Style {
            font_size: Some(20.0),
            font_weight: Some(FontWeight::Bold),
            color: Some(t.text_title),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        let header = WidgetNode::container(vec![
            title,
            self.arrow("‹", -1, t.text_primary),
            self.arrow("›", 1, t.text_primary),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            ..Style::empty()
        });

        let has_badges = !self.badges.is_empty();
        let mut cells: Vec<WidgetNode> = self
            .header_labels()
            .into_iter()
            .map(|l| {
                WidgetNode::text(l).with_style(Style {
                    font_size: Some(12.0),
                    font_weight: Some(FontWeight::Medium),
                    color: Some(t.text_muted),
                    text_align: Some(TextAlign::Center),
                    width: Some(self.cell_size),
                    ..Style::empty()
                })
            })
            .collect();
        cells.extend(
            month_grid(year, month, self.week_start)
                .into_iter()
                .map(|c| self.cell(c, has_badges)),
        );
        let grid = WidgetNode::container(cells).with_style(Style {
            layout: Some(LayoutMode::Grid(GridLayout {
                columns: vec![GridTrack::Px(self.cell_size); 7],
                rows: Vec::new(),
                column_gap: 2.0,
                row_gap: 4.0,
            })),
            ..Style::empty()
        });
        let mut node = WidgetNode::container(vec![header, grid]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Stretch,
                gap: 8.0,
            })),
            width: Some(self.cell_size * 7.0 + 12.0),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Grid)
                    .with_label((self.title_format)(year, month)),
            );
        }
        node
    }
}
