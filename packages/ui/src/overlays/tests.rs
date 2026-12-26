use ironside_core::style::Color;

use super::{
    CheckStep, PageDirection, ScanFrame, StepState, VerificationSheet, completed, corner_paths,
    next_index, progress_label, scan_band_top, stagger_ease, stagger_offset,
};
use ironside_core::component::WidgetNode;

fn steps(states: &[StepState]) -> Vec<CheckStep> {
    states
        .iter()
        .enumerate()
        .map(|(i, s)| CheckStep::new(format!("segment {i}"), *s))
        .collect()
}

#[test]
fn stagger_settles_at_rest_and_starts_displaced() {
    for i in 0..4 {
        assert_eq!(stagger_offset(i, 4, 1.0), (0.0, 0.0));
        let (_, dy) = stagger_offset(i, 4, 0.0);
        assert!(dy < 0.0, "tile {i} should start raised");
    }
    // Outer tiles start pulled towards the centre from opposite sides.
    assert!(stagger_offset(0, 4, 0.0).0 > 0.0);
    assert!(stagger_offset(3, 4, 0.0).0 < 0.0);
}

#[test]
fn stagger_is_ordered_by_index_and_sanitised() {
    let first = stagger_ease(0, 4, 0.3);
    let last = stagger_ease(3, 4, 0.3);
    assert!(first > last);
    assert_eq!(stagger_ease(2, 4, f32::NAN), 0.0);
    assert_eq!(stagger_ease(0, 0, 2.0), 1.0);
    assert_eq!(stagger_offset(9, 1, 0.0).0, 0.0);
}

#[test]
fn progress_label_counts_current_step() {
    use StepState::*;
    assert_eq!(progress_label(&steps(&[Pending; 5])), "Checking 1 of 5");
    let s = steps(&[Passed, Passed, Checking, Pending, Pending]);
    assert_eq!(completed(&s), 2);
    assert_eq!(progress_label(&s), "Checking 3 of 5");
    let done = steps(&[Passed, Failed, Passed]);
    assert_eq!(completed(&done), 3);
    assert_eq!(progress_label(&done), "Checking 3 of 3");
    assert_eq!(progress_label(&[]), "Checking 0 of 0");
}

#[test]
fn sheet_subtitle_fn_and_all_passed() {
    use StepState::*;
    let sheet = VerificationSheet::new("lena", steps(&[Passed, Checking]))
        .subtitle_fn(|n, t| format!("{n}/{t}"));
    assert_eq!(sheet.subtitle(), "2/2");
    assert!(!sheet.all_passed());
    assert!(VerificationSheet::new("x", steps(&[Passed, Passed])).all_passed());
    assert!(!VerificationSheet::new("x", Vec::new()).all_passed());
}

#[test]
fn corner_paths_trace_four_l_shapes() {
    let [tl, tr, br, bl] = corner_paths(100.0, 200.0, 20.0, 0.0);
    assert_eq!(tl, "M 0.00 20.00 L 0.00 0.00 L 20.00 0.00");
    assert_eq!(tr, "M 80.00 0.00 L 100.00 0.00 L 100.00 20.00");
    assert_eq!(br, "M 100.00 180.00 L 100.00 200.00 L 80.00 200.00");
    assert_eq!(bl, "M 20.00 200.00 L 0.00 200.00 L 0.00 180.00");
}

#[test]
fn corner_length_is_clamped_to_half_the_frame() {
    let [tl, ..] = corner_paths(40.0, 40.0, 100.0, 0.0);
    assert_eq!(tl, "M 0.00 20.00 L 0.00 0.00 L 20.00 0.00");
    let [tl, ..] = corner_paths(f32::NAN, 10.0, 5.0, 0.0);
    assert!(tl.starts_with("M 0.00 0.00"));
}

#[test]
fn scan_band_stays_inside_frame() {
    assert_eq!(scan_band_top(100.0, 0.0, 10.0), 0.0);
    assert_eq!(scan_band_top(100.0, 0.5, 10.0), 45.0);
    assert_eq!(scan_band_top(100.0, 1.0, 10.0), 90.0);
    assert_eq!(scan_band_top(100.0, f32::INFINITY, 10.0), 0.0);
}

#[test]
fn scan_frame_vector_has_four_corners() {
    let vg = ScanFrame::new(WidgetNode::empty())
        .size(200.0, 300.0)
        .build_vector_data(Color::white());
    assert_eq!(vg.primitives.len(), 4);
    assert_eq!(vg.view_box, [0.0, 0.0, 200.0, 300.0]);
}

#[test]
fn next_index_respects_edges_and_wrap() {
    use PageDirection::*;
    assert_eq!(next_index(0, 3, Next, false), Some(1));
    assert_eq!(next_index(2, 3, Next, false), None);
    assert_eq!(next_index(2, 3, Next, true), Some(0));
    assert_eq!(next_index(0, 3, Previous, false), None);
    assert_eq!(next_index(0, 3, Previous, true), Some(2));
    assert_eq!(next_index(9, 3, Previous, false), Some(1));
    assert_eq!(next_index(0, 0, Next, true), None);
    assert_eq!(next_index(0, 1, Next, true), None);
}
