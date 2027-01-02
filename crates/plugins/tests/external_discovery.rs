//! End-to-end verification of core-decoupled external plugin discovery (`mise/plugins/`),
//! multi-platform runtime policies (Desktop vs. iOS App Store), and `ExtensionHostPort`.

use std::path::PathBuf;

use ironside_plugins::ipc::PlatformRuntimePolicy;
use mise_core::{ExtensionHostPort, UiSlotId};
use mise_plugins::MisePluginHost;

fn external_plugins_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("plugins")
}

#[test]
fn desktop_discovers_all_four_external_plugins_and_ios_blocks_wasm() {
    let dir = external_plugins_dir();
    assert!(
        dir.is_dir(),
        "external plugins directory must exist at {}",
        dir.display()
    );

    let desktop =
        MisePluginHost::discover_external_manifests(&dir, &PlatformRuntimePolicy::desktop())
            .expect("desktop discovery");
    assert_eq!(desktop.accepted.len(), 4, "desktop must accept all 4 external plugins");
    assert!(desktop.rejected.is_empty());

    let ios =
        MisePluginHost::discover_external_manifests(&dir, &PlatformRuntimePolicy::ios_app_store())
            .expect("ios discovery");
    assert_eq!(
        ios.accepted.len(),
        3,
        "iOS App Store policy must accept the 3 declarative plugins"
    );
    assert_eq!(
        ios.rejected.len(),
        1,
        "iOS App Store policy must reject the 1 local WASM plugin (cooklikehoc)"
    );
    assert_eq!(ios.rejected[0].0, "mise.official.cooklikehoc");
}

#[test]
fn mise_plugin_host_implements_decoupled_extension_host_port() {
    let mut host = MisePluginHost::new();
    let app = mise_kernel::MiseKernelApp::open_in_memory().expect("in-memory kernel");
    let mut kernel = ironside_kernel::AgentKernel::mount_with_config(
        app,
        mise_kernel::mise_default_kernel_config(),
    )
    .expect("mount kernel");
    mise_plugins::register_sample_ui_plugins(&mut host, &mut kernel).expect("register samples");

    let port: &dyn ExtensionHostPort = &host;
    let zh_slots = port.ui_slot_contributions(UiSlotId::RecipeDetailFooter, "zh-CN");
    assert!(zh_slots.iter().any(|s| s.contribution.title == "营养与均衡透镜"));
    let en_slots = port.ui_slot_contributions(UiSlotId::RecipeDetailFooter, "en-US");
    assert!(en_slots.iter().any(|s| s.contribution.title == "Nutrition & Balance Lens"));
    assert!(port.find_plugin_by_key("nonexistent.plugin").is_none());
}
