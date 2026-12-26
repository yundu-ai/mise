use std::cell::RefCell;
use std::rc::Rc;

use ironside_core::component::{Key, Modifiers};
use ironside_core::geometry::Size;
use ironside_core::scene::DrawCall;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::Color;
use ironside_reactivity::Signal;
use ironside_widget::UiTestHarness;

use super::quick_action_fan::fan_pose;
use super::{
    CutoutItem, CutoutItemGrid, DockItem, FloatingCapsuleDock, QuickAction, QuickActionFan,
};

#[test]
fn floating_capsule_dock_renders_items_and_active_semantics() {
    let active = Signal::new("home".to_owned());
    let dock = FloatingCapsuleDock::new(
        vec![
            DockItem::new("home", "Home", "⌂"),
            DockItem::new("list", "List", "☰"),
        ],
        vec![DockItem::new("timer", "Timer", "◷")],
        active.clone(),
    )
    .primary_glyph("＋")
    .primary_label("Add")
    .semantic_key(SemanticKey::new("nav/dock").unwrap());

    assert_eq!(dock.total_items(), 4);
    let mut harness = UiTestHarness::mount(dock, Size::new(420.0, 96.0));
    let texts = harness.rendered_texts();
    assert!(texts.iter().any(|t| t == "＋"));
    assert!(texts.iter().any(|t| t == "⌂"));
    assert!(texts.iter().any(|t| t == "☰"));
    assert!(texts.iter().any(|t| t == "◷"));

    let sem = harness.semantic_tree().expect("semantic tree");
    let root_nav = sem
        .get_by_key(&SemanticKey::new("nav/dock").unwrap())
        .expect("dock node");
    assert_eq!(root_nav.role, SemanticRole::Nav);
    let home = sem
        .get_by_key(&SemanticKey::new("nav/dock/item-home").unwrap())
        .expect("home item");
    assert!(home.state.selected);
    let list = sem
        .get_by_key(&SemanticKey::new("nav/dock/item-list").unwrap())
        .expect("list item");
    assert!(!list.state.selected);

    active.set("list".to_owned());
    harness.update();
    let sem_after = harness.semantic_tree().expect("semantic tree");
    assert!(
        sem_after
            .get_by_key(&SemanticKey::new("nav/dock/item-list").unwrap())
            .expect("list item")
            .state
            .selected
    );
}

#[test]
fn cutout_grid_auto_categories_filters_and_emits_plate_vectors() {
    let items = vec![
        CutoutItem::new("egg", "Soft Egg", "6x", "Protein", "🥚").badge("×6"),
        CutoutItem::new("rice", "Jasmine Rice", "12x", "Grains", "🍚")
            .accent(Color::rgb(210, 160, 90)),
        CutoutItem::new("tofu", "Silken Tofu", "4x", "Protein", "◻"),
    ];
    let category = Signal::new("All".to_owned());
    let grid = CutoutItemGrid::new(items, category.clone())
        .columns(3)
        .semantic_key(SemanticKey::new("nav/cutout").unwrap());

    assert_eq!(grid.resolved_categories(), vec!["All", "Protein", "Grains"]);
    assert_eq!(grid.filtered_items().len(), 3);

    let mut harness = UiTestHarness::mount(grid, Size::new(420.0, 480.0));
    let vectors = harness
        .scene()
        .draw_calls
        .into_iter()
        .filter(|dc| matches!(dc, DrawCall::VectorGraphic { .. }))
        .count();
    assert_eq!(vectors, 3);
    assert!(harness.rendered_texts().iter().any(|t| t == "×6"));

    category.set("Protein".to_owned());
    harness.update();
    let texts = harness.rendered_texts();
    assert!(texts.iter().any(|t| t == "Soft Egg"));
    assert!(texts.iter().any(|t| t == "Silken Tofu"));
    assert!(!texts.iter().any(|t| t == "Jasmine Rice"));
}

#[test]
fn fan_pose_is_symmetric_around_center() {
    let (y0, a0, z0) = fan_pose(0, 3);
    let (y1, a1, z1) = fan_pose(1, 3);
    let (y2, a2, z2) = fan_pose(2, 3);
    assert!((y0 - y2).abs() < 1e-4);
    assert!(y0 > y1);
    assert!((a0 + a2).abs() < 1e-4);
    assert_eq!(a1, 0.0);
    assert!(z1 > z0 && z1 > z2);
}

#[test]
fn quick_action_fan_handles_keyboard_navigation_select_and_escape() {
    let open = Signal::new(false);
    let focus = Signal::new(0usize);
    let picked: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let picked_cb = Rc::clone(&picked);
    let actions = vec![
        QuickAction::new("scan", "⌘", "Scan").description("Capture notes"),
        QuickAction::new("new", "+", "New").description("Blank draft"),
        QuickAction::new("import", "↓", "Import"),
    ];
    let fan = QuickActionFan::new(open.clone(), actions)
        .focused_index(focus.clone())
        .on_select(move |id| *picked_cb.borrow_mut() = Some(id))
        .semantic_key(SemanticKey::new("nav/fan").unwrap());

    let mut harness = UiTestHarness::mount(fan, Size::new(720.0, 480.0));
    assert!(harness.rendered_texts().iter().any(|t| t == "+"));
    assert!(!harness.runtime().has_modal_overlay());

    open.set(true);
    harness.update();
    assert!(harness.runtime().has_modal_overlay());
    assert!(harness.rendered_texts().iter().any(|t| t == "×"));

    let root = harness.root_id();
    let _ = harness.runtime_mut().set_focus(Some(root));
    let _ = harness.press_key(Key::ArrowRight, Modifiers::default());
    assert_eq!(focus.get(), 1);
    let _ = harness.press_key(Key::ArrowLeft, Modifiers::default());
    assert_eq!(focus.get(), 0);
    let _ = harness.press_key(Key::ArrowLeft, Modifiers::default());
    assert_eq!(focus.get(), 2);

    let _ = harness.press_key(Key::Enter, Modifiers::default());
    assert!(!open.get());
    assert_eq!(picked.borrow().as_deref(), Some("import"));

    open.set(true);
    harness.update();
    let root = harness.root_id();
    let _ = harness.runtime_mut().set_focus(Some(root));
    let _ = harness.press_key(Key::Escape, Modifiers::default());
    assert!(!open.get());
    assert!(!harness.runtime().has_modal_overlay());
}
