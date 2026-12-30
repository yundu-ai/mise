//! U1: persistent household rehearsal with synthetic sources and no platform services.
use mise_core::MealSlot;
use mise_features::{MiseUiState, ThemeAppearance};
use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions};
use mise_store::MiseStore;

fn check_list(state: &MiseUiState, expected: &[(&str, f64, &str)]) {
    assert_eq!(
        state.shopping_list.len(),
        expected.len(),
        "{:?}",
        state.shopping_list
    );
    for &(name, quantity, unit) in expected {
        let row = state
            .shopping_list
            .iter()
            .find(|r| r.ingredient_name == name)
            .unwrap();
        assert_eq!(row.amounts.len(), 1);
        assert_eq!(row.amounts[0].quantity, Some(quantity), "{name}");
        assert_eq!(row.amounts[0].unit.as_deref(), Some(unit));
    }
}

#[test]
fn three_dinners_from_inbox_to_one_cook_log() {
    let dir = tempfile::tempdir().unwrap();
    let open = || {
        let (rt, _) = MiseRuntime::open_persistent(
            dir.path(),
            RuntimeBootstrapOptions {
                seed_starter_pack: false,
                register_builtin_plugins: true,
            },
        )
        .unwrap();
        MiseUiState::from_runtime(rt, 390., ThemeAppearance::Light)
    };
    let mut s = open();
    s.skip_onboarding();
    let mut ids = Vec::new();
    for (date, raw, title, ingredients) in [
        (
            "2026-12-30",
            "家里常做的番茄炒蛋",
            "番茄炒蛋",
            "番茄 | 250 g\n鸡蛋 | 2 个",
        ),
        ("2026-12-31", "清蒸茄子做法", "清蒸茄子", "茄子 | 300 g"),
        (
            "2027-01-01",
            "https://example.invalid/soup",
            "番茄汤",
            "番茄 | 250 g\n盐 | 0.25 勺",
        ),
    ] {
        s.submit_inbox_capture(raw);
        assert_eq!(s.recipes.len(), ids.len());
        assert_eq!(s.pending_drafts.len(), 1);
        let draft = s.pending_drafts[0].id;
        assert_eq!(s.sources[&draft], raw);
        s.review(draft);
        s.edit_form.title = title.into();
        s.edit_form.ingredients = ingredients.into();
        s.edit_form.steps = "备菜\n煮熟".into();
        s.edit_form.servings = 2.;
        s.save_edit_form();
        assert!(s.pending_drafts.is_empty(), "{:?}", s.status_banner);
        let id = s.recipes.iter().find(|r| r.title == title).unwrap().id;
        ids.push(id);
        assert!(s.add_meal_plan(date, MealSlot::Dinner, id, 2.));
    }
    let final_list = [
        ("番茄", 750., "g"),
        ("鸡蛋", 2., "个"),
        ("茄子", 300., "g"),
        ("盐", 0.5, "勺"),
    ];
    let entry = |state: &MiseUiState, recipe| {
        state
            .meal_plan
            .iter()
            .find(|m| m.recipe_id == recipe)
            .unwrap()
            .id
    };
    let dinner = entry(&s, ids[2]);
    let second = entry(&s, ids[1]);
    let rt = s.runtime.clone().unwrap();
    assert!(s.apply(rt.revise_meal(dinner, "2027-01-01", ids[2], 4.)));
    check_list(&s, &final_list);
    assert!(s.apply(rt.revise_meal(second, "2026-12-31", ids[0], 2.)));
    check_list(
        &s,
        &[("番茄", 1., "kg"), ("鸡蛋", 4., "个"), ("盐", 0.5, "勺")],
    );
    assert!(s.apply(rt.remove_meal(second)));
    check_list(
        &s,
        &[("番茄", 750., "g"), ("鸡蛋", 2., "个"), ("盐", 0.5, "勺")],
    );
    assert!(s.add_meal_plan("2026-12-31", MealSlot::Dinner, ids[1], 2.));
    check_list(&s, &final_list);
    for item in s.shopping_list.clone() {
        s.toggle_shopping_item(item.id, true);
    }
    drop(rt);
    drop(s);
    let mut s = open();
    assert!(!s.needs_onboarding());
    assert_eq!(s.meal_plan.len(), 3);
    check_list(&s, &final_list);
    assert!(s.shopping_list.iter().all(|i| i.checked));
    let meal = s.meal_plan.iter().find(|m| m.id == dinner).unwrap();
    assert_eq!((meal.recipe_id, meal.servings), (ids[2], 4.));
    s.start_cooking(meal.recipe_id, meal.servings);
    assert_eq!(s.active_sessions.len(), 1);
    assert_eq!(s.active_sessions[0].target_servings, 4.);
    assert_eq!(s.active_sessions[0].recipe_id, ids[2]);
    let counts = || {
        let db = MiseStore::open(dir.path().join("mise.db")).unwrap();
        ids.iter()
            .map(|id| db.list_cook_logs(*id).unwrap().len())
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(), [0, 0, 0]);
    s.start_step_timer("煮汤", 60);
    assert_eq!(s.tray_timers.len(), 1);
    s.finish_cooking();
    drop(s);
    assert!(open().active_sessions.is_empty());
    assert_eq!(counts(), [0, 0, 1]);
}
