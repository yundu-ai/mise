//! GPU performance driver. Run with tools/performance/mac.py.
use ironside_core::widget::WidgetKind;
use ironside_engine::runtime::{Event, PointerButton, PointerEventKind, PointerType, ScrollDelta};
use ironside_ui::{
    DesktopApp as Host, DesktopEventProxy, HostExtensionHooks, WindowConfig, WinitHost,
};
use mise_desktop::DesktopApp;
use mise_features::{MiseScreen, ThemeAppearance, build_builtin_bitmap_registry};
use std::io;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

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

fn scroll_positions(host: &Host) -> Vec<f32> {
    let tree = host.runtime().widget_tree().unwrap();
    let mut stack = vec![tree.root_id()];
    let mut positions = Vec::new();
    while let Some(id) = stack.pop() {
        let w = tree.get(id).unwrap();
        if w.style()
            .is_some_and(|s| s.effective_overflow_y().is_scrollable())
        {
            positions.push(host.runtime().scroll_offset(id).y);
        }
        stack.extend(w.children().iter().copied());
    }
    positions
}

fn main() -> Result<(), ironside_ui::Error> {
    let path = std::env::current_dir().unwrap();
    assert!(
        path.starts_with(std::env::temp_dir().canonicalize().unwrap())
            && path.join(".performance").is_file()
    );
    if std::env::args().nth(1).as_deref() == Some("seed") {
        let count = std::env::args()
            .nth(2)
            .map_or(4, |arg| arg.parse().expect("tier"));
        assert!(mise_features::demo::seed_performance_tier(
            &path,
            count,
            800.,
            mise_desktop::platform::create_platform_capabilities(),
        ));
        return Ok(());
    }
    let app = DesktopApp::open_persistent(&path, 800., ThemeAppearance::Light).unwrap();
    let state = app.state_signal();
    let shopping = state.with_untracked(|s| {
        assert_eq!(s.screen, MiseScreen::Library);
        s.i18n.t("nav-shopping")
    });
    let proxy_slot: Arc<OnceLock<DesktopEventProxy<String>>> = Arc::new(OnceLock::new());
    let ready_proxy = Arc::clone(&proxy_slot);
    let scroll_proxy = Arc::clone(&proxy_slot);
    let hooks = HostExtensionHooks {
        bitmap_registry: Some(build_builtin_bitmap_registry()),
        on_window_ready: Some(Box::new(move |_, proxy: DesktopEventProxy<String>| {
            let _ = ready_proxy.set(proxy.clone());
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
                        DesktopApp::open_persistent(&path, 800., ThemeAppearance::Light).unwrap();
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
                "scroll" => {
                    let proxy = scroll_proxy.get().expect("window ready").clone();
                    std::thread::spawn(move || {
                        let start = Instant::now();
                        let _ = proxy.send_custom("scroll_start".to_owned());
                        for i in 0..60u32 {
                            let cmd = if (i % 6) < 3 { "down" } else { "up" };
                            if proxy.send_custom(cmd.to_owned()).is_err() {
                                break;
                            }
                            let target =
                                start + Duration::from_nanos(u64::from(i + 1) * 16_666_667);
                            while let Some(rem) = target.checked_duration_since(Instant::now()) {
                                if rem > Duration::from_millis(2) {
                                    std::thread::sleep(rem - Duration::from_millis(2));
                                } else {
                                    std::thread::yield_now();
                                }
                            }
                        }
                        let _ = proxy.send_custom("scroll_end".to_owned());
                    });
                    false
                }
                "scroll_start" | "scroll_end" => false,
                "down" | "up" => {
                    let scale = f64::from(host.scale_factor());
                    let before = scroll_positions(host);
                    let dirty = host.handle_physical_wheel(
                        520. * scale,
                        350. * scale,
                        ScrollDelta::Pixels(0., if ev == "down" { 80. } else { -80. }),
                        Default::default(),
                    );
                    let after = scroll_positions(host);
                    eprintln!("ACK {ev} {}", before != after);
                    return dirty;
                }
                _ => panic!("unexpected command"),
            };
            eprintln!("ACK {ev} {changed}");
            changed
        })),
        ..Default::default()
    };
    WinitHost::run_with_extensions(
        // Set the probe level before the first drawable, not from a later callback.
        WindowConfig::new("Mise Performance", 800, 580).with_always_on_top(true),
        app,
        None,
        hooks,
    )
}
