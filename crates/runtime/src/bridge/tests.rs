use crate::{MiseRuntime, dispatch_bridge_json, local_day};
use mise_core::MealSlot;
use serde_json::{Value, json};

fn request(rt: &MiseRuntime, op: &str, params: Value) -> Value {
    serde_json::from_str(&dispatch_bridge_json(
        rt,
        &json!({"op":op,"params":params}).to_string(),
    ))
    .unwrap()
}

#[test]
fn cloud_roundtrip_commits_only_confirmed_batches_and_preserves_offline_edits() {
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
    let peek = |rt: &MiseRuntime| request(rt, "sync.peek_outbox", json!({}))["data"].clone();
    let merge = |rt: &MiseRuntime, seq: Value, ops: Value| {
        request(
            rt,
            "sync.commit_cloud",
            json!({"maxSeq":seq,"ops":ops,"account":"test"}),
        )
    };
    let last = |rt: &MiseRuntime| {
        rt.kernel_handle()
            .lock()
            .unwrap()
            .app()
            .store()
            .get_app_meta("last_cloud_success_ms")
            .unwrap()
    };
    for day in 0..3 {
        assert!(
            a.add_meal_plan_entry(
                &local_day(day),
                MealSlot::Dinner,
                recipes[day as usize].id,
                2.
            )
            .applied
        );
    }
    let outgoing = peek(&a);
    let batch = outgoing["ops"].clone();
    let cloud = |rt: &MiseRuntime, ops: Value| merge(rt, peek(rt)["maxSeq"].clone(), ops);
    assert_eq!(cloud(&b, batch.clone())["ok"], true);
    assert_eq!(cloud(&a, batch)["ok"], true);
    let stamp = last(&b).unwrap();
    let copy = b.snapshot();
    assert_eq!(copy.meal_plan.len(), 3);
    let item = copy
        .shopping_list
        .iter()
        .find(|i| {
            i.amounts
                .iter()
                .any(|amount| amount.source_recipes == [recipes[0].title.clone()])
        })
        .unwrap();
    assert!(b.toggle_shopping_item(item.id, true).applied);
    let third = copy
        .meal_plan
        .iter()
        .find(|meal| meal.recipe_id == recipes[2].id)
        .unwrap();
    assert!(
        a.revise_meal(third.id, &third.date, third.recipe_id, 4.)
            .applied
    );
    let b_pending = peek(&b);
    let a_pending = peek(&a);
    let mut broken = a_pending["ops"].clone();
    broken.as_array_mut().unwrap().push(json!({}));
    assert_eq!(cloud(&b, broken)["ok"], false);
    // The incoming edits are valid but belong to a different cloud account.
    // Rolling back must preserve both the offline purchase and its outbound sequence.
    let wrong_account = request(
        &b,
        "sync.commit_cloud",
        json!({"maxSeq":b_pending["maxSeq"],"ops":a_pending["ops"],"account":"other"}),
    );
    assert_eq!(wrong_account["ok"], false);
    assert_eq!(last(&open(&phone)), Some(stamp));
    assert_eq!(peek(&b), b_pending);
    assert!(b.snapshot().meal_plan.iter().all(|m| m.servings == 2.));
    assert_eq!(cloud(&b, a_pending["ops"].clone())["ok"], true);
    assert_eq!(cloud(&a, b_pending["ops"].clone())["ok"], true);
    for dir in [&mac, &phone] {
        let rt = open(dir);
        let copy = rt.snapshot();
        assert_eq!(copy.meal_plan.len(), 3);
        assert!(
            copy.meal_plan
                .iter()
                .any(|m| m.id == third.id && m.servings == 4.)
        );
        assert_eq!(
            copy.shopping_list
                .iter()
                .filter(|i| i.id == item.id && i.checked)
                .count(),
            1
        );
        assert_eq!(peek(&rt)["ops"], json!([]));
        assert!(last(&rt).is_some());
    }
}
