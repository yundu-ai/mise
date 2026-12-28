use std::cell::RefCell;
use std::rc::Rc;

use ironside_core::geometry::{Point, Size};
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorColor, VectorPrimitive};
use ironside_core::style::Color;
use ironside_core::types::WidgetId;
use ironside_core::widget::WidgetTree;
use ironside_reactivity::Signal;
use ironside_widget::{ThemeTokens, UiTestHarness};

use super::bubble_pack::BubbleItem;
use super::{
    BubbleItem as FlatBubbleItem, BubblePack, BubblePackChart, BubblePlacement, CircularGauge,
    DotMeter, DotState, GaugeRing, GaugeStyle, GaugeVariant, MiniBarChart, pack_bubbles,
    pack_circles,
};

fn sample_hierarchy() -> Vec<BubbleItem> {
    vec![
        BubbleItem::new("prep", "备菜", 180.0)
            .subtitle("食材与切配")
            .children(vec![
                BubbleItem::new("prep_veg", "蔬菜", 110.0).subtitle("洗净切丝"),
                BubbleItem::new("prep_meat", "肉类", 70.0).subtitle("腌制"),
            ]),
        BubbleItem::new("cook", "烹饪", 95.0).subtitle("火候与调味"),
        BubbleItem::new("plate", "装盘", 40.0).subtitle("点缀"),
    ]
}

fn find_widget_by_semantic_key(
    tree: &WidgetTree,
    root: WidgetId,
    key: &SemanticKey,
) -> Option<WidgetId> {
    let widget = tree.get(root)?;
    if widget.semantics().is_some_and(|s| &s.key == key) {
        return Some(root);
    }
    for &child in widget.children() {
        if let Some(found) = find_widget_by_semantic_key(tree, child, key) {
            return Some(found);
        }
    }
    None
}

fn center_of_key(harness: &UiTestHarness, key_str: &str) -> Point<f32> {
    let key = SemanticKey::new(key_str).expect("valid key");
    let tree = harness.runtime().widget_tree().expect("mounted tree");
    let wid = find_widget_by_semantic_key(tree, tree.root_id(), &key).expect("widget with key");
    let geom = harness.layout().geometry(wid).expect("layout geometry");
    Point::new(
        geom.rect.x + geom.rect.width * 0.5,
        geom.rect.y + geom.rect.height * 0.5,
    )
}

fn overlaps(a: &BubblePlacement, b: &BubblePlacement) -> bool {
    let d = ((a.cx - b.cx).powi(2) + (a.cy - b.cy).powi(2)).sqrt();
    d < a.r + b.r - 1e-2
}

#[test]
fn pack_bubbles_has_zero_overlap_and_stays_in_bounds() {
    let items = vec![
        BubbleItem::new("a", "A", 420.0),
        BubbleItem::new("b", "B", 260.0),
        BubbleItem::new("c", "C", 180.0),
        BubbleItem::new("d", "D", 120.0),
        BubbleItem::new("e", "E", 85.0),
        BubbleItem::new("f", "F", 40.0),
    ];
    let (w, h) = (320.0, 220.0);
    let out = pack_bubbles(&items, w, h, 4.0);
    assert_eq!(out.len(), items.len());
    for (i, a) in out.iter().enumerate() {
        assert!(
            a.cx - a.r >= -1e-2 && a.cx + a.r <= w + 1e-2,
            "x bounds: {a:?}"
        );
        assert!(
            a.cy - a.r >= -1e-2 && a.cy + a.r <= h + 1e-2,
            "y bounds: {a:?}"
        );
        for b in &out[(i + 1)..] {
            assert!(!overlaps(a, b), "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn pack_bubbles_area_is_monotonic_and_deterministic() {
    let items = vec![
        BubbleItem::new("small", "S", 10.0),
        BubbleItem::new("large", "L", 90.0),
        BubbleItem::new("mid", "M", 40.0),
        BubbleItem::new("zero", "Z", 0.0),
        BubbleItem::new("nan", "N", f64::NAN),
    ];
    let first = pack_bubbles(&items, 260.0, 200.0, 3.0);
    let second = pack_bubbles(&items, 260.0, 200.0, 3.0);
    assert_eq!(first.len(), second.len());
    for (a, b) in first.iter().zip(second.iter()) {
        assert_eq!(a.id, b.id);
        assert_eq!(a.cx, b.cx);
        assert_eq!(a.cy, b.cy);
        assert_eq!(a.r, b.r);
        assert_eq!(a.value.to_bits(), b.value.to_bits());
    }
    assert!(first[1].r > first[2].r && first[2].r > first[0].r);
    assert_eq!(first[3].r, 0.0);
    assert_eq!(first[4].r, 0.0);
    let area_ratio = (first[1].r / first[0].r).powi(2);
    assert!((area_ratio - 9.0).abs() < 0.3, "ratio={area_ratio}");
}

#[test]
fn bubble_pack_chart_drills_down_and_returns() {
    let selected = Signal::new(None);
    let events: Rc<RefCell<Vec<Option<String>>>> = Rc::new(RefCell::new(Vec::new()));
    let events_cb = Rc::clone(&events);
    let root_key = SemanticKey::new("charts/prep_bubbles").expect("valid key");

    let chart = BubblePackChart::new(sample_hierarchy())
        .selected(selected)
        .title("耗时分布")
        .width(300.0)
        .height(200.0)
        .semantic_key(root_key.clone())
        .on_select(move |id| events_cb.borrow_mut().push(id));

    let mut harness = UiTestHarness::mount(chart, Size::new(420.0, 640.0));
    let sem_before = harness.semantic_tree().expect("semantic tree");
    assert!(sem_before.get_by_key(&root_key).is_some());
    assert!(harness.rendered_texts().iter().any(|t| t == "备菜"));

    // Click the row for "prep" to drill into its children.
    let prep_pt = center_of_key(&harness, "charts/prep_bubbles/row:prep");
    harness.click_at(prep_pt).expect("click prep row");
    assert_eq!(selected.get().as_deref(), Some("prep"));
    assert!(harness.rendered_texts().iter().any(|t| t == "蔬菜"));
    assert!(harness.rendered_texts().iter().any(|t| t == "‹ 返回"));

    // Click the back button to return to the top level.
    let back_pt = center_of_key(&harness, "charts/prep_bubbles/back");
    harness.click_at(back_pt).expect("click back");
    assert_eq!(selected.get(), None);
    assert!(harness.rendered_texts().iter().any(|t| t == "烹饪"));
    assert_eq!(events.borrow().len(), 2);
}

#[test]
fn bubble_pack_vector_data_dims_unselected_siblings() {
    let tokens = ThemeTokens::dark();
    let chart = BubblePackChart::new(sample_hierarchy());
    let vg = chart.build_vector_data(Some("cook"), tokens);
    let circles: Vec<(Option<&str>, Option<VectorColor>)> = vg
        .primitives
        .iter()
        .filter_map(|p| match p {
            VectorPrimitive::Circle { label, fill, .. } => Some((label.as_deref(), *fill)),
            _ => None,
        })
        .collect();
    assert!(circles.iter().any(|(l, _)| *l == Some("bubble:cook")));
    assert!(circles.iter().any(|(l, _)| *l == Some("halo:cook")));
    assert!(circles.iter().any(|(l, _)| *l == Some("bubble:prep")));
    // Unselected sibling receives a translucent dimmed fill.
    let sibling_fill = circles
        .iter()
        .find_map(|(l, f)| (*l == Some("bubble:prep")).then_some(*f))
        .flatten();
    assert!(matches!(sibling_fill, Some(VectorColor::Fixed(c)) if c.a < 230));
}

#[test]
fn circular_gauge_all_seven_variants_emit_primitives_and_meter_semantics() {
    let tokens = ThemeTokens::dark();
    let variants = [
        ("grad", GaugeVariant::GradientArc),
        ("dots", GaugeVariant::DotRingTimer),
        ("open", GaugeVariant::OpenArcProgress),
        ("radar", GaugeVariant::OrbitalRadar),
        ("clock", GaugeVariant::AnalogClock),
        ("compass", GaugeVariant::CompassRing),
        ("seg", GaugeVariant::SegmentedRing),
    ];

    for (slug, variant) in variants {
        let key = SemanticKey::new(format!("charts/gauge:{slug}")).expect("valid key");
        let gauge = CircularGauge::new(0.68)
            .variant(variant)
            .size(160.0)
            .display_value("68")
            .label(slug)
            .accent(Color::rgb(64, 158, 255))
            .secondary_accent(Color::rgb(52, 211, 153))
            .segments(12)
            .hand_angles(90.0, 180.0, 270.0)
            .heading_deg(45.0)
            .semantic_key(key.clone());

        let vg = gauge.build_vector_data(tokens);
        assert!(!vg.primitives.is_empty(), "{slug} produced no primitives");
        for prim in &vg.primitives {
            match prim {
                VectorPrimitive::Circle {
                    cx,
                    cy,
                    r,
                    fill,
                    stroke,
                    ..
                } => {
                    assert!(cx.is_finite() && cy.is_finite() && r.is_finite());
                    assert!(fill.is_none_or(|c| matches!(c, VectorColor::Fixed(_))));
                    assert!(stroke.is_none_or(|c| matches!(c, VectorColor::Fixed(_))));
                }
                VectorPrimitive::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    stroke,
                    ..
                } => {
                    assert!(x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite());
                    assert!(stroke.is_none_or(|c| matches!(c, VectorColor::Fixed(_))));
                }
                VectorPrimitive::Polyline { points, stroke, .. }
                | VectorPrimitive::Polygon { points, stroke, .. } => {
                    assert!(!points.is_empty());
                    assert!(stroke.is_none_or(|c| matches!(c, VectorColor::Fixed(_))));
                }
                _ => panic!("unexpected primitive variant in {slug}"),
            }
        }

        let harness = UiTestHarness::mount(gauge, Size::new(220.0, 220.0));
        let sem = harness.semantic_tree().expect("semantic tree");
        let node = sem.get_by_key(&key).expect("meter semantic node");
        assert_eq!(node.role, SemanticRole::Meter);
        assert_eq!(node.label.as_deref(), Some(slug));
    }
}

#[test]
fn clock_and_compass_geometry_responds_to_angles() {
    let tokens = ThemeTokens::dark();
    let clock_a = CircularGauge::new(0.5)
        .variant(GaugeVariant::AnalogClock)
        .hand_angles(0.0, 90.0, 180.0)
        .build_vector_data(tokens);
    let clock_b = CircularGauge::new(0.5)
        .variant(GaugeVariant::AnalogClock)
        .hand_angles(120.0, 240.0, 300.0)
        .build_vector_data(tokens);
    assert_ne!(clock_a.primitives, clock_b.primitives);

    let compass_a = CircularGauge::new(0.0)
        .variant(GaugeVariant::CompassRing)
        .heading_deg(0.0)
        .build_vector_data(tokens);
    let compass_b = CircularGauge::new(0.0)
        .variant(GaugeVariant::CompassRing)
        .heading_deg(135.0)
        .build_vector_data(tokens);
    assert_ne!(compass_a.primitives, compass_b.primitives);
}

#[test]
fn existing_chart_controls_mount_and_pack_circles() {
    let circles = pack_circles(&[10.0, 20.0, 30.0], 200.0, 140.0, 4.0);
    assert_eq!(circles.len(), 3);
    assert!(circles[2].r > circles[0].r);

    let bar = MiniBarChart::new(vec![
        ("M".into(), 1.0),
        ("T".into(), 3.0),
        ("W".into(), 2.0),
    ]);
    assert!(
        UiTestHarness::mount(bar, Size::new(200.0, 100.0))
            .semantic_tree()
            .is_some()
    );

    let meter = DotMeter::new(vec![DotState::Filled, DotState::Accent, DotState::Empty]);
    assert!(
        UiTestHarness::mount(meter, Size::new(200.0, 60.0))
            .semantic_tree()
            .is_some()
    );

    let ring = GaugeRing::new(0.65, "65%").style(GaugeStyle::Arc);
    assert!(
        UiTestHarness::mount(ring, Size::new(120.0, 120.0))
            .semantic_tree()
            .is_some()
    );

    let pack = BubblePack::new(vec![
        FlatBubbleItem::new("A", "10", 10.0),
        FlatBubbleItem::new("B", "20", 20.0),
    ]);
    assert!(
        UiTestHarness::mount(pack, Size::new(260.0, 200.0))
            .semantic_tree()
            .is_some()
    );
}

#[test]
fn bubble_pack_chart_isolates_en_and_zh_back_labels() {
    use mise_i18n::{AppLocale, I18nContext};

    let has_cjk = |s: &str| s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c));
    let items = vec![
        BubbleItem::new("prep", "Prep", 100.0).children(vec![BubbleItem::new("veg", "Veg", 100.0)]),
    ];
    let en = I18nContext::new(AppLocale::EnUs);
    let zh = I18nContext::new(AppLocale::ZhCn);

    let h_en = UiTestHarness::mount(
        BubblePackChart::new(items.clone())
            .locale(&en)
            .selected(Signal::new(Some("prep".into())))
            .semantic_key(SemanticKey::new("bp/en").unwrap()),
        Size::new(360.0, 480.0),
    );
    let h_zh = UiTestHarness::mount(
        BubblePackChart::new(items)
            .locale(&zh)
            .selected(Signal::new(Some("prep".into())))
            .semantic_key(SemanticKey::new("bp/zh").unwrap()),
        Size::new(360.0, 480.0),
    );

    let en_texts = h_en.rendered_texts();
    assert!(en_texts.iter().any(|t| t == "‹ Back"));
    assert!(en_texts.iter().all(|t| !has_cjk(t)), "en={en_texts:?}");
    assert_eq!(
        h_en.semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("bp/en/back").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Back")
    );

    assert!(h_zh.rendered_texts().iter().any(|t| t == "‹ 返回"));
    assert_eq!(
        h_zh.semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("bp/zh/back").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("返回")
    );
}
