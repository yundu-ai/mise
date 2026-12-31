use crate::{MiseKernelApp, mise_default_kernel_config};
use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use serde_json::{Value, json};

fn open(dir: &tempfile::TempDir) -> AgentKernel<MiseKernelApp> {
    let app = MiseKernelApp::open(dir.path().join("mise.db")).unwrap();
    AgentKernel::mount_with_config(app, mise_default_kernel_config()).unwrap()
}

fn run(kernel: &mut AgentKernel<MiseKernelApp>, name: &str, params: Value) -> Value {
    let actions = kernel.actions();
    let descriptor = actions.iter().find(|a| a.name == name).unwrap();
    jsonschema::validate(&descriptor.input_schema, &params).unwrap();
    match kernel
        .dispatch(ActionRequest::new(Actor::human("cook"), name, params))
        .unwrap()
    {
        DispatchOutcome::Applied(output) => output.output,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn k1_saved_sources_and_extracted_recipes_remain_distinct_across_review() {
    let dir = tempfile::tempdir().unwrap();
    let mut kernel = open(&dir);
    let url = "https://example.org/soup";
    let text = "蛋羹\n盐适量";
    let html = r#"<script type="application/ld+json">{"@context":"https://schema.org","@type":"Recipe","name":"清蒸鲈鱼","recipeIngredient":["1 g salt"],"recipeInstructions":["蒸熟"]}</script>"#;
    let mut ids = vec![];
    for (kind, raw, state) in [
        ("public_url", url, "source_saved"),
        ("text_paste", text, "source_saved"),
        ("share_sheet", html, "parsed"),
    ] {
        let out = run(
            &mut kernel,
            "mise.submit_inbox_item",
            json!({"source_kind":kind,"raw_payload":raw}),
        );
        assert_eq!(out["inbox_item"]["status"]["state"], state);
        assert_eq!(out["draft"]["id"], out["inbox_item"]["status"]["draft_id"]);
        assert_eq!(out["used_ai"], false);
        ids.push(out["draft"]["id"].clone());
    }
    drop(kernel);
    let mut kernel = open(&dir);
    let list = run(&mut kernel, "mise.list_inbox_items", json!({}));
    for (id, raw) in ids.iter().zip([url, text, html]) {
        assert!(
            list["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["status"]["draft_id"] == *id && i["raw_payload"] == raw)
        );
    }
    assert_eq!(run(&mut kernel, "mise.list_drafts", json!({}))["count"], 3);
    assert_eq!(
        run(&mut kernel, "mise.search_recipes", json!({}))["count"],
        0
    );
    let result = run(&mut kernel, "mise.accept_draft", json!({"draft_id":ids[2]}));
    let recipe = &result["recipe"];
    assert_eq!(recipe["title"], "清蒸鲈鱼");
    drop(kernel);
    let mut kernel = open(&dir);
    assert_eq!(run(&mut kernel, "mise.list_drafts", json!({}))["count"], 2);
    assert_eq!(
        run(&mut kernel, "mise.search_recipes", json!({}))["recipes"][0]["id"],
        recipe["id"]
    );
}

#[test]
fn plain_text_social_recipe_extracts_title_servings_ingredients_and_steps_without_ai() {
    let dir = tempfile::tempdir().unwrap();
    let mut kernel = open(&dir);
    let payload = "\
🍅 番茄炒蛋（3人份）
食材：番茄 2个、鸡蛋 3个、小葱 1根、盐 少许
步骤：
1. 鸡蛋打散，热锅凉油炒至凝固盛出。
2. 番茄切块下锅翻炒3分钟出汁，倒回鸡蛋加盐拌匀出锅。
#家常菜 #快手晚饭";
    let out = run(
        &mut kernel,
        "mise.submit_inbox_item",
        json!({"source_kind":"text_paste","raw_payload":payload}),
    );
    assert_eq!(out["used_ai"], false);
    assert_eq!(out["inbox_item"]["status"]["state"], "parsed");
    let recipe = &out["draft"]["proposed_recipe"];
    assert_eq!(recipe["title"], "番茄炒蛋（3人份）");
    assert_eq!(recipe["base_servings"], 3.0);
    assert_eq!(recipe["ingredients"].as_array().unwrap().len(), 4);
    assert_eq!(recipe["steps"].as_array().unwrap().len(), 2);
    assert_eq!(recipe["steps"][1]["suggested_duration_secs"], 180);

    // Pure URL must NEVER fabricate ingredients or steps.
    let url_out = run(
        &mut kernel,
        "mise.submit_inbox_item",
        json!({"source_kind":"public_url","raw_payload":"https://example.org/only-link"}),
    );
    assert_eq!(url_out["inbox_item"]["status"]["state"], "source_saved");
    assert!(
        url_out["draft"]["proposed_recipe"]["ingredients"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        url_out["draft"]["proposed_recipe"]["steps"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn k2_dinner_override_scales_fraction_without_editing_the_recipe() {
    let dir = tempfile::tempdir().unwrap();
    let mut kernel = open(&dir);
    run(
        &mut kernel,
        "mise.save_kitchen_profile",
        json!({"role":"family_planner","household_size":2}),
    );
    let recipe = run(
        &mut kernel,
        "mise.create_recipe",
        json!({"title":"汤","base_servings":2.0}),
    )["recipe"]["id"]
        .clone();
    let salt = mise_core::IngredientLine::new("盐", 1.)
        .unwrap()
        .with_amount(0.25, "勺")
        .unwrap();
    run(
        &mut kernel,
        "mise.set_recipe_content",
        json!({"recipe_id":recipe,"ingredients":[salt]}),
    );
    let entry = run(
        &mut kernel,
        "mise.add_meal_plan_entry",
        json!({"date":"2026-12-30","recipe_id":recipe}),
    )["entry"]
        .clone();
    assert_eq!(entry["servings"], 2.0);
    let export = run(&mut kernel, "mise.export_shopping_list", json!({}));
    assert!(export["text"].as_str().unwrap().contains("0.25勺"));
    let updated = run(
        &mut kernel,
        "mise.update_meal_plan_servings",
        json!({"entry_id":entry["id"],"servings":4.0}),
    );
    assert_eq!(updated["entry"]["id"], entry["id"]);
    drop(kernel);
    let mut kernel = open(&dir);
    let saved = run(&mut kernel, "mise.list_meal_plan", json!({}))["entries"][0].clone();
    assert_eq!(saved["id"], entry["id"]);
    assert_eq!(saved["servings"], 4.0);
    let scaled = run(
        &mut kernel,
        "mise.scale_recipe",
        json!({"recipe_id":recipe,"target_servings":saved["servings"]}),
    );
    assert_eq!(scaled["base_servings"], 2.0);
    assert_eq!(scaled["ingredients"][0]["scaled_quantity"], 0.5);
    let export = run(&mut kernel, "mise.export_shopping_list", json!({}));
    assert!(export["text"].as_str().unwrap().contains("0.5勺"));
    let session = run(
        &mut kernel,
        "mise.start_cook_session_from_meal_plan",
        json!({"entry_id":saved["id"]}),
    );
    assert_eq!(session["session"]["target_servings"], 4.0);
    let next = run(
        &mut kernel,
        "mise.add_meal_plan_entry",
        json!({"date":"2026-12-31","recipe_id":recipe}),
    );
    assert_eq!(next["entry"]["servings"], 2.0);
}
