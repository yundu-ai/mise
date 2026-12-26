//! [`CalendarDayStrip`]: minimal 7-column month dot grid with a clickable collapse
//! handle that toggles between full-month and compact week view above a day-entry list.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, WidgetNode,
    WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{CursorShape, FlexAlign, FontWeight, GridLayout, GridTrack, Style};
use ironside_core::text::TextAlign;
use ironside_reactivity::Signal;
use ironside_widget::ThemeTokens;

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, pad_all, pad_xy, solid_border,
    with_alpha,
};

type EntriesProvider = Rc<dyn Fn(u32) -> Vec<DayEntry>>;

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

struct TapRegion {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Rc<dyn Fn()>,
}

impl TapRegion {
    fn node(child: impl Fn() -> WidgetNode + 'static, on_tap: impl Fn() + 'static) -> WidgetNode {
        WidgetNode::component(Self {
            child: Rc::new(child),
            on_tap: Rc::new(on_tap),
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
        (self.child)()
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

/// Minimal calendar day grid with collapse handle and selected-day entry strip.
pub struct CalendarDayStrip {
    year: i32,
    month: u32,
    selected_day: Signal<u32>,
    expanded: Signal<bool>,
    today: Option<u32>,
    weekday_labels: [String; 7],
    marks: Vec<CalendarDayMark>,
    entries_provider: Option<EntriesProvider>,
    static_entries: Vec<DayEntry>,
    on_select_day: Option<Rc<dyn Fn(u32)>>,
    on_toggle_expand: Option<Rc<dyn Fn(bool)>>,
    semantic_key: Option<SemanticKey>,
}

impl CalendarDayStrip {
    pub fn new(year: i32, month: u32, selected_day: Signal<u32>) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day,
            expanded: Signal::new(true),
            today: None,
            weekday_labels: ["一", "二", "三", "四", "五", "六", "日"].map(String::from),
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
    pub fn weekday_labels(mut self, labels: [impl Into<String>; 7]) -> Self {
        self.weekday_labels = labels.map(Into::into);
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

impl Component for CalendarDayStrip {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let selected = self
            .selected_day
            .get()
            .clamp(1, days_in_month(self.year, self.month));
        let expanded = self.expanded.get();
        let mut grid_children: Vec<WidgetNode> = self
            .weekday_labels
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
            let (sel_sig, on_sel) = (self.selected_day.clone(), self.on_select_day.clone());
            let mut cell = TapRegion::node(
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
            );
            if let Some(parent) = &self.semantic_key {
                if let Ok(key) = SemanticKey::new(format!("{}/day-{day}", parent.as_str())) {
                    cell = cell.semantics(
                        WidgetSemantics::new(key, SemanticRole::Button)
                            .with_label(format!("{}月{day}日", self.month))
                            .with_state(SemanticState {
                                selected: is_sel,
                                ..SemanticState::default()
                            }),
                    );
                }
            }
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

        let (exp_sig, on_toggle) = (self.expanded.clone(), self.on_toggle_expand.clone());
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
        );

        let entries = match &self.entries_provider {
            Some(provider) => provider(selected),
            None => self.static_entries.clone(),
        };
        let entry_nodes: Vec<WidgetNode> = if entries.is_empty() {
            vec![
                WidgetNode::text(format!("{}月{selected}日暂无条目", self.month)).with_style(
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
                    .with_label(format!("{}年{}月", self.year, self.month))
                    .with_state(SemanticState {
                        expanded: Some(expanded),
                        ..SemanticState::default()
                    }),
            );
        }
        root
    }
}
