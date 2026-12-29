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
