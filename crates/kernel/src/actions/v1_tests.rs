//! Integration tests for Mise 1.0 kernel actions (`KitchenProfile`, `MealPlan`, `ShoppingList`,
//! `RecipeInbox`, `DeviceSyncSession`, and entitlement/ad guardrails).

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use serde_json::json;

use crate::{MiseKernelApp, mise_default_kernel_config};

fn has_key(tree: &ironside_core::semantic::SemanticTree, key: &str) -> bool {
    tree.nodes().values().any(|n| n.key.as_str() == key)
}

#[test]
fn kitchen_profile_onboarding_skip_and_progressive_disclosure_flow() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("parent-1");

    // Default C1 profile: not onboarded yet, developer tools hidden from semantic tree.
    let initial_tree = kernel.semantic_tree();
    assert!(
        has_key(initial_tree, "mise/profile"),
        "profile node should be projected"
    );
    assert!(
        !has_key(initial_tree, "mise/developer_tools"),
        "C1 default profile must hide developer tools"
    );

    // Save C1 family planner onboarding profile.
    let out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.save_kitchen_profile",
            json!({
                "role": "family_planner",
                "household_size": 4,
                "dietary_tags": ["快手家常", "不吃辣"],
                "appliances": ["炒锅", "空气炸锅"]
            }),
        ))
        .expect("save profile")
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(out["default_home_tab"], "meal_plan");
    assert_eq!(out["default_servings"], 4.0);
    assert_eq!(out["developer_mode_visible"], false);

    // Still hidden for C1 after onboarding.
    assert!(!has_key(kernel.semantic_tree(), "mise/developer_tools"));

    // Opt into developer mode -> progressive disclosure exposes developer tools.
    let dev_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.toggle_developer_mode",
            json!({ "enabled": true }),
        ))
        .expect("toggle dev")
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(dev_out["developer_mode_visible"], true);
    assert!(has_key(kernel.semantic_tree(), "mise/developer_tools"));

    // Switch to GeekBuilder -> always visible, default home tab is library.
    let geek_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.save_kitchen_profile",
            json!({
                "role": "geek_builder",
                "household_size": 2
            }),
        ))
        .expect("save geek")
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(geek_out["default_home_tab"], "library");
    assert_eq!(geek_out["developer_mode_visible"], true);

    // Invalid household_size rejected.
    let err = kernel.dispatch(ActionRequest::new(
        human,
        "mise.save_kitchen_profile",
        json!({ "role": "solo_cook", "household_size": 0 }),
    ));
    assert!(err.is_err());
}

#[test]
fn skip_onboarding_marks_profile_completed_without_blocking() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("cook-skip");

    assert!(!kernel.app().kitchen_profile().onboarding_completed);
    kernel
        .dispatch(ActionRequest::new(human, "mise.skip_onboarding", json!({})))
        .expect("skip onboarding");
    assert!(kernel.app().kitchen_profile().onboarding_completed);
}

#[test]
fn meal_plan_inherits_household_servings_overrides_and_launches_cook_session() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("planner-1");

    // Set household size to 4.
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.save_kitchen_profile",
            json!({ "role": "family_planner", "household_size": 4 }),
        ))
        .expect("save profile");

    let rid = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "番茄炒蛋", "base_servings": 2.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["recipe"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };

    // Add without servings -> defaults to Dinner and inherits 4.0 servings from KitchenProfile.
    let entry_id = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.add_meal_plan_entry",
            json!({ "date": "2026-12-28", "recipe_id": rid }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => {
            assert_eq!(o.output["entry"]["slot"], "dinner");
            assert_eq!(o.output["entry"]["servings"], 4.0);
            o.output["entry"]["id"].as_str().unwrap().to_string()
        }
        other => panic!("unexpected {other:?}"),
    };

    assert!(has_key(
        kernel.semantic_tree(),
        &format!("mise/meal_plan/{entry_id}")
    ));

    // Move to next day lunch and override servings to 6 for guests.
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.move_meal_plan_entry",
            json!({ "entry_id": entry_id, "date": "2026-12-29", "slot": "lunch" }),
        ))
        .unwrap();
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.update_meal_plan_servings",
            json!({ "entry_id": entry_id, "servings": 6.0 }),
        ))
        .unwrap();

    // Launch CookSession directly from MealPlan -> carries 6.0 target servings.
    let cook_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.start_cook_session_from_meal_plan",
            json!({ "entry_id": entry_id }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(cook_out["session"]["target_servings"], 6.0);
    assert_eq!(kernel.app().sessions().len(), 1);

    // Remove entry emits tombstone and removes from list.
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.remove_meal_plan_entry",
            json!({ "entry_id": entry_id }),
        ))
        .unwrap();
    let list_out = match kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.list_meal_plan",
            json!({ "start_date": "2026-12-28", "end_date": "2026-12-30" }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(list_out["entries"].as_array().unwrap().len(), 0);
}

#[test]
fn shopping_list_generates_from_meal_plan_remembers_staples_and_exports() {
    let app = MiseKernelApp::open_in_memory().expect("open");
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("shopper-1");

    let r1 = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "葱烧鸡胸肉", "base_servings": 2.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["recipe"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };
    let ing1 = mise_core::IngredientLine::new("鸡胸肉", 1024.0)
        .unwrap()
        .with_amount(300.0, "g")
        .unwrap();
    let ing2 = mise_core::IngredientLine::new("生抽", 2048.0)
        .unwrap()
        .with_amount(30.0, "ml")
        .unwrap();
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.set_recipe_content",
            json!({ "recipe_id": r1, "ingredients": [ing1, ing2], "steps": [] }),
        ))
        .unwrap();

    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.add_meal_plan_entry",
            json!({ "date": "2026-12-28", "recipe_id": r1, "servings": 4.0 }),
        ))
        .unwrap();

    // Mark 生抽 as remembered pantry staple.
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.mark_pantry_staple",
            json!({ "ingredient_name": "生抽", "in_pantry": true }),
        ))
        .unwrap();

    // Generate shopping list -> 鸡胸肉 scaled to 600g, 生抽 flagged in_pantry.
    let gen_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.generate_shopping_list",
            json!({ "start_date": "2026-12-28", "end_date": "2026-12-30" }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(gen_out["generated_count"], 2);

    // Add manual household item (preserved across regenerations).
    kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.add_manual_shopping_item",
            json!({ "name": "厨房纸", "note": "2卷" }),
        ))
        .unwrap();

    let exp = match kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.export_shopping_list",
            json!({}),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    let text = exp["text"].as_str().unwrap();
    assert!(text.contains("鸡胸肉"));
    assert!(text.contains("600g"));
    assert!(text.contains("厨房纸"));
    assert!(!text.contains("生抽"));
}

#[test]
fn recipe_inbox_uses_zero_ai_for_json_ld_and_falls_back_to_ai_provider_via_draft_guardrail() {
    let app = MiseKernelApp::open_in_memory()
        .expect("open")
        .with_ai_provider(Box::new(
            mise_core::DeterministicMockAiProvider::with_quota(2),
        ));
    let mut kernel =
        AgentKernel::mount_with_config(app, mise_default_kernel_config()).expect("mount");
    let human = Actor::human("cook-inbox");

    // 1. HTML containing Schema.org JSON-LD -> parsed with zero AI calls!
    let html = r#"<html><head><script type="application/ld+json">
    {"@context":"https://schema.org","@type":"Recipe","name":"清蒸鲈鱼","recipeYield":"2 servings","recipeIngredient":["鲈鱼 1条"],"recipeInstructions":["水开后蒸8分钟"]}
    </script></head></html>"#;
    let json_ld_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.submit_inbox_item",
            json!({ "source_kind": "public_url", "raw_payload": html, "source_url": "https://example.com/fish" }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(json_ld_out["used_ai"], false);
    assert_eq!(json_ld_out["draft"]["proposed_recipe"]["title"], "清蒸鲈鱼");
    // Live library untouched until approved.
    assert!(
        kernel
            .app()
            .store()
            .search_recipes(&Default::default())
            .unwrap()
            .is_empty()
    );

    // 2. Unstructured pasted text -> falls back to AiProvider (1st of 2 quota calls) -> RecipeDraft.
    let paste_out = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.submit_inbox_item",
            json!({
                "source_kind": "text_paste",
                "raw_payload": "空气炸锅鸡翅\n- 鸡中翅 8个\n- 奥尔良腌料 1勺\n180度烤15分钟"
            }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(paste_out["used_ai"], true);
    let draft_id = paste_out["draft"]["id"].as_str().unwrap().to_string();

    // Accept draft into library, then run AI adapt (2nd of 2 quota calls).
    let accepted = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.accept_draft",
            json!({ "draft_id": draft_id }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output["recipe"]["id"].as_str().unwrap().to_string(),
        other => panic!("unexpected {other:?}"),
    };
    let adapted = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.adapt_recipe_with_ai",
            json!({ "recipe_id": accepted, "instruction": "减油少盐版" }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o.output,
        other => panic!("unexpected {other:?}"),
    };
    assert!(
        adapted["draft"]["proposed_recipe"]["title"]
            .as_str()
            .unwrap()
            .contains("减油少盐版")
    );

    // 3rd AI call exceeds quota -> rejected cleanly with upgrade hint, inbox records Failed.
    let quota_err = kernel.dispatch(ActionRequest::new(
        human,
        "mise.submit_inbox_item",
        json!({ "source_kind": "photo_ocr", "raw_payload": "红烧肉\n- 五花肉" }),
    ));
    assert!(quota_err.is_err());
}
