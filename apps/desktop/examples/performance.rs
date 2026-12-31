//! GPU performance driver. Run with tools/performance/mac.py.
use ironside_core::widget::WidgetKind;
use ironside_engine::runtime::{Event, PointerButton, PointerEventKind, PointerType, ScrollDelta};
use ironside_ui::{
    DesktopApp as Host, DesktopEventProxy, HostExtensionHooks, WindowConfig, WinitHost,
};
use mise_desktop::DesktopApp;
use mise_features::{MiseScreen, ThemeAppearance, build_builtin_bitmap_registry};
use std::io;

fn interact(host: &mut Host, label: &str) -> bool {
    let tree = host.runtime().widget_tree().unwrap();
    let mut stack = vec![tree.root_id()];
    let scale = f64::from(host.scale_factor());
    while let Some(id) = stack.pop() {
        let w = tree.get(id).unwrap();
        if (matches!(w.kind(), WidgetKind::Text(t) if t.as_str()==label)
            || w.semantics().is_some_and(|s| s.key.as_str() == label))
            && let Some(g) = host.layout().geometry(id)
        {
            if label == "mise/library/search" {
                host.runtime_mut()
                    .dispatch_event(Event::NativeControl(
                        ironside_core::native_control::NativeControlEvent::TextChanged {
                            widget_id: id,
                            value: "面".to_owned(),
                            revision: 1,
                        },
                    ))
                    .unwrap();
                return host.flush_external_updates();
            }
            let r = g.rect;
            let x = f64::from(r.x + r.width / 2.) * scale;
            let y = f64::from(r.y + r.height / 2.) * scale;
            let down = host.handle_physical_click(x, y, PointerButton::Left);
            return host.handle_physical_pointer(
                PointerEventKind::Up,
                x,
                y,
                PointerButton::Left,
                PointerType::Mouse,
                Default::default(),
            ) || down;
        }
        stack.extend(w.children().iter().rev().copied());
    }
    panic!("missing target {label}");
}

fn main() -> Result<(), ironside_ui::Error> {
    let path = std::env::current_dir().unwrap();
    assert!(
        path.starts_with(std::env::temp_dir().canonicalize().unwrap())
            && path.join(".performance").is_file()
    );
    let open = || DesktopApp::open_persistent(&path, 1200., ThemeAppearance::Light).unwrap();
    let app = open();
    let state = app.state_signal();
    if std::env::args().nth(1).as_deref() == Some("seed") {
        state.update(|s| {
            assert_eq!(s.recipes.len(), 4);
            s.skip_onboarding();
            assert!(s.add_meal_plan(
                "2026-12-30",
                mise_core::MealSlot::Dinner,
                s.recipes[0].id,
                2.
            ));
            assert!(!s.shopping_list.is_empty());
        });
        return Ok(());
    }
    let shopping = state.with_untracked(|s| {
        assert_eq!(s.screen, MiseScreen::Library);
        s.i18n.t("nav-shopping")
    });
    let hooks = HostExtensionHooks {
        bitmap_registry: Some(build_builtin_bitmap_registry()),
        on_window_ready: Some(Box::new(move |_, proxy: DesktopEventProxy<String>| {
            std::thread::spawn(move || {
                for line in io::stdin().lines() {
                    if proxy.send_custom(line.unwrap()).is_err() {
                        break;
                    }
                }
                let _ = proxy.exit_app();
            });
        })),
        on_custom_event: Some(Box::new(move |ev, _, host| {
            let changed = match ev.as_str() {
                "shop" => {
                    let dirty = interact(host, &shopping);
                    assert_eq!(state.with_untracked(|s| s.screen), MiseScreen::Shopping);
                    dirty
                }
                "check" => {
                    let name = state.with_untracked(|s| s.shopping_list[0].ingredient_name.clone());
                    let dirty = interact(host, &name);
                    assert!(state.with_untracked(|s| s.shopping_list[0].checked));
                    dirty
                }
                "restore" => {
                    let reopened =
                        DesktopApp::open_persistent(&path, 1200., ThemeAppearance::Light).unwrap();
                    let saved = reopened.state_signal().get_untracked();
                    assert!(saved.shopping_list[0].checked);
                    state.set(saved);
                    host.flush_external_updates()
                }
                "input" => {
                    let dirty = interact(host, "mise/library/search");
                    assert!(state.with_untracked(|s| s.search_query.contains('面')));
                    dirty
                }
                "redraw" => {
                    host.request_redraw();
                    true
                }
                "down" | "up" => {
                    let scale = f64::from(host.scale_factor());
                    host.handle_physical_wheel(
                        680. * scale,
                        550. * scale,
                        ScrollDelta::Pixels(0., if ev == "down" { 80. } else { -80. }),
                        Default::default(),
                    )
                }
                _ => panic!("unexpected command"),
            };
            eprintln!("ACK {ev} {changed}");
            changed
        })),
        ..Default::default()
    };
    WinitHost::run_with_extensions(
        WindowConfig::new("Mise Performance", 1200, 780),
        app,
        None,
        hooks,
    )
}
