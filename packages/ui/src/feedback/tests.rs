use ironside_core::geometry::Size;
use ironside_core::scene::DrawCall;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::Color;
use ironside_reactivity::Signal;
use ironside_widget::UiTestHarness;

use super::{
    CheckStatus, VerificationCheck, VerificationSheet, check_badge_vector, is_all_settled,
    is_all_verified, progress_summary,
};

fn sample_checks(statuses: &[CheckStatus]) -> Vec<VerificationCheck> {
    statuses
        .iter()
        .enumerate()
        .map(|(i, s)| VerificationCheck::new(format!("c{i}"), format!("Check item {i}"), s.clone()))
        .collect()
}

#[test]
fn progress_summary_formats_pending_checking_verified_and_failed() {
    use CheckStatus::*;
    assert_eq!(progress_summary(&[]), "Checking 0 of 0");
    assert_eq!(
        progress_summary(&sample_checks(&[Pending, Pending, Pending])),
        "Checking 1 of 3"
    );
    assert_eq!(
        progress_summary(&sample_checks(&[Verified, Checking, Pending])),
        "Checking 2 of 3"
    );
    assert_eq!(
        progress_summary(&sample_checks(&[Verified, Verified])),
        "Verified"
    );
    assert_eq!(
        progress_summary(&sample_checks(&[
            Verified,
            Failed("timeout".into()),
            Verified
        ])),
        "1 failed of 3"
    );
    assert!(is_all_settled(&sample_checks(&[
        Verified,
        Failed("x".into())
    ])));
    assert!(!is_all_verified(&sample_checks(&[
        Verified,
        Failed("x".into())
    ])));
    assert!(is_all_verified(&sample_checks(&[Verified, Verified])));
}

#[test]
fn badge_vector_contains_circle_and_mark() {
    let ok = check_badge_vector(true, Color::rgb(34, 197, 94));
    assert_eq!(ok.primitives.len(), 2);
    let err = check_badge_vector(false, Color::rgb(239, 68, 68));
    assert_eq!(err.primitives.len(), 2);
}

#[test]
fn verification_sheet_shows_progress_and_auto_collapses_when_complete() {
    let in_progress = VerificationSheet::new(
        "Recipe Bundle",
        sample_checks(&[
            CheckStatus::Verified,
            CheckStatus::Checking,
            CheckStatus::Failed("missing photo".into()),
        ]),
    )
    .semantic_key(SemanticKey::new("feedback/verify").unwrap());

    let h = UiTestHarness::mount(in_progress, Size::new(400.0, 320.0));
    let texts = h.rendered_texts();
    assert!(texts.iter().any(|t| t == "Recipe Bundle"));
    assert!(texts.iter().any(|t| t == "Checking 2 of 3"));
    assert!(texts.iter().any(|t| t == "missing photo"));
    let vector_count = h
        .scene()
        .draw_calls
        .into_iter()
        .filter(|dc| matches!(dc, DrawCall::VectorGraphic { .. }))
        .count();
    assert_eq!(vector_count, 2);

    let sem = h.semantic_tree().expect("semantic tree");
    let status = sem
        .get_by_key(&SemanticKey::new("feedback/verify").unwrap())
        .expect("status node");
    assert_eq!(status.role, SemanticRole::Status);
    assert!(status.state.busy);

    let expanded = Signal::new(false);
    let done = VerificationSheet::new(
        "Recipe Bundle",
        sample_checks(&[CheckStatus::Verified, CheckStatus::Verified]),
    )
    .expanded(expanded.clone())
    .semantic_key(SemanticKey::new("feedback/verify").unwrap());

    let mut h_done = UiTestHarness::mount(done, Size::new(400.0, 220.0));
    let compact = h_done.rendered_texts();
    assert!(compact.iter().any(|t| t == "Verified"));
    assert!(compact.iter().any(|t| t == "Details"));
    assert!(!compact.iter().any(|t| t == "Check item 0"));

    expanded.set(true);
    h_done.update();
    let reopened = h_done.rendered_texts();
    assert!(reopened.iter().any(|t| t == "Check item 0"));
    assert!(reopened.iter().any(|t| t == "Check item 1"));
    assert!(reopened.iter().any(|t| t == "Collapse"));
}
