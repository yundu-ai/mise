use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use mise_core::IngredientLine;
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use serde_json::{Value, json};
use std::path::Path;

type Kitchen = AgentKernel<MiseKernelApp>;

fn open(path: &Path) -> Kitchen {
    AgentKernel::mount_with_config(
        MiseKernelApp::open(path).unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap()
}

fn run(k: &mut Kitchen, action: &str, args: Value) -> Value {
    match k
        .dispatch(ActionRequest::new(Actor::human("cook"), action, args))
        .unwrap()
    {
        DispatchOutcome::Applied(r) => r.output,
        other => panic!("{action}: {other:?}"),
    }
}

#[test]
fn receiving_device_rebuilds_only_the_selected_dates_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let phone_path = dir.path().join("phone.db");
    let mut mac = open(&dir.path().join("mac.db"));

    let id = run(
        &mut mac,
        "mise.create_recipe",
        json!({"title":"蛋","base_servings":2.0}),
    )["recipe"]["id"]
        .clone();
    let line = IngredientLine::new("鸡蛋", 1.)
        .unwrap()
        .with_amount(2., "个")
        .unwrap();
    run(
        &mut mac,
        "mise.set_recipe_content",
        json!({"recipe_id":id,"ingredients":[line],"steps":[]}),
    );
    let mut plan = |date| {
        run(
            &mut mac,
            "mise.add_meal_plan_entry",
            json!({"date":date,"recipe_id":id,"servings":2.0}),
        )["entry"]["id"]
            .clone()
    };
    plan("2026-12-20");
    let dinner = plan("2026-12-30");
    plan("2027-01-02");
    run(
        &mut mac,
        "mise.generate_shopping_list",
        json!({"start_date":"2026-12-30","end_date":"2026-12-30"}),
    );
    // An old local range first discovered at upgrade must not beat an explicit selection.
    open(&phone_path)
        .app()
        .store()
        .set_app_meta("shopping_range", r#"["2026-12-20","2026-12-20"]"#)
        .unwrap();
    let phone = open(&phone_path);
    for (_, op) in mac.app().store().peek_sync_outbox().unwrap() {
        phone.app().store().apply_remote_sync_op(&op).unwrap();
    }
    drop(phone);
    let mut phone = open(&phone_path);
    run(
        &mut phone,
        "mise.update_meal_plan_servings",
        json!({"entry_id":dinner,"servings":4.0}),
    );
    let items = phone.app().store().list_shopping_items().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].amounts[0].quantity, Some(4.));
}

#[test]
fn legacy_range_is_published_only_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.db");
    let raw = r#"["2026-12-30",null]"#;
    open(&path)
        .app()
        .store()
        .set_app_meta("shopping_range", raw)
        .unwrap();
    for _ in 0..2 {
        let kitchen = open(&path);
        let ops = kitchen.app().store().peek_sync_outbox().unwrap();
        assert_eq!(ops.len(), 1);
        assert_eq!(ops[0].1.value_json, raw);
    }
}
