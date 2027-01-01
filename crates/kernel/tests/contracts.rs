//! Independent kernel contract integration tests for K1 and K2 (isolated SQLite,
//! no UI, no platform shell, no live AI). Complements K3-K5 in `shopping.rs`.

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

fn run(kernel: &mut Kitchen, action: &str, args: Value) -> Value {
    let descriptor = kernel
        .actions()
        .into_iter()
        .find(|d| d.name == action)
        .unwrap_or_else(|| panic!("missing registered action: {action}"));
    assert!(
        jsonschema::validator_for(&descriptor.input_schema)
            .unwrap()
            .is_valid(&args),
        "input schema mismatch for {action}: {args}"
    );
    match kernel
        .dispatch(ActionRequest::new(Actor::human("cook"), action, args))
        .unwrap()
    {
        DispatchOutcome::Applied(result) => result.output,
        other => panic!("expected Applied for {action}, got {other:?}"),
    }
}

#[test]
fn k1_inbox_isolates_sources_and_drafts_and_requires_explicit_approval() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("k1.db");
    let mut kernel = open(&db_path);

    let structured_html = r#"<script type="application/ld+json">{"@context":"https://schema.org","@type":"Recipe","name":"清蒸鲈鱼","recipeIngredient":["500 g 鲈鱼","15 ml 生抽"],"recipeInstructions":["鱼身划刀","大火蒸八分钟"]}</script>"#;
    let plain_text = "外婆蛋羹\n鸡蛋两个，盐适量";
    let raw_url = "https://example.invalid/recipes/braised-beef";

    let mut submitted = Vec::new();
    for (kind, payload, expected_state) in [
        ("share_sheet", structured_html, "parsed"),
        ("text_paste", plain_text, "source_saved"),
        ("public_url", raw_url, "source_saved"),
    ] {
        let out = run(
            &mut kernel,
            "mise.submit_inbox_item",
            json!({"source_kind": kind, "raw_payload": payload}),
        );
        assert_eq!(out["inbox_item"]["status"]["state"], expected_state);
        assert_eq!(out["used_ai"], false);
        let draft_id = out["draft"]["id"].clone();
        assert_eq!(out["inbox_item"]["status"]["draft_id"], draft_id);
        if expected_state == "source_saved" {
            assert!(
                out["draft"]["proposed_recipe"]["ingredients"]
                    .as_array()
                    .unwrap()
                    .is_empty(),
                "source_saved must never fabricate ingredients for {kind}"
            );
        }
        submitted.push((draft_id, payload, expected_state));
    }

    drop(kernel);
    let mut kernel = open(&db_path);

    let inbox_items = run(&mut kernel, "mise.list_inbox_items", json!({}))["items"].clone();
    let inbox_arr = inbox_items.as_array().unwrap();
    assert_eq!(inbox_arr.len(), 3);
    for (draft_id, payload, expected_state) in &submitted {
        assert!(
            inbox_arr.iter().any(|item| {
                item["status"]["draft_id"] == *draft_id
                    && item["status"]["state"] == *expected_state
                    && item["raw_payload"] == *payload
            }),
            "missing isolated inbox entry for {draft_id}"
        );
    }

    assert_eq!(run(&mut kernel, "mise.list_drafts", json!({}))["count"], 3);
    assert_eq!(
        run(&mut kernel, "mise.search_recipes", json!({}))["count"],
        0,
        "no formal recipe may be written before explicit accept_draft"
    );

    let accepted = run(
        &mut kernel,
        "mise.accept_draft",
        json!({"draft_id": submitted[0].0}),
    );
    let recipe_id = accepted["recipe"]["id"].clone();
    assert_eq!(accepted["recipe"]["title"], "清蒸鲈鱼");

    drop(kernel);
    let mut kernel = open(&db_path);
    assert_eq!(run(&mut kernel, "mise.list_drafts", json!({}))["count"], 2);
    let formal = run(&mut kernel, "mise.search_recipes", json!({}));
    assert_eq!(formal["count"], 1);
    assert_eq!(formal["recipes"][0]["id"], recipe_id);

    // Remaining two unapproved sources stay isolated and intact.
    let remaining_inbox = run(&mut kernel, "mise.list_inbox_items", json!({}))["items"].clone();
    for (draft_id, payload, _) in &submitted[1..] {
        assert!(remaining_inbox.as_array().unwrap().iter().any(|item| {
            item["status"]["draft_id"] == *draft_id && item["raw_payload"] == *payload
        }));
    }
}

#[test]
fn k2_meal_servings_override_preserves_identity_scales_fractions_and_feeds_cook_session() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("k2.db");
    let mut kernel = open(&db_path);

    run(
        &mut kernel,
        "mise.save_kitchen_profile",
        json!({"role": "family_planner", "household_size": 2}),
    );
    let recipe_id = run(
        &mut kernel,
        "mise.create_recipe",
        json!({"title": "番茄清汤", "base_servings": 2.0}),
    )["recipe"]["id"]
        .clone();

    let salt = IngredientLine::new("盐", 1.0)
        .unwrap()
        .with_amount(0.25, "勺")
        .unwrap();
    run(
        &mut kernel,
        "mise.set_recipe_content",
        json!({"recipe_id": recipe_id, "ingredients": [salt], "steps": []}),
    );

    let entry = run(
        &mut kernel,
        "mise.add_meal_plan_entry",
        json!({"date": "2026-12-30", "recipe_id": recipe_id}),
    )["entry"]
        .clone();
    assert_eq!(entry["servings"], 2.0);
    let initial_export = run(&mut kernel, "mise.export_shopping_list", json!({}));
    assert!(initial_export["text"].as_str().unwrap().contains("0.25勺"));

    let updated = run(
        &mut kernel,
        "mise.update_meal_plan_servings",
        json!({"entry_id": entry["id"], "servings": 4.0}),
    );
    assert_eq!(updated["entry"]["id"], entry["id"]);
    assert_eq!(updated["entry"]["servings"], 4.0);

    drop(kernel);
    let mut kernel = open(&db_path);

    let saved_entries = run(&mut kernel, "mise.list_meal_plan", json!({}))["entries"].clone();
    assert_eq!(saved_entries.as_array().unwrap().len(), 1);
    let saved = &saved_entries[0];
    assert_eq!(saved["id"], entry["id"]);
    assert_eq!(saved["servings"], 4.0);

    let scaled = run(
        &mut kernel,
        "mise.scale_recipe",
        json!({"recipe_id": recipe_id, "target_servings": saved["servings"]}),
    );
    assert_eq!(scaled["base_servings"], 2.0);
    assert_eq!(scaled["ingredients"][0]["scaled_quantity"], 0.5);

    let scaled_export = run(&mut kernel, "mise.export_shopping_list", json!({}));
    assert!(scaled_export["text"].as_str().unwrap().contains("0.5勺"));

    let session = run(
        &mut kernel,
        "mise.start_cook_session_from_meal_plan",
        json!({"entry_id": saved["id"]}),
    );
    assert_eq!(session["session"]["target_servings"], 4.0);

    // Original recipe baseline and kitchen profile default remain untouched.
    let next_entry = run(
        &mut kernel,
        "mise.add_meal_plan_entry",
        json!({"date": "2026-12-31", "recipe_id": recipe_id}),
    )["entry"]
        .clone();
    assert_eq!(next_entry["servings"], 2.0);
}

#[test]
fn timer_controls_only_charge_explicit_elapsed_time() {
    let dir = tempfile::tempdir().unwrap();
    let mut kernel = open(&dir.path().join("timers.sqlite"));
    let start = run(
        &mut kernel,
        "mise.start_timer",
        json!({"label":"汤", "duration_secs":2}),
    );
    let id = &start["timer"]["id"];
    run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":999}));
    run(
        &mut kernel,
        "mise.start_timer",
        json!({"label":"茶", "duration_secs":60}),
    );
    let pause = run(
        &mut kernel,
        "mise.control_timer",
        json!({"timer_id":id,"command":"pause"}),
    );
    assert_eq!(pause["timer"]["remaining_ms"], 1001);
    run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":30000}));
    run(
        &mut kernel,
        "mise.control_timer",
        json!({"timer_id":id,"command":"resume"}),
    );
    let tick = run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":1000}));
    assert_eq!(tick["expired_timer_ids"], json!([]));
    let tick = run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":1}));
    assert_eq!(tick["expired_timer_ids"], json!([id]));
}

#[test]
fn timer_tick_only_charges_the_running_part_of_a_staggered_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut kernel = open(&dir.path().join("timers.sqlite"));
    let first = run(
        &mut kernel,
        "mise.start_timer",
        json!({"label":"汤", "duration_secs":1}),
    );
    let second = run(
        &mut kernel,
        "mise.start_timer",
        json!({"label":"茶", "duration_secs":1}),
    );
    let late_id = second["timer"]["id"].as_str().unwrap();
    let tick = run(
        &mut kernel,
        "mise.tick_timers",
        json!({
            "elapsed_ms": 1000, "elapsed_by_timer_ms": {(late_id): 250}
        }),
    );
    assert_eq!(tick["expired_timer_ids"], json!([first["timer"]["id"]]));
    let tick = run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":749}));
    assert_eq!(tick["expired_timer_ids"], json!([]));
    let tick = run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":1}));
    assert_eq!(tick["expired_timer_ids"], json!([late_id]));
}

#[test]
fn timer_tick_rejects_invalid_overrides_before_advancing_any_clock() {
    let dir = tempfile::tempdir().unwrap();
    let mut kernel = open(&dir.path().join("timers.sqlite"));
    let start = run(
        &mut kernel,
        "mise.start_timer",
        json!({"label":"汤", "duration_secs":10}),
    );
    let id = start["timer"]["id"].as_str().unwrap();
    let before = run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":0}));
    for overrides in [
        json!(null),
        json!([]),
        json!({"invalid": 50}),
        json!({(id): -1}),
        json!({(id): 0.5}),
        json!({(id): 1001}),
    ] {
        let result = kernel.dispatch(ActionRequest::new(
            Actor::human("cook"),
            "mise.tick_timers",
            json!({"elapsed_ms":1000, "elapsed_by_timer_ms": overrides}),
        ));
        assert!(!matches!(result, Ok(DispatchOutcome::Applied(_))));
        assert_eq!(
            run(&mut kernel, "mise.tick_timers", json!({"elapsed_ms":0})),
            before
        );
    }
}
