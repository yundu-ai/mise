#![cfg(feature = "wasm-sandbox")]

use std::path::Path;

use ironside_core::agent::ActionRisk;
use ironside_kernel::AgentKernel;
use ironside_plugins::error::PluginError;
use ironside_plugins::manifest::{Contribution, PluginInfo, PluginManifest, RuntimeType};
use ironside_plugins::runtime::{PluginState, SandboxLimits};
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use mise_plugins::{
    ButtonEmphasis, EXT_UI_SLOT, MisePluginHost, UiNode, UiSlotContribution, UiSlotId,
};
use serde_json::json;

const COMMON_MEMORY_AND_REALLOC: &str = r#"
  (memory (export "memory") 1)
  (global $heap (mut i32) (i32.const 16384))
  (func (export "cabi_realloc")
    (param $old_ptr i32) (param $old_size i32) (param $align i32) (param $new_size i32)
    (result i32)
    (local $mask i32)
    (local $ptr i32)
    (local.set $mask (i32.sub (local.get $align) (i32.const 1)))
    (local.set $ptr
      (i32.and
        (i32.add (global.get $heap) (local.get $mask))
        (i32.xor (local.get $mask) (i32.const -1))))
    (global.set $heap (i32.add (local.get $ptr) (local.get $new_size)))
    (local.get $ptr))
"#;

fn compile_component_from_wat(wat_source: &str) -> Vec<u8> {
    let mut core_wasm = wat::parse_str(wat_source).expect("WAT fixture must parse");
    let mut resolve = wit_parser::Resolve::default();
    let wit_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../ironside/crates/plugins/wit");
    let (pkg, _) = resolve
        .push_dir(&wit_dir)
        .expect("ironside-plugin.wit must parse");
    let world = resolve
        .select_world(pkg, Some("ironside-plugin"))
        .expect("world `ironside-plugin` must exist");
    wit_component::embed_component_metadata(
        &mut core_wasm,
        &resolve,
        world,
        wit_component::StringEncoding::UTF8,
    )
    .expect("embed component metadata");
    wit_component::ComponentEncoder::default()
        .module(&core_wasm)
        .expect("attach core module")
        .validate(true)
        .encode()
        .expect("encode validated WASM Component")
}

fn wasm_manifest(
    id: &str,
    capabilities: Vec<&str>,
    contributes: Vec<Contribution>,
) -> PluginManifest {
    PluginManifest {
        plugin: PluginInfo {
            id: id.to_string(),
            name: format!("WASM Plugin {id}"),
            version: "1.0.0".to_string(),
            api: "^0.1".to_string(),
            license: "MIT".to_string(),
            entry: "plugin.wasm".to_string(),
            runtime: RuntimeType::Wasm,
            targets: vec![],
            description: Some("Mise WASM Component Model sandbox plugin".to_string()),
            author: Some("Mise".to_string()),
        },
        dependencies: vec![],
        capabilities: capabilities.into_iter().map(str::to_string).collect(),
        contributes,
    }
}

fn healthy_component() -> Vec<u8> {
    let wat = format!(
        r#"
(module
  {COMMON_MEMORY_AND_REALLOC}
  (func (export "ironside:plugin/lifecycle@0.1.0#on-init")
    (param i32 i32 i32 i32 i32 i32) (result i32)
    (i32.const 0))
  (func (export "ironside:plugin/lifecycle@0.1.0#on-activate") (result i32)
    (i32.const 0))
  (func (export "ironside:plugin/lifecycle@0.1.0#on-deactivate") (result i32)
    (i32.const 0))
  (func (export "ironside:plugin/lifecycle@0.1.0#on-unload"))
)
"#
    );
    compile_component_from_wat(&wat)
}

fn runaway_loop_component() -> Vec<u8> {
    let wat = format!(
        r#"
(module
  {COMMON_MEMORY_AND_REALLOC}
  (func (export "ironside:plugin/lifecycle@0.1.0#on-init")
    (param i32 i32 i32 i32 i32 i32) (result i32)
    (i32.const 0))
  (func (export "ironside:plugin/lifecycle@0.1.0#on-activate") (result i32)
    (loop $spin
      (br $spin))
    (i32.const 0))
  (func (export "ironside:plugin/lifecycle@0.1.0#on-deactivate") (result i32)
    (i32.const 0))
  (func (export "ironside:plugin/lifecycle@0.1.0#on-unload"))
)
"#
    );
    compile_component_from_wat(&wat)
}

#[test]
fn wasm_component_plugin_renders_declarative_ui_slot_and_reclaims_on_unload() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let mut host = MisePluginHost::new();

    let slot_contrib = UiSlotContribution {
        slot: UiSlotId::RecipeDetailFooter,
        title: "WASM Spice Pairing Card".into(),
        badge: Some("WASM".into()),
        nodes: vec![
            UiNode::Metric {
                label: "Pairing".into(),
                value: "Star Anise + Ginger".into(),
                caption: Some("Computed inside WIT sandbox".into()),
            },
            UiNode::ActionButton {
                label: "Refresh Matches".into(),
                action: "mise.search_recipes".into(),
                params: json!({ "text": null }),
                emphasis: ButtonEmphasis::Secondary,
            },
        ],
        native_island: None,
    };

    let manifest = wasm_manifest(
        "community.wasm.spice_pair",
        vec!["extension.register.mise.ui_slot", "mise.search_recipes"],
        vec![Contribution {
            extension_point: EXT_UI_SLOT.into(),
            data: serde_json::to_value(&slot_contrib).unwrap(),
        }],
    );

    // Default-deny blocks loading before explicit capability grant.
    assert!(
        host.load_wasm_plugin(
            manifest.clone(),
            &healthy_component(),
            SandboxLimits::default()
        )
        .is_err()
    );

    host.allow_plugin_capability(
        "community.wasm.spice_pair",
        "extension.register.mise.ui_slot",
        ActionRisk::Write,
    );
    host.allow_plugin_capability(
        "community.wasm.spice_pair",
        "mise.search_recipes",
        ActionRisk::Read,
    );

    let pid = host
        .load_wasm_plugin(manifest, &healthy_component(), SandboxLimits::default())
        .unwrap();
    host.init_plugin(pid, &mut kernel).unwrap();
    host.activate_plugin(pid, &mut kernel).unwrap();

    let slots = host.ui_slot_contributions(UiSlotId::RecipeDetailFooter);
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].plugin_key, "community.wasm.spice_pair");
    // WASM plugins are strictly declarative and never authorized for native view islands.
    assert!(!slots[0].island_authorized);

    // Unload immediately reclaims UI slot contributions.
    host.unload_plugin(pid, &mut kernel).unwrap();
    assert!(
        host.ui_slot_contributions(UiSlotId::RecipeDetailFooter)
            .is_empty()
    );
    assert_eq!(host.runtime().registry().contribution_count(), 0);
}

#[test]
fn wasm_runaway_plugin_traps_fuel_exhausted_isolates_to_failed_and_reclaims_contributions() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let mut host = MisePluginHost::new();
    host.allow_plugin_capability(
        "community.wasm.runaway",
        "extension.register.mise.ui_slot",
        ActionRisk::Write,
    );

    let slot_contrib = UiSlotContribution {
        slot: UiSlotId::CookSessionOverlay,
        title: "Runaway Overlay".into(),
        badge: None,
        nodes: vec![],
        native_island: None,
    };
    let manifest = wasm_manifest(
        "community.wasm.runaway",
        vec!["extension.register.mise.ui_slot"],
        vec![Contribution {
            extension_point: EXT_UI_SLOT.into(),
            data: serde_json::to_value(&slot_contrib).unwrap(),
        }],
    );

    let limits = SandboxLimits {
        max_fuel_per_call: 50_000,
        ..SandboxLimits::default()
    };
    let pid = host
        .load_wasm_plugin(manifest, &runaway_loop_component(), limits)
        .unwrap();
    host.init_plugin(pid, &mut kernel).unwrap();

    let err = host
        .activate_plugin(pid, &mut kernel)
        .expect_err("infinite loop WASM plugin must exhaust fuel");
    assert!(matches!(err, PluginError::FuelExhausted { .. }));
    assert!(matches!(
        host.runtime().get_plugin_state(pid),
        Some(PluginState::Failed(_))
    ));
    // All manifest contributions registered before on_activate must be rolled back automatically!
    assert!(
        host.ui_slot_contributions(UiSlotId::CookSessionOverlay)
            .is_empty()
    );
    assert_eq!(host.runtime().registry().contribution_count(), 0);
}
