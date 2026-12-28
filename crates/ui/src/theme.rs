//! Shared design tokens, spacing, radius, and motion helpers derived from
//! [`ironside_widget::current_theme_tokens`]. Zero domain-specific colors are hardcoded here.

use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, BoxShadow, Color, StyleTransition, TransitionEasing,
};
use ironside_widget::{ThemeTokens, current_theme_tokens};

/// 4pt/8pt spacing scale shared across all `mise-ui` controls.
pub struct Spacing;

impl Spacing {
    pub const XXS: f32 = 4.0;
    pub const XS: f32 = 8.0;
    pub const SM: f32 = 12.0;
    pub const MD: f32 = 16.0;
    pub const LG: f32 = 24.0;
    pub const XL: f32 = 32.0;
}

/// Converged corner-radius scale.
pub struct Radius;

impl Radius {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 22.0;
    pub const PILL: f32 = 999.0;
}

/// Tactile transition presets aligned with Apple Fluid Interfaces.
pub struct Motion;

impl Motion {
    pub const PRESS: StyleTransition = StyleTransition::new(100, TransitionEasing::EaseOut);
    pub const SPRING: StyleTransition = StyleTransition::new(
        320,
        TransitionEasing::Spring {
            stiffness: 320.0,
            damping: 34.0,
        },
    );
    pub const MOMENTUM: StyleTransition = StyleTransition::new(
        350,
        TransitionEasing::Spring {
            stiffness: 300.0,
            damping: 26.0,
        },
    );
    pub const PRESS_SCALE: f32 = 0.96;
}

/// Returns the active Ironside [`ThemeTokens`] and subscribes the caller component.
pub fn active_tokens() -> ThemeTokens {
    current_theme_tokens()
}

/// Returns a subtle hairline border using the active theme's `border_normal`.
pub fn hairline_border(tokens: ThemeTokens, alpha: u8) -> Border {
    Border {
        width: 1.0,
        color: with_alpha(tokens.border_normal, alpha),
        style: BorderStyle::Solid,
    }
}

/// Returns a solid border using an explicit color.
pub fn solid_border(width: f32, color: Color) -> Border {
    Border {
        width,
        color,
        style: BorderStyle::Solid,
    }
}

/// Copies a color with a replaced alpha byte (`0..=255`).
pub const fn with_alpha(color: Color, alpha: u8) -> Color {
    Color::rgba(color.r, color.g, color.b, alpha)
}

/// Linearly blends two sRGB colors by `t` in `[0.0, 1.0]`.
pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    let lerp = |u: u8, v: u8| -> u8 { ((u as f32) + ((v as f32) - (u as f32)) * k).round() as u8 };
    Color::rgba(
        lerp(a.r, b.r),
        lerp(a.g, b.g),
        lerp(a.b, b.b),
        lerp(a.a, b.a),
    )
}

/// Soft ambient elevation shadow appropriate for floating cards and docks.
pub const fn soft_shadow(offset_y: f32, blur_radius: f32, alpha: u8) -> BoxShadow {
    BoxShadow {
        offset_x: 0.0,
        offset_y,
        blur_radius,
        spread_radius: 0.0,
        color: Color::rgba(0, 0, 0, alpha),
    }
}

/// Returns symmetric insets.
pub const fn pad_xy(horizontal: f32, vertical: f32) -> Insets<f32> {
    Insets {
        top: vertical,
        right: horizontal,
        bottom: vertical,
        left: horizontal,
    }
}

/// Returns uniform insets on all four sides.
pub const fn pad_all(value: f32) -> Insets<f32> {
    Insets {
        top: value,
        right: value,
        bottom: value,
        left: value,
    }
}
