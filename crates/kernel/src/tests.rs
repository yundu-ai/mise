use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use mise_core::{CookStep, IngredientLine, RecipeId, position_between};
use serde_json::json;
use tempfile::tempdir;

use crate::{MiseKernelApp, mise_default_kernel_config};

#[test]
fn headless_kernel_crud_collections_search_and_reopen() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("mise_kernel.db");
    let human = Actor::human("cook-1");

    let (recipe_id, col_id) = {
        let app = MiseKernelApp::open(&db_path).expect("open app");
        let mut kernel =
            AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("boot kernel");

        let col_out = match kernel
            .dispatch(ActionRequest::new(
                human.clone(),
                "mise.create_collection",
                json!({ "name": "Quick Weeknight" }),
            ))
            .expect("create collection")
        {
            DispatchOutcome::Applied(o) => o,
            other => panic!("expected Applied, got {other:?}"),
        };
        let col_id = col_out.output["collection"]["id"]
            .as_str()
            .expect("col id")
            .to_string();

        let rec_out = match kernel
            .dispatch(ActionRequest::new(
                human.clone(),
                "mise.create_recipe",
                json!({
                    "title": "Mapo Tofu",
                    "base_servings": 2.0,
                    "collection_ids": [col_id]
                }),
            ))
            .expect("create recipe")
        {
            DispatchOutcome::Applied(o) => o,
            other => panic!("expected Applied, got {other:?}"),
        };
        let recipe_id = rec_out.output["recipe"]["id"]
            .as_str()
            .expect("recipe id")
            .to_string();

        kernel
            .dispatch(ActionRequest::new(
                human.clone(),
                "mise.update_recipe",
                json!({
                    "recipe_id": recipe_id,
                    "title": "Sichuan Mapo Tofu",
                    "base_servings": 4.0
                }),
            ))
            .expect("update recipe");

        let tree = kernel.semantic_tree();
        assert!(
            tree.nodes()
                .values()
                .any(|n| n.label.as_deref() == Some("Sichuan Mapo Tofu"))
        );

        (recipe_id, col_id)
    };

    let reopened = MiseKernelApp::open(&db_path).expect("reopen");
    let mut kernel = AgentKernel::mount_with_config(reopened, mise_default_kernel_config())
        .expect("reboot kernel");

    let search_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.search_recipes",
            json!({ "text": "sichuan", "collection_id": col_id }),
        ))
        .expect("search")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("expected Applied, got {other:?}"),
    };
    assert_eq!(search_out.output["count"], 1);
    assert_eq!(search_out.output["recipes"][0]["id"], recipe_id);

    kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.delete_recipe",
            json!({ "recipe_id": recipe_id }),
        ))
        .expect("delete");
    let after = match kernel
        .dispatch(ActionRequest::new(
            Actor::human("cook-1"),
            "mise.search_recipes",
            json!({ "text": null, "collection_id": null }),
        ))
        .expect("search after delete")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("expected Applied, got {other:?}"),
    };
    assert_eq!(after.output["count"], 0);
}

#[test]
fn kernel_ingredient_scaling_reorder_and_cow_fork() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("cook-1");

    let created = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "Kung Pao Chicken", "base_servings": 2.0 }),
        ))
        .expect("create")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    let recipe_id = created.output["recipe"]["id"].as_str().unwrap().to_string();

    let chicken = IngredientLine::new("Chicken Thigh", 1024.0)
        .unwrap()
        .with_group("Main")
        .with_amount(300.0, "g")
        .unwrap();
    let chili = IngredientLine::new("Sichuan Peppercorn", position_between(Some(1024.0), None))
        .unwrap()
        .with_group("Aromatics")
        .with_note("少许");
    let step = CookStep::new("Stir-fry over high heat", 1024.0)
        .unwrap()
        .with_ingredients(vec![chicken.id])
        .with_duration_secs(180)
        .unwrap();

    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.set_recipe_content",
            json!({
                "recipe_id": recipe_id,
                "ingredients": [chicken, chili],
                "steps": [step]
            }),
        ))
        .expect("set content");

    let by_ing = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.search_recipes",
            json!({ "text": "peppercorn" }),
        ))
        .expect("search")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(by_ing.output["count"], 1);

    let scaled = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.scale_recipe",
            json!({ "recipe_id": recipe_id, "target_servings": 4.0 }),
        ))
        .expect("scale")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(scaled.output["ingredients"][0]["scaled_quantity"], 600.0);
    assert!(scaled.output["ingredients"][1]["scaled_quantity"].is_null());
    assert_eq!(scaled.output["ingredients"][1]["note"], "少许");

    let forked = match kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.fork_recipe",
            json!({ "recipe_id": recipe_id, "source_author": "Chef Wang" }),
        ))
        .expect("fork")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_ne!(forked.output["recipe"]["id"], recipe_id);
    assert_eq!(forked.output["recipe"]["origin"]["kind"], "forked");
    assert_eq!(
        forked.output["recipe"]["origin"]["source_recipe_id"],
        recipe_id
    );
}

#[test]
fn kernel_cook_log_actions_do_not_mutate_parent_recipe() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("cook-1");

    let created = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "Carbonara", "base_servings": 2.0 }),
        ))
        .expect("create")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    let recipe_id = created.output["recipe"]["id"].as_str().unwrap().to_string();
    let initial_updated_at = created.output["recipe"]["updated_at_ms"].as_i64().unwrap();

    let added = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.add_cook_log",
            json!({
                "recipe_id": recipe_id,
                "rating": 5,
                "notes": "Guanciale rendered slowly, silky emulsion"
            }),
        ))
        .expect("add log")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    let log_id = added.output["cook_log"]["id"].as_str().unwrap().to_string();

    let listed = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.list_cook_logs",
            json!({ "recipe_id": recipe_id }),
        ))
        .expect("list")
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(listed.output["count"], 1);

    let parsed_id = RecipeId::parse(&recipe_id).unwrap();
    let parent = kernel.app().store().get_recipe(parsed_id).unwrap().unwrap();
    assert_eq!(parent.updated_at_ms, initial_updated_at);

    kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.delete_cook_log",
            json!({ "cook_log_id": log_id }),
        ))
        .expect("delete log");
}

#[test]
fn two_hosts_keep_paused_timers_and_cancel_only_the_requested_one_after_restart() {
    use ironside_kernel::KernelApp;
    let dir = tempdir().unwrap();
    let db = dir.path().join("cooking.db");
    let mut first = MiseKernelApp::open(&db).unwrap();
    let mut second = MiseKernelApp::open(&db).unwrap();
    let start = |label| {
        ActionRequest::new(
            Actor::human("cook"),
            "mise.start_timer",
            json!({"label":label, "duration_secs":90}),
        )
    };
    let a = first.execute(&start("A")).unwrap()["timer"]["id"].clone();
    let b = second.execute(&start("B")).unwrap()["timer"]["id"].clone();
    let control = |id, command| {
        ActionRequest::new(
            Actor::human("cook"),
            "mise.control_timer",
            json!({"timer_id":id,"command":command}),
        )
    };
    let paused = first.execute(&control(a, "pause")).unwrap();
    second.execute(&control(b, "cancel")).unwrap();
    let restored = MiseKernelApp::open(&db).unwrap();
    assert_eq!(restored.timers().len(), 1);
    let timer = restored.timers().values().next().unwrap();
    assert_eq!(timer.label, "A");
    assert_eq!(timer.status, mise_core::TimerStatus::Paused);
    assert_eq!(
        timer.remaining_ms,
        paused["timer"]["remaining_ms"].as_u64().unwrap()
    );
}

#[test]
fn elapsed_time_while_closed_expires_only_running_timers() {
    use ironside_kernel::KernelApp;
    let dir = tempdir().unwrap();
    let db = dir.path().join("timers.db");
    let mut app = MiseKernelApp::open(&db).unwrap();
    for label in ["running", "paused"] {
        let out = app
            .execute(&ActionRequest::new(
                Actor::human("cook"),
                "mise.start_timer",
                json!({"label":label,"duration_secs":60}),
            ))
            .unwrap();
        if label == "paused" {
            app.execute(&ActionRequest::new(
                Actor::human("cook"),
                "mise.control_timer",
                json!({"timer_id":out["timer"]["id"],"command":"pause"}),
            ))
            .unwrap();
        }
    }
    drop(app);
    let mut reopened = MiseKernelApp::open(&db).unwrap();
    let before = reopened
        .timers()
        .values()
        .find(|t| t.label == "paused")
        .unwrap()
        .remaining_ms;
    // Simulate a later cold launch without sleeping or changing the system clock.
    reopened.cooking_checkpoint = None;
    reopened
        .restore_cooking(reopened.clock_ms + 120_000)
        .unwrap();
    assert_eq!(reopened.timers().len(), 2);
    for timer in reopened.timers().values() {
        if timer.label == "paused" {
            assert_eq!(timer.remaining_ms, before);
        } else {
            assert_eq!(timer.status, mise_core::TimerStatus::Completed);
            assert_eq!(timer.remaining_ms, 0);
        }
    }
}
