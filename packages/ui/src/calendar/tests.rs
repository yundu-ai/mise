use ironside_core::style::Color;

use super::notebook::{
    CalendarEventBadge, NotebookDay, build_spiral_rings, shift_year_month, week_row_for_day,
};

fn sample_days() -> Vec<NotebookDay> {
    let mut days = vec![
        NotebookDay::new(30, false),
        NotebookDay::new(1, true).events(vec![
            CalendarEventBadge::new("e1", "房租")
                .detail("月度固定支出")
                .value_text("-3500")
                .accent(Color::rgb(239, 68, 68)),
        ]),
    ];
    for d in 2..=20 {
        days.push(NotebookDay::new(d, true));
    }
    days
}

#[test]
fn week_row_for_day_locates_current_month_only() {
    let days = sample_days();
    assert_eq!(week_row_for_day(&days, 30), None);
    assert_eq!(week_row_for_day(&days, 1), Some(0));
    assert_eq!(week_row_for_day(&days, 6), Some(0));
    assert_eq!(week_row_for_day(&days, 7), Some(1));
    assert_eq!(week_row_for_day(&days, 14), Some(2));
    assert_eq!(week_row_for_day(&[], 1), None);
}

#[test]
fn shift_year_month_wraps_across_years() {
    assert_eq!(shift_year_month(2026, 12, 1), (2027, 1));
    assert_eq!(shift_year_month(2026, 1, -1), (2025, 12));
    assert_eq!(shift_year_month(2026, 6, 0), (2026, 6));
}

#[test]
fn spiral_rings_build_expected_primitives() {
    let metal = Color::rgb(160, 165, 172);
    let hole = Color::rgba(0, 0, 0, 80);
    let vg = build_spiral_rings(320.0, 10, metal, hole);
    assert_eq!(vg.primitives.len(), 30);
    assert_eq!(vg.view_box[2], 320.0);

    let empty = build_spiral_rings(0.0, 10, metal, hole);
    assert!(empty.primitives.is_empty());
}
