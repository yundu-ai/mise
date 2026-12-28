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

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
}

#[test]
fn notebook_calendar_isolates_en_and_zh_contexts() {
    use ironside_core::geometry::Size;
    use ironside_core::semantic::SemanticKey;
    use ironside_reactivity::Signal;
    use ironside_widget::UiTestHarness;
    use mise_i18n::{AppLocale, I18nContext};

    use super::notebook::NotebookCalendar;

    let en = I18nContext::new(AppLocale::EnUs);
    let zh = I18nContext::new(AppLocale::ZhCn);
    let days_en = vec![
        NotebookDay::new(1, true).events(vec![CalendarEventBadge::new("e1", "Dinner")]),
        NotebookDay::new(2, true),
    ];
    let days_zh = vec![
        NotebookDay::new(1, true).events(vec![CalendarEventBadge::new("e1", "晚餐")]),
        NotebookDay::new(2, true),
    ];

    let h_en = UiTestHarness::mount(
        NotebookCalendar::new(2026, 12)
            .locale(&en)
            .days(days_en)
            .selected_day(Signal::new(Some(1)))
            .semantic_key(SemanticKey::new("cal/en").unwrap()),
        Size::new(380.0, 480.0),
    );
    let h_zh = UiTestHarness::mount(
        NotebookCalendar::new(2026, 12)
            .locale(&zh)
            .days(days_zh)
            .selected_day(Signal::new(Some(1)))
            .semantic_key(SemanticKey::new("cal/zh").unwrap()),
        Size::new(380.0, 480.0),
    );

    let en_texts = h_en.rendered_texts();
    assert!(en_texts.iter().any(|t| t == "December 2026"));
    assert!(en_texts.iter().any(|t| t == "Mo"));
    assert!(en_texts.iter().any(|t| t == "Dec 1"));
    assert!(en_texts.iter().any(|t| t == "1 entry"));
    assert!(en_texts.iter().all(|t| !has_cjk(t)), "en={en_texts:?}");
    let en_sem = h_en.semantic_tree().unwrap();
    let en_grid = en_sem
        .get_by_key(&SemanticKey::new("cal/en").unwrap())
        .unwrap();
    assert_eq!(
        en_grid.label.as_deref(),
        Some("December 2026 notebook calendar")
    );
    assert!(!has_cjk(en_grid.label.as_deref().unwrap()));
    assert_eq!(
        en_sem
            .get_by_key(&SemanticKey::new("cal/en/day-1").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Dec 1")
    );

    let zh_texts = h_zh.rendered_texts();
    assert!(zh_texts.iter().any(|t| t == "2026年12月"));
    assert!(zh_texts.iter().any(|t| t == "一"));
    assert!(zh_texts.iter().any(|t| t == "12月1日"));
    assert!(zh_texts.iter().any(|t| t == "共 1 条记录"));
    assert_eq!(
        h_zh.semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("cal/zh").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("2026年12月活页月历")
    );

    // Empty-day drawer text stays isolated in English.
    let h_empty_en = UiTestHarness::mount(
        NotebookCalendar::new(2026, 12)
            .locale(&en)
            .days(vec![NotebookDay::new(2, true)])
            .selected_day(Signal::new(Some(2))),
        Size::new(380.0, 480.0),
    );
    let empty_texts = h_empty_en.rendered_texts();
    assert!(empty_texts.iter().any(|t| t == "No entries for this day"));
    assert!(
        empty_texts.iter().all(|t| !has_cjk(t)),
        "empty={empty_texts:?}"
    );
}
