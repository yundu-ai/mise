use ironside_core::component::Key;
use ironside_core::style::Color;
use ironside_widget::ThemeTokens;

use super::arc_dial::{ArcDialPicker, value_from_arc_ratio};
use super::calendar_strip::{CalendarDayMark, DayEntry, days_in_month, visible_days_for_mode};
use super::stage_picker::{AmountStepper, StageVariant, build_stage_vector, step_clamped};
use ironside_reactivity::Signal;

fn test_tokens() -> ThemeTokens {
    ThemeTokens::dark()
}

#[test]
fn value_from_arc_ratio_clamps_swaps_and_snaps() {
    assert_eq!(value_from_arc_ratio(0.0, 0.0, 100.0, 5.0), 0.0);
    assert_eq!(value_from_arc_ratio(1.0, 0.0, 100.0, 5.0), 100.0);
    assert_eq!(value_from_arc_ratio(0.51, 0.0, 100.0, 5.0), 50.0);
    assert_eq!(value_from_arc_ratio(-0.4, 10.0, 50.0, 2.0), 10.0);
    assert_eq!(value_from_arc_ratio(1.8, 10.0, 50.0, 2.0), 50.0);
    assert_eq!(value_from_arc_ratio(f32::NAN, 20.0, 60.0, 1.0), 20.0);
    assert_eq!(value_from_arc_ratio(0.5, 100.0, 0.0, 10.0), 50.0);
}

#[test]
fn arc_dial_keys_and_vector_primitives() {
    let dial = ArcDialPicker::new(Signal::new(50.0))
        .range(0.0, 100.0)
        .step(5.0)
        .tick_count(21)
        .major_every(5)
        .unit("g");
    assert_eq!(dial.next_key_value(50.0, &Key::ArrowRight), Some(55.0));
    assert_eq!(dial.next_key_value(50.0, &Key::ArrowLeft), Some(45.0));
    assert_eq!(dial.next_key_value(98.0, &Key::ArrowRight), Some(100.0));
    assert_eq!(dial.next_key_value(50.0, &Key::Enter), None);

    let vg = dial.build_vector_data(50.0, test_tokens());
    assert!(vg.primitives.len() >= 23);
    assert_eq!(vg.description.as_deref(), Some("50 g"));
}

#[test]
fn amount_stepper_respects_range_bounds() {
    assert_eq!(step_clamped(50.0, 1, 10.0, 0.0, 100.0), 60.0);
    assert_eq!(step_clamped(95.0, 1, 10.0, 0.0, 100.0), 100.0);
    assert_eq!(step_clamped(5.0, -2, 10.0, 0.0, 100.0), 0.0);

    let stepper = AmountStepper::new(Signal::new(0.0))
        .range(0.0, 100.0)
        .step(10.0);
    assert!(!stepper.can_step(0.0, -1));
    assert!(stepper.can_step(0.0, 1));
    assert!(!stepper.can_step(100.0, 1));
}

#[test]
fn stage_vector_varies_by_variant_and_open_state() {
    let plane = StageVariant::new("paper_plane", "纸飞机")
        .subtitle("轻盈直达")
        .model_asset("assets/models/paper_plane.glb")
        .accent(Color::rgb(59, 130, 246));
    let closed_vg = build_stage_vector(&plane, false, test_tokens());
    let opened_vg = build_stage_vector(&plane, true, test_tokens());
    assert_eq!(closed_vg.title, "纸飞机");
    assert_eq!(
        closed_vg.description.as_deref(),
        Some("assets/models/paper_plane.glb")
    );
    assert_ne!(closed_vg.primitives, opened_vg.primitives);

    let envelope = StageVariant::new("envelope", "信封");
    let env_vg = build_stage_vector(&envelope, true, test_tokens());
    assert_ne!(env_vg.primitives, opened_vg.primitives);
}

#[test]
fn calendar_strip_month_and_compact_week_slots() {
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);

    let full = visible_days_for_mode(2026, 12, 15, true);
    assert_eq!(full.len() % 7, 0);
    assert_eq!(full.iter().filter(|d| d.is_some()).count(), 31);

    let week = visible_days_for_mode(2026, 12, 15, false);
    assert_eq!(week.len(), 7);
    assert!(week.contains(&Some(15)));

    let mark = CalendarDayMark::new(15, 3).muted(true);
    assert!(mark.muted);
    let entry = DayEntry::new("e1", "晨间打卡")
        .subtitle("08:30")
        .tag("完成");
    assert_eq!(entry.tag.as_deref(), Some("完成"));
}

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
}

#[test]
fn calendar_strip_and_stage_picker_isolate_locales() {
    use ironside_core::geometry::Size;
    use ironside_core::semantic::SemanticKey;
    use ironside_widget::UiTestHarness;
    use mise_i18n::{AppLocale, I18nContext};

    use super::calendar_strip::CalendarDayStrip;
    use super::stage_picker::StagePicker;

    let en = I18nContext::new(AppLocale::EnUs);
    let zh = I18nContext::new(AppLocale::ZhCn);

    let strip_en = UiTestHarness::mount(
        CalendarDayStrip::new(2026, 12, Signal::new(15))
            .locale(&en)
            .semantic_key(SemanticKey::new("strip/en").unwrap()),
        Size::new(360.0, 420.0),
    );
    let strip_zh = UiTestHarness::mount(
        CalendarDayStrip::new(2026, 12, Signal::new(15))
            .locale(&zh)
            .semantic_key(SemanticKey::new("strip/zh").unwrap()),
        Size::new(360.0, 420.0),
    );

    let en_texts = strip_en.rendered_texts();
    assert!(en_texts.iter().any(|t| t == "Mo"));
    assert!(en_texts.iter().any(|t| t == "No entries on Dec 15"));
    assert!(en_texts.iter().all(|t| !has_cjk(t)), "en={en_texts:?}");
    let en_sem = strip_en.semantic_tree().unwrap();
    assert_eq!(
        en_sem
            .get_by_key(&SemanticKey::new("strip/en").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("December 2026")
    );
    assert_eq!(
        en_sem
            .get_by_key(&SemanticKey::new("strip/en/day-15").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Dec 15")
    );

    let zh_texts = strip_zh.rendered_texts();
    assert!(zh_texts.iter().any(|t| t == "一"));
    assert!(zh_texts.iter().any(|t| t == "12月15日暂无条目"));
    assert_eq!(
        strip_zh
            .semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("strip/zh").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("2026年12月")
    );

    let variants = vec![StageVariant::new("card", "Classic")];
    let stage_en_closed = UiTestHarness::mount(
        StagePicker::new(Signal::new(50.0), variants.clone())
            .locale(&en)
            .opened(Signal::new(false)),
        Size::new(360.0, 520.0),
    );
    let stage_en_open = UiTestHarness::mount(
        StagePicker::new(Signal::new(50.0), variants)
            .locale(&en)
            .opened(Signal::new(true)),
        Size::new(360.0, 520.0),
    );
    let stage_zh = UiTestHarness::mount(
        StagePicker::new(Signal::new(50.0), vec![StageVariant::new("card", "经典")])
            .locale(&zh)
            .opened(Signal::new(false)),
        Size::new(360.0, 520.0),
    );

    let ec = stage_en_closed.rendered_texts();
    assert!(ec.iter().any(|t| t == "Preview"));
    assert!(ec.iter().any(|t| t == "Open"));
    assert!(ec.iter().all(|t| !has_cjk(t)), "closed={ec:?}");

    let eo = stage_en_open.rendered_texts();
    assert!(eo.iter().any(|t| t == "Opened"));
    assert!(eo.iter().any(|t| t == "Opened · Collapse"));
    assert!(eo.iter().all(|t| !has_cjk(t)), "open={eo:?}");

    let zt = stage_zh.rendered_texts();
    assert!(zt.iter().any(|t| t == "预览态"));
    assert!(zt.iter().any(|t| t == "打开"));
}
