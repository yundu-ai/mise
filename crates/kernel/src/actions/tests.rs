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

#[test]
fn all_kernel_action_input_schemas_pass_draft_2020_12_meta_schema() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let descriptors = kernel.actions();
    for expected in [
        "mise.validate_recipe_contract",
        "mise.import_schema_org",
        "mise.export_schema_org",
        "mise.export_recipe_markdown",
        "mise.import_recipe_bundle",
        "mise.export_recipe_bundle",
        "mise.reload_starter_pack",
        "mise.list_plugins",
        "mise.invoke_plugin_tool",
    ] {
        assert!(
            descriptors.iter().any(|d| d.name == expected),
            "missing expected action `{expected}`"
        );
    }
    for desc in descriptors {
        jsonschema::draft202012::meta::validate(&desc.input_schema)
            .unwrap_or_else(|e| panic!("action `{}` schema invalid: {e}", desc.name));
    }
}

#[test]
fn kernel_schema_org_validate_import_export_and_conflict_draft_flow() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("cook-1");
    let agent = Actor::agent("ext-agent");

    let invalid_doc = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "name": "Invalid Timer Dish",
        "cookTime": "twenty minutes"
    });
    let val_out = match kernel
        .dispatch(ActionRequest::new(
            agent.clone(),
            "mise.validate_recipe_contract",
            json!({ "document": invalid_doc }),
        ))
        .expect("agent read validate")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(val_out.output["valid"], false);

    // Agent direct import must be denied under default-deny policy.
    let valid_doc = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "identifier": "ext-mapo-01",
        "name": "Mapo Tofu Classic",
        "recipeYield": "4 servings",
        "prepTime": "PT10M",
        "cookTime": "PT15M",
        "totalTime": "PT25M",
        "recipeCategory": ["Sichuan", "Weeknight"],
        "recipeIngredient": ["400 g Silken tofu", "150 g Ground pork", "Sichuan peppercorn"],
        "recipeInstructions": [
            { "@type": "HowToStep", "text": "Simmer tofu cubes gently.", "performTime": "PT5M" }
        ],
        "nutrition": {
            "@type": "NutritionInformation",
            "servingSize": "1 bowl",
            "calories": "340 kcal",
            "proteinContent": "22 g",
            "sodiumContent": "890 mg"
        }
    });
    let agent_err = kernel
        .dispatch(ActionRequest::new(
            agent.clone(),
            "mise.import_schema_org",
            json!({ "document": valid_doc }),
        ))
        .expect_err("agent direct schema.org import must be denied");
    assert!(matches!(agent_err, ActionError::PermissionDenied { .. }));

    // Human imports Schema.org recipe, then exports it back and validates round-trip.
    let imp = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.import_schema_org",
            json!({ "document": valid_doc, "source_label": "partner-site" }),
        ))
        .expect("human import")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(imp.output["outcome"], "imported");
    let recipe_id = imp.output["recipe"]["id"].as_str().unwrap().to_string();

    let markdown = match kernel
        .dispatch(ActionRequest::new(
            agent.clone(),
            "mise.export_recipe_markdown",
            json!({ "recipe_id": recipe_id }),
        ))
        .expect("agent read Markdown")
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(markdown["recipe_id"], recipe_id);
    let text = markdown["markdown"].as_str().unwrap();
    assert!(text.starts_with("# Mapo Tofu Classic\n"));
    assert!(text.contains("400 g Silken tofu"));
    assert!(text.contains("1. Simmer tofu cubes gently. [duration: 300s]"));

    let exported = match kernel
        .dispatch(ActionRequest::new(
            agent,
            "mise.export_schema_org",
            json!({ "recipe_id": recipe_id }),
        ))
        .expect("agent read export")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(exported.output["document"]["prepTime"], "PT10M");
    assert_eq!(
        exported.output["document"]["nutrition"]["calories"],
        "340 kcal"
    );

    // Edit recipe locally -> triggers locally_modified = true, then re-import updated upstream -> draft!
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.update_recipe",
            json!({ "recipe_id": recipe_id, "title": "My Private Mapo Tofu" }),
        ))
        .expect("local edit");

    let mut upstream_v2 = valid_doc.clone();
    upstream_v2["name"] = json!("Mapo Tofu V2");
    let conflict = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.import_schema_org",
            json!({ "document": upstream_v2, "source_label": "partner-site" }),
        ))
        .expect("conflict import")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(conflict.output["outcome"], "draft_created");
    assert_eq!(kernel.app().drafts().len(), 1);

    // Bundle export -> re-import into fresh kernel -> reload starter pack.
    let bundle_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.export_recipe_bundle",
            json!({ "recipe_ids": [recipe_id] }),
        ))
        .expect("export bundle")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    let b64 = bundle_out.output["bundle_base64"].as_str().unwrap();

    let mut fresh_kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().expect("open"),
        mise_default_kernel_config(),
    )
    .expect("mount");
    let imp_bundle = match fresh_kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.import_recipe_bundle",
            json!({ "bundle_base64": b64, "source_label": "backup.mise" }),
        ))
        .expect("import bundle")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(
        imp_bundle.output["report"]["imported_recipe_ids"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let reloaded = match fresh_kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.reload_starter_pack",
            json!({}),
        ))
        .expect("reload starter")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert!(
        reloaded.output["report"]["imported_recipe_ids"]
            .as_array()
            .unwrap()
            .len()
            >= 4
    );
}
