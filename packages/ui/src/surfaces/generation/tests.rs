use super::{
    AURORA_PALETTE, GenerationCard, GenerationPhase, aurora_stops, aurora_vector, star_field,
    wrap_phase,
};

#[test]
fn phase_wraps_and_sanitises() {
    assert_eq!(wrap_phase(1.25), 0.25);
    assert_eq!(wrap_phase(-0.25), 0.75);
    assert_eq!(wrap_phase(f32::NAN), 0.0);
}

#[test]
fn stops_are_sorted_and_rotate_with_phase() {
    let a = aurora_stops(0.0);
    assert_eq!(a.len(), AURORA_PALETTE.len());
    assert!(a.windows(2).all(|w| w[0].0 <= w[1].0));
    assert_eq!(a[0], (0.0, AURORA_PALETTE[0]));
    let b = aurora_stops(0.1);
    assert!((b[0].0 - 0.1).abs() < 1e-5);
    let wrapped = aurora_stops(1.1);
    assert!(
        wrapped
            .iter()
            .zip(&b)
            .all(|(x, y)| (x.0 - y.0).abs() < 1e-5 && x.1 == y.1)
    );
}

#[test]
fn star_field_is_deterministic_and_in_bounds() {
    let a = star_field(42, 30, 100.0, 50.0);
    assert_eq!(a, star_field(42, 30, 100.0, 50.0));
    assert_ne!(a, star_field(43, 30, 100.0, 50.0));
    assert_eq!(a.len(), 30);
    assert!(
        a.iter()
            .all(|[x, y, r]| (0.0..100.0).contains(x) && (0.0..50.0).contains(y) && *r > 0.0)
    );
}

#[test]
fn aurora_vector_counts_bands_and_stars() {
    let vg = aurora_vector(0.3, 200.0, 300.0, 1.0, 1, 10);
    assert_eq!(vg.primitives.len(), AURORA_PALETTE.len() * 3 + 10);
    let stars_only = aurora_vector(0.3, 200.0, 300.0, 0.0, 1, 10);
    assert_eq!(stars_only.primitives.len(), 10);
}

#[test]
fn phase_opacities() {
    let pending = GenerationPhase::Pending {
        progress: 0.5,
        status: "Processing…".into(),
    };
    assert_eq!(pending.content_opacity(), 0.0);
    assert!((pending.aurora_opacity() - 1.0).abs() < 1e-5);
    let reveal = GenerationPhase::Revealing { progress: 0.25 };
    assert_eq!(reveal.content_opacity(), 0.25);
    assert_eq!(reveal.aurora_opacity(), 0.75);
    assert_eq!(GenerationPhase::Done.aurora_opacity(), 0.0);
    assert_eq!(
        GenerationPhase::Revealing { progress: f32::NAN }.progress(),
        0.0
    );
}

#[test]
fn ring_has_track_and_fill() {
    let card = |p: f32| {
        GenerationCard::new(GenerationPhase::Pending {
            progress: p,
            status: String::new(),
        })
    };
    assert_eq!(card(0.0).build_ring_data(44.0).primitives.len(), 1);
    let vg = card(0.73).build_ring_data(44.0);
    assert_eq!(vg.primitives.len(), 2);
    assert_eq!(vg.description.as_deref(), Some("73%"));
}
