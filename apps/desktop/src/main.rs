//! macOS / Desktop GPU native launcher for Mise (`cargo run -p mise-desktop`).

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use ironside_reactivity::Effect;
use ironside_ui::{DesktopEventProxy, HostExtensionHooks, WindowConfig, WinitHost};
use mise_desktop::DesktopApp;
use mise_features::{ThemeAppearance, build_builtin_bitmap_registry};

const TICK_IDLE: u8 = 0;
const TICK_TIMER_1HZ: u8 = 1;

enum HostTick {
    Navigation,
    Frame(u64),
    #[cfg(target_os = "macos")]
    Platform(serde_json::Value),
}

struct TickerControl {
    mode: AtomicU8,
    shutdown: AtomicBool,
    in_flight: AtomicBool,
    gate: Mutex<()>,
    wake: Condvar,
}

impl TickerControl {
    fn new() -> Self {
        Self {
            mode: AtomicU8::new(TICK_IDLE),
            shutdown: AtomicBool::new(false),
            in_flight: AtomicBool::new(false),
            gate: Mutex::new(()),
            wake: Condvar::new(),
        }
    }

    fn set_mode(&self, next: u8) {
        let prev = self.mode.swap(next, Ordering::AcqRel);
        if prev != next {
            let _guard = self.gate.lock();
            self.wake.notify_one();
        }
    }

    fn stop(&self) {
        self.shutdown.store(true, Ordering::Release);
        let _guard = self.gate.lock();
        self.wake.notify_all();
    }
}

fn main() -> Result<(), ironside_ui::Error> {
    let app =
        DesktopApp::open_default_persistent(1200.0, ThemeAppearance::Light).unwrap_or_else(|err| {
            eprintln!("mise-desktop: failed to open persistent SQLite store ({err})");
            DesktopApp::new(ironside_reactivity::Signal::new(
                mise_features::MiseUiState::storage_error(1200.0),
            ))
        });
    let navigation_focus = app.navigation_focus();
    let state_tick = app.state_signal();

    let state_resize = app.state_signal();

    let ticker = Arc::new(TickerControl::new());
    let ticker_effect = Arc::clone(&ticker);
    let _tick_mode_effect = Effect::new(move || {
        let mode = state_tick.with(|st| {
            if st
                .tray_timers
                .iter()
                .any(mise_core::CookingTimer::is_running)
            {
                TICK_TIMER_1HZ
            } else {
                TICK_IDLE
            }
        });
        ticker_effect.set_mode(mode);
    });

    let ticker_bg = Arc::clone(&ticker);
    let ticker_ev = Arc::clone(&ticker);
    let mut timer_accum_ms: u64 = 0;

    let registry = build_builtin_bitmap_registry();
    let hooks = HostExtensionHooks {
        bitmap_registry: Some(registry.clone()),
        on_window_ready: Some(Box::new(
            move |_controller, proxy: DesktopEventProxy<HostTick>| {
                let focus_proxy = proxy.clone();
                navigation_focus.connect(move || {
                    let _ = focus_proxy.send_custom(HostTick::Navigation);
                });
                #[cfg(target_os = "macos")]
                {
                    let events = proxy.clone();
                    mise_desktop::platform::connect(registry.clone(), move |event| {
                        let _ = events.send_custom(HostTick::Platform(event));
                    });
                }
                let ticker = Arc::clone(&ticker_bg);
                std::thread::spawn(move || {
                    let mut last = Instant::now();
                    loop {
                        if ticker.shutdown.load(Ordering::Acquire) {
                            break;
                        }
                        let mode = ticker.mode.load(Ordering::Acquire);
                        if mode == TICK_IDLE {
                            let Ok(guard) = ticker.gate.lock() else {
                                break;
                            };
                            if ticker.mode.load(Ordering::Acquire) == TICK_IDLE
                                && !ticker.shutdown.load(Ordering::Acquire)
                            {
                                drop(ticker.wake.wait(guard));
                            }
                            last = Instant::now();
                            continue;
                        }
                        let interval = Duration::from_millis(250);
                        if let Ok(guard) = ticker.gate.lock() {
                            drop(ticker.wake.wait_timeout(guard, interval));
                        }
                        if ticker.shutdown.load(Ordering::Acquire)
                            || ticker.mode.load(Ordering::Acquire) == TICK_IDLE
                        {
                            continue;
                        }
                        if ticker
                            .in_flight
                            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                            .is_err()
                        {
                            continue;
                        }
                        let now = Instant::now();
                        let dt_ms = now.duration_since(last).as_millis() as u64;
                        last = now;
                        if proxy.send_custom(HostTick::Frame(dt_ms)).is_err() {
                            break;
                        }
                    }
                });
            },
        )),
        on_custom_event: Some(Box::new(move |ev, _controller, desktop_app| match ev {
            #[cfg(target_os = "macos")]
            HostTick::Platform(event) => {
                state_tick.update(|st| st.platform_event(&event));
                desktop_app.flush_external_updates()
            }
            HostTick::Navigation => {
                mise_desktop::shell::NavigationFocus::restore(desktop_app.runtime_mut())
                    && desktop_app.flush_external_updates()
            }
            HostTick::Frame(dt_ms) => {
                let has_active_timers = state_tick.with_untracked(|st| {
                    st.tray_timers
                        .iter()
                        .any(mise_core::CookingTimer::is_running)
                });

                if has_active_timers {
                    timer_accum_ms += dt_ms;
                } else {
                    timer_accum_ms = 0;
                }
                let timer_due = has_active_timers && timer_accum_ms >= 1_000;
                let flushed = if timer_due {
                    let elapsed = timer_accum_ms;
                    timer_accum_ms = 0;
                    state_tick.update(|st| st.tick_timers(elapsed));
                    desktop_app.flush_external_updates()
                } else {
                    false
                };
                ticker_ev.in_flight.store(false, Ordering::Release);
                flushed
            }
        })),
        on_window_resized: Some(Box::new(move |_handle, size, _scale| {
            let changed =
                state_resize.with_untracked(|st| (st.viewport_width - size.width).abs() >= 1.0);
            if changed {
                state_resize.update(|st| {
                    st.viewport_width = size.width;
                });
            }
        })),
        ..HostExtensionHooks::default()
    };

    let result =
        WinitHost::run_with_extensions(WindowConfig::new("Mise", 1200, 780), app, None, hooks);
    ticker.stop();
    result
}
