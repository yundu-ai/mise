use std::path::Path;
use std::sync::{Arc, Mutex};

use ironside_core::agent::{ActionError, ActionRequest, ActionRisk, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use ironside_plugins::manifest::Contribution;
use ironside_plugins::runtime::PluginState;
use mise_core::{MiseError, RecipeId};
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use serde_json::{Value, json};

use crate::{
    CAP_IMPORTER_RUN, CAP_TOOL_INVOKE, EXT_IMPORTER, EXT_UI_SLOT, ImporterHandler, ImporterOutput,
    MisePluginHost, SAMPLE_KITCHEN_ASSIST_PLUGIN_ID, SAMPLE_NUTRITION_PLUGIN_ID,
    SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID, SharedPluginActionBridge, StaticManifestPlugin, UiSlotId,
    register_sample_ui_plugins, static_manifest,
};

struct DemoSchemaOrgImporter;

impl ImporterHandler for DemoSchemaOrgImporter {
    fn importer_id(&self) -> &str {
        "demo_schema_org"
    }

    fn run_import(
        &self,
        _source_path: &Path,
        _options: &Value,
    ) -> Result<ImporterOutput, MiseError> {
        Ok(ImporterOutput::SchemaOrgDocuments(vec![json!({
            "@context": "https://schema.org",
            "@type": "Recipe",
            "identifier": "demo-001",
            "name": "Plugin Imported Congee",
            "recipeYield": "2 servings",
            "prepTime": "PT5M",
            "cookTime": "PT35M",
            "recipeCategory": ["Morning Comfort"],
            "recipeIngredient": ["100 g Jasmine rice", "1000 ml Water"],
            "recipeInstructions": [{ "@type": "HowToStep", "text": "Simmer until creamy." }]
        })]))
    }
}

#[test]
fn default_deny_blocks_ungranted_plugin_and_runtime_revocation_takes_effect_immediately() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let mut host = MisePluginHost::new();

    // Without policy allow rule, loading a plugin that requests capabilities is denied immediately.
    let manifest = static_manifest(
        "thirdparty.untrusted",
        "Untrusted Importer",
        vec!["extension.register.mise.importer", CAP_IMPORTER_RUN],
        vec![Contribution {
            extension_point: EXT_IMPORTER.into(),
            data: json!({ "id": "demo_schema_org" }),
        }],
    );
    assert!(
        host.load_static_plugin(manifest.clone(), Box::new(StaticManifestPlugin::new()))
            .is_err(),
        "default-deny policy must reject unauthorized plugin capabilities"
    );

    // Explicitly grant capabilities, load/init/activate, run importer -> succeeds.
    host.allow_plugin_capability(
        "thirdparty.untrusted",
        "extension.register.mise.importer",
        ActionRisk::Write,
    );
    host.allow_plugin_capability("thirdparty.untrusted", CAP_IMPORTER_RUN, ActionRisk::Write);

    let pid = host
        .load_static_plugin(manifest, Box::new(StaticManifestPlugin::new()))
        .unwrap();
    host.attach_importer(pid, Arc::new(DemoSchemaOrgImporter));
    host.init_plugin(pid, &mut kernel).unwrap();
    host.activate_plugin(pid, &mut kernel).unwrap();

    let output = host
        .run_importer(pid, Path::new("."), &json!({}))
        .expect("authorized importer must emit validated Schema.org output");
    assert!(matches!(output, ImporterOutput::SchemaOrgDocuments(docs) if docs.len() == 1));

    // Runtime revocation takes effect immediately on the very next call!
    host.revoke_plugin_capability("thirdparty.untrusted", CAP_IMPORTER_RUN);
    let err = host
        .run_importer(pid, Path::new("."), &json!({}))
        .expect_err("revoked capability must block subsequent importer call");
    assert!(matches!(err, MiseError::PermissionDenied(_)));
}

#[test]
fn transformer_always_routes_through_recipe_draft_and_never_mutates_live_recipe() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let human = Actor::human("cook-1");
    let created = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.create_recipe",
            json!({ "title": "Commercial 20-Portion Stir Fry", "base_servings": 20.0 }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    let rid = RecipeId::parse(created.output["recipe"]["id"].as_str().unwrap()).unwrap();

    let mut host = MisePluginHost::new();
    let ids = register_sample_ui_plugins(&mut host, &mut kernel).unwrap();
    let assist_id = ids[2];

    // Transformer proposes a 2-serving home rewrite -> staged as pending RecipeDraft!
    let outcome = host
        .run_transformer(
            assist_id,
            rid,
            &json!({ "target_servings": 2.0 }),
            &mut kernel,
        )
        .expect("transformer must stage RecipeDraft");
    assert!(matches!(outcome, DispatchOutcome::Applied(_)));
    assert_eq!(kernel.app().drafts().len(), 1);

    // Live recipe MUST remain untouched until human approves.
    let live = kernel.app().store().get_recipe(rid).unwrap().unwrap();
    assert_eq!(live.base_servings, 20.0);

    // Attempting to dispatch unauthorized destructive action from plugin UI slot is denied.
    let err = host
        .dispatch_ui_slot_action(
            SAMPLE_NUTRITION_PLUGIN_ID,
            "mise.delete_recipe",
            json!({ "recipe_id": rid.to_string() }),
            &mut kernel,
        )
        .expect_err("unauthorized destructive action must be denied");
    assert!(matches!(err, ActionError::PermissionDenied { .. }));

    // Authorized UI slot button dispatch succeeds via KernelPluginBridge.
    let ok = host
        .dispatch_ui_slot_action(
            SAMPLE_NUTRITION_PLUGIN_ID,
            "mise.search_recipes",
            json!({ "text": "Commercial" }),
            &mut kernel,
        )
        .expect("authorized UI slot button dispatch must succeed");
    assert!(matches!(ok, DispatchOutcome::Applied(o) if o.output["count"] == 1));
}

#[test]
fn kernel_plugin_actions_and_automatic_reclamation_on_deactivate_unload_and_failure() {
    let shared_host = Arc::new(Mutex::new(MisePluginHost::new()));
    let app = MiseKernelApp::open_in_memory()
        .unwrap()
        .with_plugin_bridge(Box::new(SharedPluginActionBridge::new(Arc::clone(
            &shared_host,
        ))));
    let mut kernel = AgentKernel::mount_with_config(app, mise_default_kernel_config()).unwrap();
    let ids = {
        let mut host = shared_host.lock().unwrap();
        register_sample_ui_plugins(&mut host, &mut kernel).unwrap()
    };
    assert_eq!(ids.len(), 3);

    // All three fixed UI slots have active contributions; Kitchen Assist has an authorized island.
    {
        let host = shared_host.lock().unwrap();
        assert_eq!(
            host.ui_slot_contributions(UiSlotId::RecipeDetailFooter)
                .len(),
            1
        );
        assert_eq!(
            host.ui_slot_contributions(UiSlotId::LibrarySidebarTab)
                .len(),
            1
        );
        let cook_slots = host.ui_slot_contributions(UiSlotId::CookSessionOverlay);
        assert_eq!(cook_slots.len(), 1);
        assert!(cook_slots[0].island_authorized);
        assert_eq!(host.declared_islands().len(), 1);

        // Tool invocation through MisePluginHost -> KernelPluginBridge succeeds.
        let tool_out = host
            .invoke_tool(
                SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID,
                "pantry_summary",
                &json!({ "query": null }),
                &mut kernel,
            )
            .expect("authorized mise.tool must run through KernelPluginBridge");
        assert_eq!(tool_out["tool"], "pantry_summary");
    }

    let human = Actor::human("cook-1");
    let listed = match kernel
        .dispatch(ActionRequest::new(
            human.clone(),
            "mise.list_plugins",
            json!({}),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(listed.output["count"], 3);

    let invoked = match kernel
        .dispatch(ActionRequest::new(
            human,
            "mise.invoke_plugin_tool",
            json!({
                "plugin_id": SAMPLE_SIDEBAR_TOOLS_PLUGIN_ID,
                "tool": "pantry_summary",
                "params": { "query": "tofu" }
            }),
        ))
        .unwrap()
    {
        DispatchOutcome::Applied(o) => o,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(invoked.output["output"]["tool"], "pantry_summary");

    // Deactivate, unload, and fail plugins -> immediate idempotent cleanup of all slots & islands.
    let mut host = shared_host.lock().unwrap();
    host.deactivate_plugin(ids[0], &mut kernel).unwrap();
    assert!(
        host.ui_slot_contributions(UiSlotId::RecipeDetailFooter)
            .is_empty()
    );
    assert_eq!(
        host.runtime().get_plugin_state(ids[0]),
        Some(PluginState::Deactivated)
    );

    host.mark_plugin_failed(ids[2], "simulated crash", &mut kernel)
        .unwrap();
    assert!(
        host.ui_slot_contributions(UiSlotId::CookSessionOverlay)
            .is_empty()
    );
    assert!(host.declared_islands().is_empty());
    assert!(matches!(
        host.runtime().get_plugin_state(ids[2]),
        Some(PluginState::Failed(_))
    ));

    host.unload_plugin(ids[1], &mut kernel).unwrap();
    assert!(
        host.ui_slot_contributions(UiSlotId::LibrarySidebarTab)
            .is_empty()
    );
    assert_eq!(host.runtime().registry().contribution_count(), 0);

    // Ensure `CAP_TOOL_INVOKE` and `EXT_UI_SLOT` constants remain exercised.
    assert_eq!(EXT_UI_SLOT, "mise.ui_slot");
    assert_eq!(CAP_TOOL_INVOKE, "mise.tool.invoke");
    assert_eq!(
        SAMPLE_KITCHEN_ASSIST_PLUGIN_ID,
        "mise.builtin.kitchen_assist"
    );
}
