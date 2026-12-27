//! Static-library C-ABI bridge for iOS / Android / HarmonyOS shells (zero `winit`, zero Web DOM).

use ironside_ui::AppController;
use mise_app::{MiseApp, MiseScreen, ThemeAppearance};

// Re-export all Ironside mobile bridge C-ABI symbols into `libmise_mobile_bridge.a`.
pub use ironside_ui::mobile_bridge::*;

/// Registers `MiseApp` as both the default and `"mise"` named mobile app factory.
/// Call once in `MiseAppDelegate` before creating `IronsideViewController(registeredAppName: "mise")`.
///
/// The factory mounts `MiseApp` at a compact 390pt-wide size (M3 `Compact` class) instead of the
/// 1040pt desktop demo default, so an iPhone lays out as a phone. The width is fixed at mount:
/// `ironside_app_resize` delivers the real surface size later, but `AppController` exposes no
/// resize callback, so rotation / iPad widths are not yet reflected in the responsive state.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_register() {
    ironside_ui::mobile_bridge::register_default_mobile_app_factory(create_mise_controller);
    ironside_ui::mobile_bridge::register_mobile_app_factory("mise", create_mise_controller);
}

/// Creates a controller for one mobile app instance backed by real local SQLite + StarterPack.
fn create_mise_controller() -> AppController {
    let mut controller = AppController::new();
    let app = MiseApp::open_default_persistent(MOBILE_PLACEHOLDER_WIDTH, ThemeAppearance::Light)
        .unwrap_or_else(|err| {
            eprintln!("mise-mobile-bridge: persistent store open failed ({err}); falling back");
            MiseApp::with_demo_viewport(
                MOBILE_PLACEHOLDER_WIDTH,
                MiseScreen::Library,
                ThemeAppearance::Light,
            )
        });
    controller.start(app);
    controller
}

/// Logical width used until the host reports the real surface size (iPhone portrait).
const MOBILE_PLACEHOLDER_WIDTH: f32 = 390.0;
