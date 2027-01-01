use super::run;

#[test]
fn offline_exports_require_a_marked_kitchen_and_an_existing_meal() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    assert!(run(dir, "export").is_err());
    std::fs::write(dir.join(".lan-rehearsal"), []).unwrap();
    assert!(run(dir, "export").is_err());
    let (rt, _) = mise_runtime::MiseRuntime::open_persistent(dir, Default::default()).unwrap();
    let recipe = rt.snapshot().recipes[0].id;
    assert!(
        rt.add_meal_plan_entry(
            &mise_runtime::local_day(0),
            mise_core::MealSlot::Dinner,
            recipe,
            2.
        )
        .applied
    );
    drop(rt);
    run(dir, "export").unwrap();
}
