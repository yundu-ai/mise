//! Headless visual audit screenshot renderer for Mise.
//!
//! Renders Desktop (Expanded 1040x760), Tablet (Medium 768x1024), and Mobile (Compact 390x844)
//! viewports across Light and Warm Charcoal Dark themes into PNG screenshots for visual QA.
//! Uses headless GPU rendering when available and falls back seamlessly to `SoftwareRenderer`
//! in sandboxed or headless CI environments.
//!
//! Usage:
//!   cargo run -p mise-desktop --example render_audit --offline [output_dir]

use std::path::PathBuf;

use image::RgbaImage;
use ironside_core::geometry::Size;
use ironside_render_gpu::GpuRenderer;
use ironside_render_software::SoftwareRenderer;
use ironside_ui::DesktopApp;
use mise_app::{MiseApp, MiseScreen, ThemeAppearance};

struct AuditCase {
    filename: &'static str,
    width: f32,
    height: f32,
    scale: f32,
    screen: MiseScreen,
    appearance: ThemeAppearance,
}

enum HeadlessBackend {
    Gpu(Box<GpuRenderer>),
    Software(Box<SoftwareRenderer>),
}

impl HeadlessBackend {
    fn initialize() -> Self {
        match GpuRenderer::new_headless() {
            Ok(gpu) => {
                println!("backend: headless GPU (wgpu)");
                Self::Gpu(Box::new(gpu))
            }
            Err(_) => {
                println!("backend: software rasterizer fallback");
                Self::Software(Box::new(SoftwareRenderer::new()))
            }
        }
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
            filename: "desktop-library-light.png",
            width: 1040.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
        },
        AuditCase {
            filename: "desktop-detail-light.png",
            width: 1040.0,
            height: 1120.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::Light,
        },
        AuditCase {
            filename: "desktop-detail-dark.png",
            width: 1040.0,
            height: 1120.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::WarmCharcoalDark,
        },
        AuditCase {
            filename: "desktop-cooking-dark.png",
            width: 1040.0,
            height: 920.0,
            scale: 2.0,
            screen: MiseScreen::Cooking,
            appearance: ThemeAppearance::WarmCharcoalDark,
        },
        AuditCase {
            filename: "desktop-drafts-light.png",
            width: 1040.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::DraftReview,
            appearance: ThemeAppearance::Light,
        },
        AuditCase {
            filename: "desktop-edit-light.png",
            width: 1040.0,
            height: 760.0,
            scale: 2.0,
            screen: MiseScreen::EditRecipe,
            appearance: ThemeAppearance::Light,
        },
        AuditCase {
            filename: "mobile-library-light.png",
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::Library,
            appearance: ThemeAppearance::Light,
        },
        AuditCase {
            filename: "mobile-detail-dark.png",
            width: 390.0,
            height: 844.0,
            scale: 2.0,
            screen: MiseScreen::RecipeDetail,
            appearance: ThemeAppearance::WarmCharcoalDark,
        },
    ];

    let mut backend = HeadlessBackend::initialize();

    for case in &cases {
        let logical = Size::new(case.width, case.height);
        let app = MiseApp::with_demo_viewport(case.width, case.screen, case.appearance);
        let mut host = DesktopApp::new(app, logical, case.scale);
        let scene = host
            .take_scene_if_needed()
            .ok_or("failed to build initial render scene")?;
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
