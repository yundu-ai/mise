use crate::MiseRuntime;
use mise_core::MealSlot;

#[test]
fn pairing_roundtrip_confirms_persisted_editor_recipe_and_checked_groceries() {
    let mac = tempfile::tempdir().unwrap();
    let phone = tempfile::tempdir().unwrap();
    let (a, _) = MiseRuntime::open_persistent(mac.path(), Default::default()).unwrap();
    let (b, _) = MiseRuntime::open_persistent(phone.path(), Default::default()).unwrap();
    let mut recipe = mise_core::Recipe::new("蒸蛋", 2., 1).unwrap();
    recipe.ingredients.push(
        mise_core::IngredientLine::new("蛋", 1.)
            .unwrap()
            .with_amount(2., "个")
            .unwrap(),
    );
    recipe
        .steps
        .push(mise_core::CookStep::new("蒸熟", 1.).unwrap());
    let saved = a.save_editor(&recipe, true, None);
    let id = serde_json::from_value(saved.output.unwrap()["recipe"]["id"].clone()).unwrap();
    assert!(
        a.add_meal_plan_entry(&crate::local_day(0), MealSlot::Dinner, id, 2.)
            .applied
    );
    let sync = || {
        std::thread::scope(|scope| {
            let (tx, rx) = std::sync::mpsc::channel();
            let path = mac.path();
            let host = scope.spawn(move || {
                crate::pairing::host(path, std::net::Ipv4Addr::LOCALHOST, |uri| {
                    tx.send(uri.to_owned()).unwrap();
                    Ok(())
                })
            });
            let uri = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            crate::pairing::join(phone.path(), &uri).unwrap();
            host.join().unwrap().unwrap();
        })
    };
    sync();
    let copy = b.snapshot();
    assert_eq!(
        copy.recipes.iter().find(|r| r.id == id).unwrap().steps[0].instruction,
        "蒸熟"
    );
    assert_eq!(copy.meal_plan[0].recipe_id, id);
    let item = copy.shopping_list[0].id;
    assert!(b.toggle_shopping_item(item, true).applied);
    sync();
    assert!(
        a.snapshot()
            .shopping_list
            .iter()
            .any(|i| i.id == item && i.checked)
    );
}

#[test]
fn qr_receipts_survive_failed_retry_and_keep_offline_edits_after_reopen() {
    let mac = tempfile::tempdir().unwrap();
    let phone = tempfile::tempdir().unwrap();
    let open = |dir: &tempfile::TempDir| {
        MiseRuntime::open_persistent(dir.path(), Default::default())
            .unwrap()
            .0
    };
    let a = open(&mac);
    let b = open(&phone);
    let recipes = a.snapshot().recipes;
    for day in 0..3 {
        assert!(
            a.add_meal_plan_entry(
                &crate::local_day(day),
                MealSlot::Dinner,
                recipes[day as usize].id,
                2.
            )
            .applied
        );
    }
    let transfer = || {
        std::thread::scope(|scope| {
            let (tx, rx) = std::sync::mpsc::channel();
            let path = mac.path();
            let host = scope.spawn(move || {
                crate::pairing::host(path, std::net::Ipv4Addr::LOCALHOST, |uri| {
                    tx.send(uri.to_owned()).unwrap();
                    Ok(())
                })
            });
            let uri = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            crate::pairing::join(phone.path(), &uri).unwrap();
            host.join().unwrap().unwrap();
        })
    };
    transfer();
    let last = |rt: &MiseRuntime| {
        rt.kernel_handle()
            .lock()
            .unwrap()
            .app()
            .store()
            .get_app_meta("last_qr_success_ms")
            .unwrap()
    };
    let stamp = last(&b).expect("persisted QR receipt");
    assert!(last(&a).is_some());
    assert!(crate::pairing::join(phone.path(), "invalid").is_err());
    assert_eq!(last(&open(&phone)), Some(stamp));
    let snap = b.snapshot();
    assert_eq!(snap.meal_plan.len(), 3);
    let item = snap
        .shopping_list
        .iter()
        .find(|i| {
            i.amounts
                .iter()
                .any(|a| a.source_recipes == [recipes[0].title.clone()])
        })
        .unwrap();
    assert!(b.toggle_shopping_item(item.id, true).applied);
    let meal = snap
        .meal_plan
        .iter()
        .find(|entry| entry.recipe_id == recipes[2].id)
        .unwrap();
    assert!(
        a.revise_meal(meal.id, &meal.date, meal.recipe_id, 4.)
            .applied
    );
    transfer();
    for device in [&mac, &phone] {
        let copy = open(device).snapshot();
        assert_eq!(copy.meal_plan.len(), 3);
        assert!(
            copy.meal_plan
                .iter()
                .any(|e| e.id == meal.id && e.servings == 4.)
        );
        let checked: Vec<_> = copy
            .shopping_list
            .iter()
            .filter(|i| i.id == item.id)
            .collect();
        assert_eq!(checked.len(), 1);
        assert!(checked[0].checked);
    }
}
