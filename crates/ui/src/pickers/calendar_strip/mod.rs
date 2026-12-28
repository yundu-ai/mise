//! [`CalendarDayStrip`]: minimal 7-column month dot grid with a clickable collapse
//! handle that toggles between full-month and compact week view above a day-entry list.

mod view;

use std::rc::Rc;

use ironside_core::semantic::SemanticKey;
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, I18nContext};

pub(super) type EntriesProvider = Rc<dyn Fn(u32) -> Vec<DayEntry>>;

/// Visual indicator attached to a day cell in [`CalendarDayStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDayMark {
    pub day: u32,
    pub count: usize,
    pub muted: bool,
}

impl CalendarDayMark {
    pub const fn new(day: u32, count: usize) -> Self {
        Self {
            day,
            count,
            muted: false,
        }
    }

    pub const fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }
}

/// Entry rendered in the list band beneath the calendar grid for the selected day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayEntry {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
}

impl DayEntry {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            tag: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }
}

/// Number of days in a Gregorian month (`1..=12`).
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month.clamp(1, 12) {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Monday-based weekday (`0` = Mon .. `6` = Sun) using Sakamoto's formula.
fn first_weekday_monday(year: i32, month: u32) -> usize {
    const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = month.clamp(1, 12);
    let y = i64::from(year) - i64::from(m < 3);
    let sun =
        (y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + T[(m - 1) as usize] + 1)
            .rem_euclid(7);
    ((sun + 6) % 7) as usize
}

/// Builds 7-column day slots (`Some(day)` or leading/trailing `None`).
///
/// Full month when `expanded` is `true`; only the week row holding `selected_day` otherwise.
pub fn visible_days_for_mode(
    year: i32,
    month: u32,
    selected_day: u32,
    expanded: bool,
) -> Vec<Option<u32>> {
    let total = days_in_month(year, month);
    let lead = first_weekday_monday(year, month);
    let mut slots: Vec<Option<u32>> = vec![None; lead];
    slots.extend((1..=total).map(Some));
    while slots.len() % 7 != 0 {
        slots.push(None);
    }
    if expanded {
        return slots;
    }
    let row = (lead + (selected_day.clamp(1, total) - 1) as usize) / 7;
    slots[row * 7..(row + 1) * 7].to_vec()
}

/// Minimal calendar day grid with collapse handle and selected-day entry strip.
pub struct CalendarDayStrip {
    pub(super) year: i32,
    pub(super) month: u32,
    pub(super) selected_day: Signal<u32>,
    pub(super) expanded: Signal<bool>,
    pub(super) today: Option<u32>,
    pub(super) i18n: I18nContext,
    pub(super) weekday_labels: Option<[String; 7]>,
    pub(super) marks: Vec<CalendarDayMark>,
    pub(super) entries_provider: Option<EntriesProvider>,
    pub(super) static_entries: Vec<DayEntry>,
    pub(super) on_select_day: Option<Rc<dyn Fn(u32)>>,
    pub(super) on_toggle_expand: Option<Rc<dyn Fn(bool)>>,
    pub(super) semantic_key: Option<SemanticKey>,
}

impl CalendarDayStrip {
    pub fn new(year: i32, month: u32, selected_day: Signal<u32>) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day,
            expanded: Signal::new(true),
            today: None,
            i18n: I18nContext::new(AppLocale::ZhCn),
            weekday_labels: None,
            marks: Vec::new(),
            entries_provider: None,
            static_entries: Vec::new(),
            on_select_day: None,
            on_toggle_expand: None,
            semantic_key: None,
        }
    }

    pub fn expanded(mut self, expanded: Signal<bool>) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn today(mut self, day: Option<u32>) -> Self {
        self.today = day;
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
    pub fn marks(mut self, marks: Vec<CalendarDayMark>) -> Self {
        self.marks = marks;
        self
    }
    pub fn entries(mut self, entries: Vec<DayEntry>) -> Self {
        self.static_entries = entries;
        self
    }
    pub fn entries_for_day(mut self, provider: impl Fn(u32) -> Vec<DayEntry> + 'static) -> Self {
        self.entries_provider = Some(Rc::new(provider));
        self
    }
    pub fn on_select_day(mut self, f: impl Fn(u32) + 'static) -> Self {
        self.on_select_day = Some(Rc::new(f));
        self
    }
    pub fn on_toggle_expand(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_toggle_expand = Some(Rc::new(f));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}
