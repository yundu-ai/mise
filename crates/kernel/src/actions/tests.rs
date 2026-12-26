use ironside_core::agent::{ActionError, ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use mise_core::{CookStep, IngredientLine};
use serde_json::json;

use crate::{MiseKernelApp, mise_default_kernel_config};

#[test]
fn multi_cook_sessions_and_concurrent_timers_surface_in_global_tray() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("cook-1");

    let r1 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "Steamed Fish", "base_servings": 2.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["recipe"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };
    let r2 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "Garlic Bok Choy", "base_servings": 2.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["recipe"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };

    let fish_ing = IngredientLine::new("Sea Bass", 1024.0)
        .unwrap()
        .with_amount(1.0, "whole")
        .unwrap();
    let steam_step = CookStep::new("Steam over rolling boil", 1024.0)
        .unwrap()
        .with_duration_secs(480)
        .unwrap();
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.set_recipe_content",
            json!({
                "recipe_id": r1,
                "ingredients": [fish_ing],
                "steps": [steam_step]
            }),
        ))
        .unwrap();

    let s1 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.start_cook_session",
            json!({ "recipe_id": r1, "target_servings": 4.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["session"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };
    let s2 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.start_cook_session",
            json!({ "recipe_id": r2, "target_servings": 2.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["session"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(kernel.app().sessions().len(), 2);

    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.toggle_session_ingredient",
            json!({ "session_id": s1, "ingredient_id": fish_ing.id }),
        ))
        .unwrap();
    let t1 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.start_timer",
            json!({ "session_id": s1, "step_id": steam_step.id }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["timer"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };

    let t2 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.start_timer",
            json!({ "session_id": s2, "label": "Blanch greens", "duration_secs": 60 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["timer"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };

    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.control_timer",
            json!({ "timer_id": t1, "command": "pause" }),
        ))
        .unwrap();
    let tick = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.tick_timers",
            json!({ "elapsed_ms": 65_000 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(
        tick.output["expired_timer_ids"].as_array().unwrap().len(),
        1
    );
    assert_eq!(tick.output["expired_timer_ids"][0], t2);

    let tree = kernel.semantic_tree();
    assert!(
        tree.nodes()
            .values()
            .any(|n| n.key.as_str() == format!("mise/timer/{t1}"))
    );
    assert!(
        tree.nodes()
            .values()
            .any(|n| n.key.as_str() == format!("mise/timer/{t2}"))
    );

    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.control_timer",
            json!({ "timer_id": t1, "command": "resume" }),
        ))
        .unwrap();
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.control_timer",
            json!({ "timer_id": t1, "command": "cancel" }),
        ))
        .unwrap();
    kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.finish_cook_session",
            json!({ "session_id": s2 }),
        ))
        .unwrap();
    assert_eq!(kernel.app().sessions().len(), 1);
}

#[test]
fn ai_actor_cannot_silently_mutate_recipes_and_must_stage_recipe_draft() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let ai = Actor::agent("mise-chef-ai");
    let human = Actor::human("cook-1");

    let direct_err = kernel
        .dispatch(ActionRequest::new(
            ai.clone(),
            "mise.create_recipe",
            json!({ "title": "Unauthorized Dish", "base_servings": 2.0 }),
        ))
        .expect_err("AI direct write must be denied");
    assert!(matches!(direct_err, ActionError::PermissionDenied { .. }));

    let draft_out = match kernel
        .dispatch(ActionRequest::new(
            ai.clone(),
            "mise.propose_draft",
            json!({
                "title": "AI Miso Glazed Eggplant",
                "base_servings": 2.0,
                "provider": "ollama:qwen",
                "rationale": "Uses leftover eggplant and white miso"
            }),
        ))
        .expect("propose draft")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("expected Applied, got {other:?}"),
    };
    let draft_id = draft_out.output["draft"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        kernel
            .app()
            .store()
            .search_recipes(&Default::default())
            .unwrap()
            .is_empty()
    );

    let ai_accept = kernel
        .dispatch(ActionRequest::new(
            ai,
            "mise.accept_draft",
            json!({ "draft_id": draft_id }),
        ))
        .expect("pending approval");
    assert!(matches!(ai_accept, DispatchOutcome::PendingApproval(_)));

    let accepted = match kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.accept_draft",
            json!({ "draft_id": draft_id }),
        ))
        .expect("human accept")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("expected Applied, got {other:?}"),
    };
    assert_eq!(
        accepted.output["recipe"]["title"],
        "AI Miso Glazed Eggplant"
    );
    assert_eq!(accepted.output["recipe"]["origin"]["kind"], "ai_generated");
    assert_eq!(
        kernel
            .app()
            .store()
            .search_recipes(&Default::default())
            .unwrap()
            .len(),
        1
    );
}
