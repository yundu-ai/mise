//! Integration test verifying declarative UI plugin slots work through `ExtensionHostPort`
//! with zero `mise-plugins` coupling in `mise-features` or `mise-runtime`.

use std::sync::{Arc, Mutex};

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::widget::{WidgetKind, WidgetTree};
use ironside_engine::runtime::Runtime;
use ironside_reactivity::Signal;
use mise_core::{
    ActiveUiSlotContribution, ButtonEmphasis, ExtensionDispatchOutcome, ExtensionHostPort,
    ExtensionPluginHandle, KernelActionDispatcher, NativeIslandHint, UiNode, UiSlotContribution,
    UiSlotId,
};
use mise_features::{EditorialPalette, MiseScreen, MiseUiState, ThemeAppearance, views};

struct MockExtHost {
    slots: Vec<(ExtensionPluginHandle, ActiveUiSlotContribution)>,
}

impl ExtensionHostPort for MockExtHost {
    fn ui_slot_contributions(
        &self,
        slot: UiSlotId,
        _locale_tag: &str,
    ) -> Vec<ActiveUiSlotContribution> {
        self.slots
            .iter()
            .filter(|(_, s)| s.contribution.slot == slot)
            .map(|(_, s)| s.clone())
            .collect()
    }

    fn dispatch_ui_slot_action(
        &self,
        plugin_key: &str,
        action: &str,
        params: serde_json::Value,
        dispatch_kernel: KernelActionDispatcher<'_>,
    ) -> Result<ExtensionDispatchOutcome, String> {
        if action == "mise.delete_recipe" {
            return Err("permission denied".into());
        }
        dispatch_kernel(plugin_key, action, params)
    }

    fn find_plugin_by_key(&self, plugin_key: &str) -> Option<ExtensionPluginHandle> {
        self.slots
            .iter()
            .find(|(_, s)| s.plugin_key == plugin_key)
            .map(|(h, _)| *h)
    }

    fn deactivate_plugin(&mut self, handle: ExtensionPluginHandle) {
        self.slots.retain(|(h, _)| *h != handle);
    }

    fn unload_plugin(&mut self, handle: ExtensionPluginHandle) {
        self.slots.retain(|(h, _)| *h != handle);
    }

    fn mark_plugin_failed(&mut self, handle: ExtensionPluginHandle, _reason: &str) {
        self.slots.retain(|(h, _)| *h != handle);
    }
}

fn contains_semantic_key(tree: &WidgetTree, expected: &str) -> bool {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, expected: &str) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if w.semantics().is_some_and(|s| s.key.as_str() == expected) {
            return true;
        }
        w.children().iter().any(|&c| walk(tree, c, expected))
    }
    walk(tree, tree.root_id(), expected)
}

fn contains_text(tree: &WidgetTree, needle: &str) -> bool {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, needle: &str) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if let WidgetKind::Text(content) = w.kind()
            && content.contains(needle)
        {
            return true;
        }
        w.children().iter().any(|&c| walk(tree, c, needle))
    }
    walk(tree, tree.root_id(), needle)
}

struct SlotHost {
    sig: Signal<MiseUiState>,
}

impl Component for SlotHost {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.sig.get();
        mise_features::sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();
        views::render_screen_content(self.sig, &snap, palette, layout, false)
    }
}

#[test]
fn decoupled_extension_host_port_renders_slots_and_reclaims_on_lifecycle() {
    let mock_host = Arc::new(Mutex::new(MockExtHost {
        slots: vec![
            (
                ExtensionPluginHandle(1),
                ActiveUiSlotContribution {
                    plugin_key: "ext.test.nutrition".into(),
                    contribution_id: 1,
                    island_authorized: false,
                    contribution: UiSlotContribution {
                        slot: UiSlotId::RecipeDetailFooter,
                        title: "Nutrition & Balance Lens".into(),
                        badge: None,
                        nodes: vec![UiNode::ActionButton {
                            label: "Search".into(),
                            action: "mise.search_recipes".into(),
                            params: serde_json::json!({ "text": null }),
                            emphasis: ButtonEmphasis::Secondary,
                        }],
                        native_island: None,
                    },
                },
            ),
            (
                ExtensionPluginHandle(2),
                ActiveUiSlotContribution {
                    plugin_key: "ext.test.sidebar".into(),
                    contribution_id: 2,
                    island_authorized: false,
                    contribution: UiSlotContribution {
                        slot: UiSlotId::LibrarySidebarTab,
                        title: "Cookbook Toolbox".into(),
                        badge: None,
                        nodes: vec![],
                        native_island: None,
                    },
                },
            ),
            (
                ExtensionPluginHandle(3),
                ActiveUiSlotContribution {
                    plugin_key: "ext.test.cook_assist".into(),
                    contribution_id: 3,
                    island_authorized: true,
                    contribution: UiSlotContribution {
                        slot: UiSlotId::CookSessionOverlay,
                        title: "Kitchen Copilot".into(),
                        badge: None,
                        nodes: vec![],
                        native_island: Some(NativeIslandHint {
                            semantic_key: "mise/island/kitchen_copilot".into(),
                            host_kind: "copilot".into(),
                            title: Some("Copilot".into()),
                        }),
                    },
                },
            ),
        ],
    }));

    let dir = tempfile::tempdir().expect("tempdir");
    let (rt, _) = mise_runtime::MiseRuntime::open_persistent(
        dir.path().join("slot-db"),
        mise_runtime::RuntimeBootstrapOptions::default(),
    )
    .expect("open persistent runtime");
    let rt = rt.with_extension_host(mock_host);
    let st = MiseUiState::from_runtime(rt, 1040.0, ThemeAppearance::Light);
    let sig = Signal::new(st);
    let mut runtime = Runtime::new();
    let _root = runtime.mount(SlotHost { sig });

    sig.update(|s| s.kitchen_profile.onboarding_completed = true);
    runtime.update();
    assert!(!contains_text(
        runtime.widget_tree().unwrap(),
        "Cookbook Toolbox"
    ));

    sig.update(|s| s.kitchen_profile.developer_mode_enabled = true);
    runtime.update();
    let lib_tree = runtime.widget_tree().unwrap();
    assert!(contains_semantic_key(
        lib_tree,
        "mise/plugin_slot/library_sidebar_tab"
    ));

    sig.update(|s| s.screen = MiseScreen::RecipeDetail);
    runtime.update();
    assert!(contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/recipe_detail_footer"
    ));

    sig.update(|s| s.screen = MiseScreen::Cooking);
    runtime.update();
    let cook_tree = runtime.widget_tree().unwrap();
    assert!(contains_semantic_key(
        cook_tree,
        "mise/plugin_slot/cook_session_overlay"
    ));
    assert!(contains_semantic_key(
        cook_tree,
        "mise/island/kitchen_copilot"
    ));

    let mut authorized_ok = false;
    let mut unauthorized_ok = true;
    sig.update(|s| {
        authorized_ok = s.dispatch_plugin_slot_action(
            "ext.test.nutrition",
            "mise.search_recipes",
            serde_json::json!({ "text": null }),
        );
        unauthorized_ok = s.dispatch_plugin_slot_action(
            "ext.test.nutrition",
            "mise.delete_recipe",
            serde_json::json!({ "recipe_id": "00000000-0000-0000-0000-000000000000" }),
        );
    });
    assert!(authorized_ok);
    assert!(!unauthorized_ok);

    let (p_nut, p_side, p_cook) = {
        let s = sig.get_untracked();
        let host_arc = s.runtime.as_ref().unwrap().plugin_host_handle();
        let host = host_arc.lock().unwrap();
        (
            host.find_plugin_by_key("ext.test.nutrition").unwrap(),
            host.find_plugin_by_key("ext.test.sidebar").unwrap(),
            host.find_plugin_by_key("ext.test.cook_assist").unwrap(),
        )
    };

    sig.update(|s| s.fail_plugin(p_cook, "simulated crash"));
    runtime.update();
    assert!(!contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/cook_session_overlay"
    ));

    sig.update(|s| {
        s.deactivate_plugin(p_nut);
        s.screen = MiseScreen::RecipeDetail;
    });
    runtime.update();
    assert!(!contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/recipe_detail_footer"
    ));

    sig.update(|s| {
        s.unload_plugin(p_side);
        s.screen = MiseScreen::Library;
    });
    runtime.update();
    assert!(!contains_semantic_key(
        runtime.widget_tree().unwrap(),
        "mise/plugin_slot/library_sidebar_tab"
    ));
}
