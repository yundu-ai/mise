//! Collapsible weekly/monthly meal-plan calendar strip built on `mise_ui::CalendarDayStrip`.

use std::collections::BTreeMap;

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::semantic::SemanticKey;
use ironside_reactivity::Signal;
use mise_core::MealSlot;
use mise_i18n::I18nContext;
use mise_ui::{CalendarDayMark, CalendarDayStrip, DayEntry};

use crate::state::MiseUiState;

/// Interactive week/month strip highlighting planned dates and listing the selected day's dishes.
pub(super) struct MealCalendarStrip {
    year: i32,
    month: u32,
    today: u32,
    i18n: I18nContext,
    marks: Vec<CalendarDayMark>,
    day_entries: BTreeMap<u32, Vec<DayEntry>>,
}

impl MealCalendarStrip {
    pub(super) fn node(snap: &MiseUiState) -> WidgetNode {
        let today_iso = mise_runtime::local_day(0);
        let (year, month, today) = parse_iso_ymd(&today_iso).unwrap_or((2026, 1, 1));
        let i18n = snap.i18n.clone();

        let mut day_entries: BTreeMap<u32, Vec<DayEntry>> = BTreeMap::new();
        for entry in &snap.meal_plan {
            let Some((y, m, d)) = parse_iso_ymd(&entry.date) else {
                continue;
            };
            if y != year || m != month {
                continue;
            }
            let title = snap
                .recipes
                .iter()
                .find(|r| r.id == entry.recipe_id)
                .map(|r| r.title.clone())
                .unwrap_or_else(|| i18n.t("meal-untitled-recipe"));
            let slot_label = match entry.slot {
                MealSlot::Breakfast => i18n.t("meal-slot-breakfast"),
                MealSlot::Lunch => i18n.t("meal-slot-lunch"),
                MealSlot::Dinner => i18n.t("meal-slot-dinner"),
            };
            let mut args = mise_i18n::FluentArgs::new();
            args.set("count", entry.servings);
            let servings_label = i18n.t_args("servings-count", &args);
            day_entries.entry(d).or_default().push(
                DayEntry::new(entry.id.to_string(), title)
                    .subtitle(servings_label)
                    .tag(slot_label),
            );
        }

        let marks: Vec<CalendarDayMark> = day_entries
            .iter()
            .map(|(&day, list)| CalendarDayMark::new(day, list.len()))
            .collect();

        WidgetNode::component(Self {
            year,
            month,
            today,
            i18n,
            marks,
            day_entries,
        })
    }
}

impl Component for MealCalendarStrip {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let today = self.today;
        let selected_day = ctx.use_state("mise_meal_calendar_day", move || Signal::new(today));
        let expanded = ctx.use_state("mise_meal_calendar_expanded", || Signal::new(false));
        let entries_map = self.day_entries.clone();

        WidgetNode::component(
            CalendarDayStrip::new(self.year, self.month, selected_day)
                .expanded(expanded)
                .today(Some(self.today))
                .locale(&self.i18n)
                .marks(self.marks.clone())
                .entries_for_day(move |day| entries_map.get(&day).cloned().unwrap_or_default())
                .semantic_key(
                    SemanticKey::new("mise/meal_plan/calendar_strip").expect("valid key"),
                ),
        )
    }
}

fn parse_iso_ymd(iso: &str) -> Option<(i32, u32, u32)> {
    let mut parts = iso.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    Some((year, month, day))
}
