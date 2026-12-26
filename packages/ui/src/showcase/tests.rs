use std::cell::RefCell;
use std::rc::Rc;

use ironside_core::component::{Key, Modifiers};
use ironside_core::geometry::Size;
use ironside_core::scene::DrawCall;
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorPrimitive};
use ironside_core::style::Color;
use ironside_reactivity::Signal;
use ironside_widget::UiTestHarness;

use super::{PopupBookCarousel, PopupScene};

fn scenes() -> Vec<PopupScene> {
    vec![
        PopupScene::new(
            "kitchen",
            "Morning Kitchen",
            Color::rgb(236, 224, 206),
            Color::rgb(220, 204, 184),
            Color::rgb(198, 174, 146),
            Color::rgb(184, 92, 56),
        )
        .subtitle("Warm sunlit counter")
        .model_asset("assets/models/popup_book.glb"),
        PopupScene::new(
            "pantry",
            "Spice Pantry",
            Color::rgb(218, 226, 214),
            Color::rgb(198, 210, 194),
            Color::rgb(174, 160, 140),
            Color::rgb(78, 114, 88),
        ),
        PopupScene::new(
            "bakery",
            "Late Night Bakery",
            Color::rgb(212, 214, 228),
            Color::rgb(192, 194, 212),
            Color::rgb(154, 146, 138),
            Color::rgb(138, 102, 168),
        ),
    ]
}

fn shadow_width(carousel: &PopupBookCarousel, scene: &PopupScene) -> f32 {
    let vg = carousel.build_vector_data(scene);
    vg.primitives
        .iter()
        .find_map(|p| match p {
            VectorPrimitive::Polygon {
                points,
                label: Some(lbl),
                ..
            } if lbl == "book-shadow" => {
                let min_x = points.iter().map(|pt| pt[0]).fold(f32::INFINITY, f32::min);
                let max_x = points
                    .iter()
                    .map(|pt| pt[0])
                    .fold(f32::NEG_INFINITY, f32::max);
                Some(max_x - min_x)
            }
            _ => None,
        })
        .expect("shadow polygon")
}

#[test]
fn popup_book_fold_angle_interpolates_geometry_and_sanitises_input() {
    let s = scenes();
    let closed = PopupBookCarousel::new(s.clone(), Signal::new(0)).fold_angle(0.0);
    let half = PopupBookCarousel::new(s.clone(), Signal::new(0)).fold_angle(0.5);
    let open = PopupBookCarousel::new(s.clone(), Signal::new(0)).fold_angle(1.0);
    let nan = PopupBookCarousel::new(s.clone(), Signal::new(0)).fold_angle(f32::NAN);

    let w_closed = shadow_width(&closed, &s[0]);
    let w_half = shadow_width(&half, &s[0]);
    let w_open = shadow_width(&open, &s[0]);
    assert!(w_closed < w_half && w_half < w_open);
    assert_eq!(shadow_width(&nan, &s[0]), w_closed);

    for prim in open.build_vector_data(&s[0]).primitives {
        if let VectorPrimitive::Polygon { points, .. } = prim {
            for [x, y] in points {
                assert!(x.is_finite() && y.is_finite());
            }
        }
    }
}

#[test]
fn popup_book_carousel_switches_scenes_with_arrow_keys() {
    let current = Signal::new(0usize);
    let observed = Rc::new(RefCell::new(Vec::new()));
    let observed_cb = Rc::clone(&observed);
    let carousel = PopupBookCarousel::new(scenes(), current.clone())
        .fold_angle(0.95)
        .on_change(move |idx| observed_cb.borrow_mut().push(idx))
        .semantic_key(SemanticKey::new("showcase/popup-book").unwrap());

    let mut harness = UiTestHarness::mount(carousel, Size::new(720.0, 480.0));
    let texts = harness.rendered_texts();
    assert!(texts.iter().any(|t| t == "Morning Kitchen"));
    assert!(texts.iter().any(|t| t == "assets/models/popup_book.glb"));
    assert!(
        harness
            .scene()
            .draw_calls
            .iter()
            .any(|dc| matches!(dc, DrawCall::VectorGraphic { .. }))
    );

    let sem = harness.semantic_tree().expect("semantic tree");
    let fig = sem
        .get_by_key(&SemanticKey::new("showcase/popup-book").unwrap())
        .expect("figure node");
    assert_eq!(fig.role, SemanticRole::Figure);
    assert_eq!(fig.value.as_deref(), Some("1 / 3"));

    let root = harness.root_id();
    let _ = harness.runtime_mut().set_focus(Some(root));
    let _ = harness.press_key(Key::ArrowRight, Modifiers::default());
    assert_eq!(current.get(), 1);
    assert!(harness.rendered_texts().iter().any(|t| t == "Spice Pantry"));

    let _ = harness.press_key(Key::ArrowLeft, Modifiers::default());
    let _ = harness.press_key(Key::ArrowLeft, Modifiers::default());
    assert_eq!(current.get(), 2);
    assert!(
        harness
            .rendered_texts()
            .iter()
            .any(|t| t == "Late Night Bakery")
    );
    assert_eq!(*observed.borrow(), vec![1, 0, 2]);
}
