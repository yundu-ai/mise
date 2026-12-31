//! Headless 2x Retina visual audit screenshot renderer for Mise.
//!
//! Renders real platform shells across Light and Warm Charcoal Dark themes:
//! - `DesktopApp` (`1200x780` Large & `1040x760` Expanded): sidebar + multi-column grid + Master-Detail
//! - `MobileApp` on iPhone (`390x844` Compact): Large Title + 1-col feed + bottom 4-Tab bar
//! - `MobileApp` on iPad Landscape (`1024x768` Expanded): tablet nav + two-pane Master-Detail
//!
//! Usage:
//!   cargo run -p mise-visual-audit --offline -- [output_dir]

use std::path::PathBuf;

use image::RgbaImage;
use ironside_core::geometry::Size;
use ironside_render_gpu::GpuRenderer;
use ironside_render_software::SoftwareRenderer;
use ironside_ui::DesktopApp as IronsideDesktopHost;
use mise_desktop::DesktopApp;
use mise_features::{MiseScreen, ThemeAppearance};
use mise_i18n::AppLocale;
use mise_mobile_shell::MobileApp;

#[derive(Clone, Copy)]
enum ShellTarget {
    Desktop,
    Mobile,
}

struct AuditCase {
    filename: &'static str,
    shell: ShellTarget,
    width: f32,
    height: f32,
    scale: f32,
    screen: MiseScreen,
    appearance: ThemeAppearance,
    locale: AppLocale,
}

enum HeadlessBackend {
    Gpu(Box<GpuRenderer>),
    Software(Box<SoftwareRenderer>),
}

impl HeadlessBackend {
    fn initialize() -> Self {
        let mut backend = match GpuRenderer::new_headless() {
            Ok(gpu) => {
                println!("backend: headless GPU (wgpu)");
                Self::Gpu(Box::new(gpu))
            }
            Err(_) => {
                println!("backend: software rasterizer fallback");
                Self::Software(Box::new(SoftwareRenderer::new()))
            }
        };
        for tex in mise_features::decode_builtin_dish_textures() {
            match &mut backend {
                Self::Gpu(gpu) => {
                    let _ = gpu.upload_rgba_texture(tex.id, tex.width, tex.height, &tex.rgba);
                }
                Self::Software(sw) => {
                    let _ = sw.upload_rgba_texture(tex.id, tex.width, tex.height, &tex.rgba);
                }
            }
        }
        backend
    }

    fn render(
        &mut self,
        scene: &ironside_core::scene::RenderScene,
        logical: Size<f32>,
        scale: f32,
    ) -> Result<(u32, u32, Vec<u8>), Box<dyn std::error::Error>> {
        match self {
            Self::Gpu(gpu) => {
                let frame = gpu.render_to_rgba(scene, logical, scale)?;
                Ok((frame.width, frame.height, frame.pixels))
            }
            Self::Software(sw) => {
                let frame = sw.render_to_rgba(scene, logical, scale)?;
                Ok((frame.width, frame.height, frame.pixels))
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".scratch/visual-audit"));
    std::fs::create_dir_all(&out_dir)?;

    let cases = [
        AuditCase {
            filename: "desktop-library-grid-light.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 780.0,
            scale: 2.0,
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-library-grid-en-light.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 780.0,
            scale: 2.0,
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "desktop-detail-split-light.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 920.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-detail-split-en-light.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 920.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "desktop-detail-split-dark.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 920.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::WarmCharcoalDark,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-mealplan-light.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 780.0,
            scale: 2.0,
            screen: MiseScreen::MealPlan,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-cooking-dark.png",
            shell: ShellTarget::Desktop,
            width: 1040.0,
            height: 820.0,
            scale: 2.0,
            screen: MiseScreen::Cooking,
            appearance: ThemeAppearance::WarmCharcoalDark,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-drafts-light.png",
            shell: ShellTarget::Desktop,
            width: 1040.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::DraftReview,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-drafts-en-light.png",
            shell: ShellTarget::Desktop,
            width: 1040.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::DraftReview,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "desktop-edit-light.png",
            shell: ShellTarget::Desktop,
            width: 1040.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::EditRecipe,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "desktop-inbox-sync-en-light.png",
            shell: ShellTarget::Desktop,
            width: 1200.0,
            height: 780.0,
            scale: 2.0,
            screen: MiseScreen::InboxSync,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "mobile-mealplan-light.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::MealPlan,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "mobile-mealplan-en-light.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::MealPlan,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "mobile-shopping-light.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::Shopping,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "mobile-shopping-en-light.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::Shopping,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "mobile-library-light.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "mobile-detail-dark.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::WarmCharcoalDark,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "mobile-cooking-dark.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::Cooking,
            appearance: ThemeAppearance::WarmCharcoalDark,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "ipad-landscape-split-light.png",
            shell: ShellTarget::Mobile,
            width: 1024.0,
            height: 768.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "ipad-landscape-split-en-light.png",
            shell: ShellTarget::Mobile,
            width: 1024.0,
            height: 768.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::EnUs,
        },
        AuditCase {
            filename: "desktop-paywall-light.png",
            shell: ShellTarget::Desktop,
            width: 1120.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::Paywall,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
        AuditCase {
            filename: "mobile-paywall-light.png",
            shell: ShellTarget::Mobile,
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::Paywall,
            appearance: ThemeAppearance::Light,
            locale: AppLocale::ZhCn,
        },
    ];

    let mut backend = HeadlessBackend::initialize();

    for case in &cases {
        let logical = Size::new(case.width, case.height);
        let scene = match case.shell {
            ShellTarget::Desktop => {
                let app = DesktopApp::with_demo_viewport_locale(
                    case.width,
                    case.screen,
                    case.appearance,
                    case.locale,
                );
                let mut host = IronsideDesktopHost::new(app, logical, case.scale);
                host.take_scene_if_needed()
                    .ok_or("failed to build initial desktop render scene")?
            }
            ShellTarget::Mobile => {
                let app = MobileApp::with_demo_viewport_locale(
                    case.width,
                    case.screen,
                    case.appearance,
                    case.locale,
                );
                let mut host = IronsideDesktopHost::new(app, logical, case.scale);
                host.take_scene_if_needed()
                    .ok_or("failed to build initial mobile render scene")?
            }
        };
        let (width, height, pixels) = backend.render(&scene, logical, case.scale)?;
        let img = RgbaImage::from_raw(width, height, pixels)
            .ok_or("frame pixel buffer dimension mismatch")?;
        let path = out_dir.join(case.filename);
        img.save(&path)?;
        println!(
            "rendered {} ({}x{} @{}x)",
            path.display(),
            case.width,
            case.height,
            case.scale
        );
    }

    Ok(())
}
