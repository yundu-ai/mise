//! macOS / Desktop GPU native launcher for Mise (`cargo run -p mise-desktop`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ironside_ui::{DesktopEventProxy, HostExtensionHooks, WindowConfig, WinitHost};
use mise_app::{MiseApp, MiseScreen, ThemeAppearance};

enum HostTick {
    Frame(u64),
}

fn main() -> Result<(), ironside_ui::Error> {
    let app =
        MiseApp::open_default_persistent(1040.0, ThemeAppearance::Light).unwrap_or_else(|err| {
            eprintln!("mise-desktop: failed to open persistent SQLite store ({err}); falling back");
            MiseApp::with_demo_library()
        });
    let state_tick = app.state_signal();
    let fan_open_tick = app.fan_open_signal();
    let anim_tick = app.anim_signal();
    let state_resize = app.state_signal();

    let in_flight = Arc::new(AtomicBool::new(false));
    let in_flight_bg = Arc::clone(&in_flight);
    let mut timer_accum_ms: u64 = 0;

    let hooks = HostExtensionHooks {
        on_window_ready: Some(Box::new(
            move |_controller, proxy: DesktopEventProxy<HostTick>| {
                let in_flight = Arc::clone(&in_flight_bg);
                std::thread::spawn(move || {
                    let mut last = Instant::now();
                    loop {
                        std::thread::sleep(Duration::from_millis(16));
                        // Strict back-pressure: never queue a new frame while the previous one
                        // is still being processed, keeping clicks and tab switches instantaneous.
                        if in_flight
                            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                            .is_err()
                        {
                            continue;
                        }
                        let now = Instant::now();
                        let dt_ms = now.duration_since(last).as_millis().min(100) as u64;
                        last = now;
                        if proxy.send_custom(HostTick::Frame(dt_ms)).is_err() {
                            break;
                        }
                    }
                });
            },
        )),
        on_custom_event: Some(Box::new(move |ev, _controller, desktop_app| match ev {
            HostTick::Frame(dt_ms) => {
                let mut needs_flush = false;
                let snap = state_tick.get_untracked();
                let is_fan_open = fan_open_tick.get_untracked();

                // 1. High-frequency DraftReview animations: only touch the isolated `anim` Signal
                //    so the parent shell and VerificationSheet never rebuild.
                if snap.screen == MiseScreen::DraftReview {
                    anim_tick.update(|clock| clock.advance(dt_ms));
                    needs_flush = true;
                }

                // 2. ActionFan staggered entrance: only update while actively opening.
                let fan_needs_update = (is_fan_open && !snap.action_fan_open)
                    || (!is_fan_open && snap.action_fan_open)
                    || (is_fan_open && snap.action_fan_progress < 1.0);

                // 3. CookingTimer countdown: only touch root state once per full second.
                timer_accum_ms += dt_ms;
                let timer_due =
                    timer_accum_ms >= 1_000 && snap.tray_timers.iter().any(|t| t.remaining_ms > 0);
                let timer_dt = if timer_due {
                    let elapsed = timer_accum_ms;
                    timer_accum_ms = 0;
                    elapsed
                } else {
                    0
                };

                if fan_needs_update || timer_due {
                    state_tick.update(|st| {
                        if is_fan_open && !st.action_fan_open {
                            st.action_fan_open = true;
                            st.action_fan_progress = 0.0;
                        } else if !is_fan_open && st.action_fan_open {
                            st.action_fan_open = false;
                            st.action_fan_progress = 1.0;
                        } else if is_fan_open && st.action_fan_progress < 1.0 {
                            let dt_secs = (dt_ms as f32 / 1_000.0).min(0.1);
                            st.action_fan_progress =
                                (st.action_fan_progress + dt_secs * 4.5).min(1.0);
                        }
                        if timer_dt > 0 {
                            st.tick_timers(timer_dt);
                        }
                    });
                    needs_flush = true;
                }

                let flushed = if needs_flush {
                    desktop_app.flush_external_updates()
                } else {
                    false
                };
                in_flight.store(false, Ordering::Release);
                flushed
            }
        })),
        on_window_resized: Some(Box::new(move |_handle, size, _scale| {
            state_resize.update(|st| {
                st.viewport_width = size.width;
            });
        })),
        ..HostExtensionHooks::default()
    };

    WinitHost::run_with_extensions(WindowConfig::new("Mise", 1040, 760), app, None, hooks)
}
