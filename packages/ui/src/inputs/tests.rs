use ironside_core::component::Key;
use ironside_core::style::Color;
use ironside_reactivity::Signal;

use super::*;

const C: Color = Color::rgb(10, 10, 10);

fn dial() -> ArcDial {
    ArcDial::new(Signal::new(0.0))
        .range(0.0, 300.0)
        .step(5.0)
        .major_every(10)
        .px_per_step(10.0)
        .width(200.0)
}

#[test]
fn snap_clamps_rounds_and_sanitises() {
    assert_eq!(snap(12.4, 0.0, 100.0, 5.0), 10.0);
    assert_eq!(snap(12.6, 0.0, 100.0, 5.0), 15.0);
    assert_eq!(snap(250.0, 0.0, 100.0, 5.0), 100.0);
    assert_eq!(snap(-3.0, 0.0, 100.0, 5.0), 0.0);
    assert_eq!(snap(f64::NAN, 10.0, 100.0, 5.0), 10.0);
    assert_eq!(snap(7.3, 100.0, 0.0, 0.0), 7.3);
}

#[test]
fn dial_ticks_are_centred_and_labelled() {
    let d = dial();
    let ticks = d.visible_ticks(150.0);
    let centre = ticks
        .iter()
        .find(|t| t.value == 150.0)
        .expect("centre tick");
    assert_eq!(centre.offset, 0.0);
    assert!(centre.major);
    assert_eq!(centre.label.as_deref(), Some("150"));
    // half width 90px / 10px per step => 9 ticks each side.
    assert_eq!(ticks.len(), 19);
    assert!(ticks.iter().all(|t| t.offset.abs() <= 90.0));
    assert_eq!(ticks.iter().filter(|t| t.major).count(), 1);
}

#[test]
fn dial_ticks_stop_at_range_edges() {
    let ticks = dial().visible_ticks(0.0);
    assert_eq!(ticks.first().map(|t| t.value), Some(0.0));
    assert!(ticks.iter().all(|t| t.offset >= 0.0));
}

#[test]
fn dial_drag_and_keys_step_the_value() {
    let d = dial();
    assert_eq!(d.drag_value(100.0, -20.0), 110.0);
    assert_eq!(d.drag_value(100.0, 33.0), 85.0);
    assert_eq!(d.drag_value(5.0, 500.0), 0.0);
    assert_eq!(d.key_value(100.0, &Key::ArrowRight), Some(105.0));
    assert_eq!(d.key_value(100.0, &Key::PageDown), Some(50.0));
    assert_eq!(d.key_value(298.0, &Key::PageUp), Some(300.0));
    assert_eq!(d.key_value(0.0, &Key::End), Some(300.0));
    assert_eq!(d.key_value(0.0, &Key::Enter), None);
}

#[test]
fn dial_geometry_has_band_ticks_labels_and_pointer() {
    let vg = dial().build_vector_data(150.0, C, C, C);
    // band + 19 ticks + 1 label + pointer
    assert_eq!(vg.primitives.len(), 22);
    assert_eq!(vg.description.as_deref(), Some("150"));
}

#[test]
fn step_value_respects_bounds() {
    assert_eq!(step_value(50.0, 1, 10.0, 0.0, 100.0), 60.0);
    assert_eq!(step_value(50.0, -3, 10.0, 0.0, 100.0), 40.0);
    assert_eq!(step_value(95.0, 1, 10.0, 0.0, 100.0), 100.0);
    assert_eq!(step_value(5.0, -1, 10.0, 0.0, 100.0), 0.0);
    assert_eq!(step_value(f64::INFINITY, 1, 10.0, 0.0, 100.0), 10.0);
    assert_eq!(step_value(50.0, 0, 10.0, 0.0, 100.0), 50.0);
}

#[test]
fn stepper_disables_buttons_at_bounds() {
    let s = AmountStepper::new(Signal::new(0.0))
        .range(0.0, 100.0)
        .step(10.0);
    assert!(!s.can_step(0.0, -1));
    assert!(s.can_step(0.0, 1));
    assert!(!s.can_step(100.0, 1));
}

#[test]
fn segment_keys_clamp_without_wrapping() {
    assert_eq!(segment_after_key(0, 4, &Key::ArrowRight), Some(1));
    assert_eq!(segment_after_key(3, 4, &Key::ArrowRight), Some(3));
    assert_eq!(segment_after_key(0, 4, &Key::ArrowLeft), Some(0));
    assert_eq!(segment_after_key(9, 4, &Key::ArrowLeft), Some(2));
    assert_eq!(segment_after_key(1, 4, &Key::End), Some(3));
    assert_eq!(segment_after_key(0, 0, &Key::ArrowRight), None);
    assert_eq!(segment_after_key(0, 4, &Key::Enter), None);
}

#[test]
fn tile_keys_move_in_grid() {
    assert_eq!(tile_after_key(0, 6, 3, &Key::ArrowDown), Some(3));
    assert_eq!(tile_after_key(4, 6, 3, &Key::ArrowUp), Some(1));
    assert_eq!(tile_after_key(4, 6, 3, &Key::ArrowDown), Some(5));
    assert_eq!(tile_after_key(5, 6, 3, &Key::ArrowRight), Some(5));
    let tiles = OptionTiles::new(
        vec![TileOption::new("Plane").glyph("✈").subtitle("fast"); 3],
        Signal::new(0),
    );
    assert_eq!(tiles.column_count(), 3);
}

#[test]
fn leap_years_and_month_lengths() {
    assert!(is_leap_year(2024));
    assert!(is_leap_year(2000));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2026));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(days_in_month(2026, 4), 30);
    assert_eq!(days_in_month(2026, 12), 31);
}

#[test]
fn weekday_matches_known_dates() {
    assert_eq!(weekday_of(2024, 1, 1), 0); // Monday
    assert_eq!(weekday_of(2026, 12, 25), 4); // Friday
    assert_eq!(weekday_of(2000, 2, 29), 1); // Tuesday
    assert_eq!(weekday_of(2023, 12, 31), 6); // Sunday
}

#[test]
fn month_and_day_arithmetic_crosses_years() {
    assert_eq!(shift_month(2026, 12, 1), (2027, 1));
    assert_eq!(shift_month(2026, 1, -1), (2025, 12));
    assert_eq!(shift_month(2026, 3, -27), (2023, 12));
    assert_eq!(add_days((2026, 12, 31), 1), (2027, 1, 1));
    assert_eq!(add_days((2024, 3, 1), -1), (2024, 2, 29));
    assert_eq!(add_days((2026, 1, 3), -10), (2025, 12, 24));
}

#[test]
fn month_grid_aligns_first_cell() {
    // December 2025 starts on Monday (matches the reference screenshot layout shift).
    let grid = month_grid(2025, 12, Weekday::Monday);
    assert_eq!(grid.len(), 42);
    assert_eq!(grid[0].date(), (2025, 12, 1));
    assert!(grid[0].in_month);
    // Sunday start puts the previous month's last Sunday first.
    let sun = month_grid(2025, 12, Weekday::Sunday);
    assert_eq!(sun[0].date(), (2025, 11, 30));
    assert!(!sun[0].in_month);
    assert_eq!(sun[1].date(), (2025, 12, 1));
    // January 2027 starts on Friday: four leading December days, crossing the year.
    let jan = month_grid(2027, 1, Weekday::Monday);
    assert_eq!(jan[0].date(), (2026, 12, 28));
    assert_eq!(jan[4].date(), (2027, 1, 1));
    assert_eq!(jan.iter().filter(|c| c.in_month).count(), 31);
    assert_eq!(jan[41].date(), (2027, 2, 7));
}

#[test]
fn calendar_keys_and_labels() {
    assert_eq!(
        calendar_after_key((2026, 12, 31), &Key::ArrowRight),
        Some((2027, 1, 1))
    );
    assert_eq!(
        calendar_after_key((2026, 1, 3), &Key::ArrowUp),
        Some((2025, 12, 27))
    );
    assert_eq!(
        calendar_after_key((2026, 1, 31), &Key::PageDown),
        Some((2026, 2, 28))
    );
    assert_eq!(calendar_after_key((2026, 1, 31), &Key::Enter), None);
    let cal = MonthCalendar::new(2026, 12).week_start(Weekday::Sunday);
    assert_eq!(cal.header_labels()[0], "S");
    assert_eq!(cal.header_labels()[1], "M");
}
