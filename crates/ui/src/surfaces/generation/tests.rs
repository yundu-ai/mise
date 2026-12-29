use super::{
    AURORA_PALETTE, GenerationCard, GenerationPhase, aurora_stops, aurora_vector, star_field,
    wrap_phase,
};
use crate::CardAction;
use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::geometry::{Insets, Point, Size};
use ironside_core::style::{LayoutMode, Style};
use ironside_widget::UiTestHarness;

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

struct DoneCardProbe;

impl Component for DoneCardProbe {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let card = GenerationCard::new(GenerationPhase::Done)
            .size(240.0, 220.0)
            .actions(vec![CardAction::new("重播", "replay", || {})])
            .into_node();
        WidgetNode::container(vec![card]).with_style(Style {
            layout: Some(LayoutMode::Flex(Default::default())),
            padding: Some(Insets::all(20.0)),
            ..Style::empty()
        })
    }
}

#[test]
fn done_card_tap_reveals_action_rail() {
    let mut harness = UiTestHarness::mount(DoneCardProbe, Size::new(400.0, 400.0));
    assert!(!harness.rendered_texts().iter().any(|t| t == "重播"));

    // Card sits at (20, 20) with size 240x220; tap its centre, away from the rail's button corner.
    let _ = harness.click_at(Point::new(140.0, 130.0));
    harness.update();
    assert!(
        harness.rendered_texts().iter().any(|t| t == "重播"),
        "expected tapping the done card to reveal its action rail"
    );
}

struct RebuildProbe {
    tick: ironside_reactivity::Signal<i32>,
}

impl Component for RebuildProbe {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let _ = self.tick.get();
        let card = GenerationCard::new(GenerationPhase::Done)
            .size(240.0, 220.0)
            .actions(vec![CardAction::new("重播", "replay", || {})])
            .into_node();
        WidgetNode::container(vec![card]).with_style(Style {
            layout: Some(LayoutMode::Flex(Default::default())),
            padding: Some(Insets::all(20.0)),
            ..Style::empty()
        })
    }
}

#[test]
fn done_card_touch_tap_survives_parent_rebuild() {
    use ironside_core::component::{PointerButton, PointerEvent, PointerType};
    use ironside_core::scene::DrawCall;
    use ironside_engine::layout::{Constraints, LayoutTree, MonospaceTextMeasurer, SceneBuilder};
    use ironside_engine::runtime::Runtime;

    let tick = ironside_reactivity::Signal::new(0i32);
    let mut runtime = Runtime::new();
    let _root_id = runtime.mount(RebuildProbe { tick });
    let viewport = Size::new(400.0, 400.0);
    let measurer = MonospaceTextMeasurer::default();
    let mut layout = LayoutTree::new();
    let relayout = |runtime: &Runtime, layout: &mut LayoutTree| {
        if let Some(tree) = runtime.widget_tree() {
            layout.sync_widget_tree(tree);
            layout.compute(Constraints::tight(viewport), &measurer);
        }
    };
    let texts = |runtime: &Runtime, layout: &LayoutTree| -> Vec<String> {
        let mut out = Vec::new();
        if let Some(scene) = SceneBuilder::build_for_runtime(runtime, layout) {
            for dc in scene.draw_calls {
                if let DrawCall::Text { text, .. } = dc {
                    out.push(text);
                }
            }
        }
        out
    };
    relayout(&runtime, &mut layout);
    assert!(!texts(&runtime, &layout).iter().any(|t| t == "重播"));

    let point = Point::new(140.0, 130.0);
    let hit = runtime.hit_test_with_overlays(&layout, point);
    let target = hit.expect("card is hit");
    let mut down = PointerEvent::down(target, (point.x, point.y), PointerButton::Left);
    down.pointer_type = PointerType::Touch;
    runtime
        .dispatch_pointer_with_layout(&layout, Some(target), down)
        .expect("dispatch touch down");
    runtime.update();
    relayout(&runtime, &mut layout);
    assert!(
        texts(&runtime, &layout).iter().any(|t| t == "重播"),
        "touch down on the done card should reveal the action rail"
    );

    // The mobile host ticks every 100 ms and rebuilds the parent preview component.
    tick.set(1);
    runtime.update();
    relayout(&runtime, &mut layout);
    assert!(
        texts(&runtime, &layout).iter().any(|t| t == "重播"),
        "action rail should stay open across a parent rebuild"
    );
}
