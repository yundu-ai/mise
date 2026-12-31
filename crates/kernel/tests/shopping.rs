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
    let desc = k
        .actions()
        .into_iter()
        .find(|d| d.name == action)
        .expect("registered action");
    assert!(
        jsonschema::validator_for(&desc.input_schema)
            .unwrap()
            .is_valid(&args),
        "{action}: {args}"
    );
    match k
        .dispatch(ActionRequest::new(Actor::human("cook"), action, args))
        .unwrap()
    {
        DispatchOutcome::Applied(r) => r.output,
        other => panic!("{action}: {other:?}"),
    }
}

fn dish(k: &mut Kitchen, title: &str, mut ingredients: Vec<IngredientLine>) -> Value {
    for (i, line) in ingredients.iter_mut().enumerate() {
        line.position = (i + 1) as f64;
    }
    let recipe = run(
        k,
        "mise.create_recipe",
        json!({"title":title,"base_servings":2.0}),
    );
    let id = recipe["recipe"]["id"].clone();
    run(
        k,
        "mise.set_recipe_content",
        json!({"recipe_id":id,"ingredients":ingredients,"steps":[]}),
    );
    id
}

fn plan(k: &mut Kitchen, id: Value) -> Value {
    run(
        k,
        "mise.add_meal_plan_entry",
        json!({"date":"2026-12-30","recipe_id":id,"servings":2.0}),
    )["entry"]["id"]
        .clone()
}

fn amount(name: &str, q: f64, unit: &str) -> IngredientLine {
    IngredientLine::new(name, 1.)
        .unwrap()
        .with_amount(q, unit)
        .unwrap()
}

fn list(k: &mut Kitchen) -> Value {
    run(k, "mise.list_shopping_list", json!({}))["items"].clone()
}

fn item<'a>(items: &'a Value, name: &str) -> &'a Value {
    items
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["ingredient_name"] == name)
        .unwrap_or_else(|| panic!("missing {name}: {items}"))
}

#[test]
fn k3_ten_dinners_keep_quantities_notes_and_sources_after_regeneration() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("kitchen.db");
    let mut k = open(&path);
    for (title, line) in [
        ("番茄炒蛋", amount("番茄", 250., "g").with_note("切块")),
        ("番茄牛腩", amount("番茄", 0.5, "kg").with_note("去皮")),
        ("番茄蛋汤", amount("番茄", 1., "个")),
        (
            "番茄炒饭",
            IngredientLine::new("番茄", 1.).unwrap().with_note("适量"),
        ),
        ("葱油拌面", amount("小葱", 20., "g")),
        ("洋葱炒肉", amount("洋葱", 1., "个")),
        ("清蒸鱼", IngredientLine::new("葱姜丝", 1.).unwrap()),
        ("葱花饼", amount("葱花", 30., "g")),
        ("酱油炒饭", amount("生抽", 0.01, "L")),
        ("凉拌黄瓜", amount("生抽", 5., "毫升")),
    ] {
        let id = dish(&mut k, title, vec![line]);
        plan(&mut k, id);
    }
    let before = list(&mut k);
    run(&mut k, "mise.generate_shopping_list", json!({}));
    drop(k);
    let mut k = open(&path);
    let items = list(&mut k);
    assert_eq!(before, items);
    assert_eq!(items.as_array().unwrap().len(), 6);
    let tomato = &item(&items, "番茄")["amounts"];
    assert_eq!(tomato.as_array().unwrap().len(), 3);
    assert_eq!(tomato[0]["quantity"], 750.);
    assert_eq!(tomato[0]["unit"], "g");
    assert_eq!(tomato[0]["source_recipes"], json!(["番茄炒蛋", "番茄牛腩"]));
    assert_eq!(tomato[1]["quantity"], 1.);
    assert_eq!(tomato[1]["unit"], "个");
    assert_eq!(tomato[2]["note"], "适量");
    for (name, q, unit) in [
        ("小葱", 20., "g"),
        ("洋葱", 1., "个"),
        ("葱花", 30., "g"),
        ("生抽", 15., "ml"),
    ] {
        let line = &item(&items, name)["amounts"][0];
        assert_eq!(line["quantity"], q);
        assert_eq!(line["unit"], unit);
    }
    assert!(item(&items, "葱姜丝")["amounts"][0]["quantity"].is_null());
    let export = run(&mut k, "mise.export_shopping_list", json!({}));
    for s in ["750g", "1个", "适量", "切块", "去皮"] {
        assert!(
            export["text"].as_str().unwrap().contains(s),
            "{s} missing: {export}"
        );
    }
}

#[test]
fn k3_alias_confirmation_and_undo_restore_names_amounts_and_sources() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("kitchen.db");
    let mut k = open(&path);
    for (name, title, q) in [
        ("小葱", "蒸鱼", 20.),
        ("葱花", "炒饭", 30.),
        ("洋葱", "炒肉", 50.),
    ] {
        let id = dish(&mut k, title, vec![amount(name, q, "g")]);
        plan(&mut k, id);
    }
    let before = list(&mut k);
    assert_eq!(before.as_array().unwrap().len(), 3);
    run(
        &mut k,
        "mise.set_shopping_alias",
        json!({"ingredient_name":"葱花","merge":true}),
    );
    run(&mut k, "mise.generate_shopping_list", json!({}));
    drop(k);
    let mut k = open(&path);
    let after = list(&mut k);
    assert_eq!(after.as_array().unwrap().len(), 2);
    let sum = &item(&after, "小葱")["amounts"][0];
    assert_eq!(sum["quantity"], 50.);
    assert_eq!(sum["merged_aliases"], json!(["葱花"]));
    assert_eq!(sum["source_recipes"], json!(["炒饭", "蒸鱼"]));
    assert_eq!(item(&after, "洋葱"), item(&before, "洋葱"));
    run(
        &mut k,
        "mise.set_shopping_alias",
        json!({"ingredient_name":"葱花","merge":false}),
    );
    let restored = list(&mut k);
    for name in ["小葱", "洋葱", "葱花"] {
        assert_eq!(
            item(&restored, name)["amounts"],
            item(&before, name)["amounts"]
        );
    }
}

#[test]
fn k4_meal_changes_keep_receipts_and_restock_only_once() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("kitchen.db");
    let mut k = open(&path);
    let tofu = dish(
        &mut k,
        "青菜豆腐",
        vec![
            amount("青菜", 300., "g"),
            amount("豆腐", 200., "g"),
            amount("盐", 1., "g"),
        ],
    );
    let pork = dish(
        &mut k,
        "青菜肉丝",
        vec![amount("青菜", 100., "g"), amount("猪肉", 100., "g")],
    );
    let egg = dish(
        &mut k,
        "青菜鸡蛋",
        vec![amount("青菜", 200., "g"), amount("鸡蛋", 1., "个")],
    );
    plan(&mut k, tofu);
    let id = plan(&mut k, pork);
    run(
        &mut k,
        "mise.add_manual_shopping_item",
        json!({"name":"厨房纸","note":"两卷"}),
    );
    run(
        &mut k,
        "mise.mark_pantry_staple",
        json!({"ingredient_name":"盐","in_pantry":true}),
    );
    let before = list(&mut k);
    run(
        &mut k,
        "mise.toggle_shopping_item",
        json!({"item_id":item(&before,"豆腐")["id"],"checked":true}),
    );
    run(
        &mut k,
        "mise.move_meal_plan_entry",
        json!({"date":"2026-12-30","entry_id":id,"recipe_id":egg}),
    );
    let changed = list(&mut k);
    assert_eq!(item(&changed, "青菜")["amounts"][0]["quantity"], 500.);
    assert_eq!(item(&changed, "鸡蛋")["amounts"][0]["quantity"], 1.);
    assert!(
        changed
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["ingredient_name"] != "猪肉")
    );
    run(
        &mut k,
        "mise.remove_meal_plan_entry",
        json!({"entry_id":id}),
    );
    drop(k);
    let mut k = open(&path);
    let items = list(&mut k);
    assert_eq!(items.as_array().unwrap().len(), 4);
    assert_eq!(item(&items, "厨房纸"), item(&before, "厨房纸"));
    assert_eq!(item(&items, "青菜")["amounts"][0]["quantity"], 300.);
    assert_eq!(
        item(&items, "青菜")["amounts"][0]["source_recipes"],
        json!(["青菜豆腐"])
    );
    assert_eq!(item(&items, "豆腐")["checked"], true);
    assert_eq!(item(&items, "盐")["in_pantry"], true);
    run(
        &mut k,
        "mise.mark_pantry_staple",
        json!({"ingredient_name":"盐","in_pantry":false,"once":true}),
    );
    assert_eq!(item(&list(&mut k), "盐")["in_pantry"], false);
    run(&mut k, "mise.generate_shopping_list", json!({}));
    assert_eq!(item(&list(&mut k), "盐")["in_pantry"], true);
}

#[test]
fn k5_bad_requests_and_failed_rebuild_leave_last_committed_meal_and_list() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("kitchen.db");
    let mut k = open(&path);
    let dish_id = dish(&mut k, "排骨汤", vec![amount("排骨", 300., "g")]);
    let id = plan(&mut k, dish_id);
    let before = run(&mut k, "mise.list_meal_plan", json!({}));
    let groceries = list(&mut k);
    let update = "mise.update_meal_plan_servings";
    let descriptor = k.actions().into_iter().find(|d| d.name == update).unwrap();
    let schema = jsonschema::validator_for(&descriptor.input_schema).unwrap();
    for invalid in [
        json!({"entry_id":id}),
        json!({"servings":1.0}),
        json!({"entry_id":id,"servings":0}),
        json!({"entry_id":id,"servings":-1}),
    ] {
        assert!(!schema.is_valid(&invalid));
        assert!(
            k.dispatch(ActionRequest::new(Actor::human("cook"), update, invalid))
                .is_err()
        );
    }
    let missing = json!({"entry_id":mise_core::MealPlanEntryId::new(),"servings":1.0});
    assert!(schema.is_valid(&missing));
    assert!(
        k.dispatch(ActionRequest::new(Actor::human("cook"), update, missing))
            .is_err()
    );
    let fault = rusqlite::Connection::open(&path).unwrap();
    fault.execute_batch("CREATE TRIGGER fail_list BEFORE INSERT ON shopping_list_items BEGIN SELECT RAISE(ABORT, 'fault: list write'); END;").unwrap();
    let err = k
        .dispatch(ActionRequest::new(
            Actor::human("cook"),
            update,
            json!({"entry_id":id,"servings":4.0}),
        ))
        .unwrap_err();
    assert!(format!("{err:?}").contains("fault: list write"), "{err:?}");
    drop(k);
    let mut k = open(&path);
    assert_eq!(before, run(&mut k, "mise.list_meal_plan", json!({})));
    assert_eq!(groceries, list(&mut k));
    fault.execute_batch("DROP TRIGGER fail_list").unwrap();
    run(&mut k, update, json!({"entry_id":id,"servings":4.0}));
    assert_eq!(item(&list(&mut k), "排骨")["amounts"][0]["quantity"], 600.);
}

#[test]
fn automatic_refresh_keeps_selected_range_and_one_time_restock() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("kitchen.db");
    let mut k = open(&path);
    let salt = dish(&mut k, "本周", vec![amount("盐", 1., "g")]);
    let old = dish(&mut k, "上周", vec![amount("糖", 1., "g")]);
    plan(&mut k, salt);
    run(
        &mut k,
        "mise.mark_pantry_staple",
        json!({"ingredient_name":"盐","in_pantry":true}),
    );
    run(
        &mut k,
        "mise.generate_shopping_list",
        json!({"start_date":"2026-12-30","end_date":"2026-12-30"}),
    );
    run(
        &mut k,
        "mise.mark_pantry_staple",
        json!({"ingredient_name":"盐","in_pantry":false,"once":true}),
    );
    drop(k);
    let mut k = open(&path);
    run(
        &mut k,
        "mise.add_meal_plan_entry",
        json!({"recipe_id":old,"date":"2026-12-23","servings":2.0}),
    );
    let rows = list(&mut k);
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(item(&rows, "盐")["in_pantry"], false);
}

#[test]
fn alias_cannot_merge_into_a_case_variant_of_a_pantry_item() {
    let d = tempfile::tempdir().unwrap();
    let mut k = open(&d.path().join("kitchen.db"));
    let id = dish(
        &mut k,
        "Soup",
        vec![
            amount("Scallions", 20., "g"),
            amount("green onions", 10., "g"),
        ],
    );
    plan(&mut k, id);
    run(
        &mut k,
        "mise.mark_pantry_staple",
        json!({"ingredient_name":"Scallions","in_pantry":true}),
    );
    let before = list(&mut k);
    assert_eq!(item(&before, "Scallions")["in_pantry"], true);
    let result = k.dispatch(ActionRequest::new(
        Actor::human("cook"),
        "mise.set_shopping_alias",
        json!({"ingredient_name":"green onions","merge":true}),
    ));
    assert!(!matches!(result, Ok(DispatchOutcome::Applied(_))));
    assert_eq!(list(&mut k), before);
}

#[test]
fn purchases_survive_smaller_portions_across_metric_display_units() {
    let d = tempfile::tempdir().unwrap();
    let mut k = open(&d.path().join("kitchen.db"));
    let id = dish(
        &mut k,
        "Soup",
        vec![amount("beef", 1., "kg"), amount("stock", 1., "L")],
    );
    let entry = plan(&mut k, id);
    let rows = list(&mut k);
    for name in ["beef", "stock"] {
        run(
            &mut k,
            "mise.toggle_shopping_item",
            json!({"item_id":item(&rows,name)["id"],"checked":true}),
        );
    }
    for (servings, checked) in [(1.5, true), (3., false)] {
        run(
            &mut k,
            "mise.update_meal_plan_servings",
            json!({"entry_id":entry,"servings":servings}),
        );
        let rows = list(&mut k);
        for name in ["beef", "stock"] {
            assert_eq!(
                item(&rows, name)["checked"],
                checked,
                "{name} at {servings}"
            );
        }
    }
}
