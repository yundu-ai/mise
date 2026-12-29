//! Soft-glass & refined warm-stone color palette backed by `ironside_widget::theme`
//! (`ThemePalette`, `ThemeTokens`, `ThemeMode::{Light, Dark, System}`, and `THEME_SIGNAL`).
//! Aligns with iOS 26 / macOS native material depth while preserving Mise's Terracotta identity.

use ironside_core::style::Color;
use ironside_widget::{
    SystemColorScheme, ThemeMode, ThemePalette, ThemeTokens, current_theme_tokens,
    set_custom_theme_palette, set_theme_mode, theme_signal,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeAppearance {
    #[default]
    Light,
    WarmCharcoalDark,
    System,
}

impl ThemeAppearance {
    pub const fn to_theme_mode(self) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::WarmCharcoalDark => ThemeMode::Dark,
            Self::System => ThemeMode::System,
        }
    }

    pub const fn cycle(self) -> Self {
        match self {
            Self::Light => Self::WarmCharcoalDark,
            Self::WarmCharcoalDark => Self::System,
            Self::System => Self::Light,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::WarmCharcoalDark => "Dark",
            Self::System => "System",
        }
    }

    /// Resolves whether the effective surface is dark given the host OS scheme.
    pub const fn is_dark(self, system: SystemColorScheme) -> bool {
        match self {
            Self::Light => false,
            Self::WarmCharcoalDark => true,
            Self::System => matches!(system, SystemColorScheme::Dark),
        }
    }
}

/// Mise Light Mode tokens — refined warm-stone canvas + pure translucent glass surfaces.
pub const fn mise_light_tokens() -> ThemeTokens {
    ThemeTokens {
        surface_canvas: Color::rgb(0xF3, 0xF2, 0xEE),
        surface_panel: Color::rgb(0xFF, 0xFF, 0xFF),
        surface_control: Color::rgb(0xE9, 0xE7, 0xE1),
        surface_popup: Color::rgb(0xFF, 0xFF, 0xFF),
        text_primary: Color::rgb(0x18, 0x17, 0x15),
        text_muted: Color::rgb(0x6B, 0x68, 0x62),
        text_title: Color::rgb(0x18, 0x17, 0x15),
        text_on_accent: Color::rgb(0xFF, 0xFF, 0xFF),
        border_normal: Color::rgba(0x18, 0x17, 0x15, 0x14),
        border_focus: Color::rgb(0xD4, 0x52, 0x2E),
        accent_primary: Color::rgb(0xD4, 0x52, 0x2E),
        accent_hover: Color::rgb(0xBE, 0x45, 0x24),
        accent_active: Color::rgb(0xA3, 0x39, 0x1C),
        status_success: Color::rgb(0x3D, 0x7A, 0x5E),
        status_warning: Color::rgb(0xD4, 0x52, 0x2E),
        status_danger: Color::rgb(0xC8, 0x3A, 0x2B),
        disabled_bg: Color::rgb(0xE6, 0xE3, 0xDC),
    }
}

/// Mise Warm Charcoal Dark Mode tokens — OLED-friendly layered warm-graphite + smoked glass.
pub const fn mise_dark_tokens() -> ThemeTokens {
    ThemeTokens {
        surface_canvas: Color::rgb(0x11, 0x11, 0x10),
        surface_panel: Color::rgb(0x1C, 0x1B, 0x19),
        surface_control: Color::rgb(0x28, 0x26, 0x23),
        surface_popup: Color::rgb(0x22, 0x21, 0x1F),
        text_primary: Color::rgb(0xF5, 0xF4, 0xF0),
        text_muted: Color::rgb(0x9E, 0x99, 0x91),
        text_title: Color::rgb(0xF5, 0xF4, 0xF0),
        text_on_accent: Color::rgb(0xFF, 0xFF, 0xFF),
        border_normal: Color::rgba(0xFF, 0xFF, 0xFF, 0x16),
        border_focus: Color::rgb(0xEB, 0x6D, 0x48),
        accent_primary: Color::rgb(0xEB, 0x6D, 0x48),
        accent_hover: Color::rgb(0xF2, 0x7F, 0x5D),
        accent_active: Color::rgb(0xD6, 0x5B, 0x37),
        status_success: Color::rgb(0x52, 0xA8, 0x82),
        status_warning: Color::rgb(0xEB, 0x6D, 0x48),
        status_danger: Color::rgb(0xE0, 0x5A, 0x4D),
        disabled_bg: Color::rgb(0x2B, 0x29, 0x26),
    }
}

/// Paired Mise light/dark palette for `ironside_widget::set_custom_theme_palette`.
pub const fn mise_theme_palette() -> ThemePalette {
    ThemePalette::new(mise_light_tokens(), mise_dark_tokens())
}

/// Registers Mise's paired palette into `ironside_widget::theme` and syncs the active `ThemeMode`
/// (`Light`, `Dark`, or `System`) so all built-in widgets share the exact same material tokens.
pub fn sync_mise_theme(appearance: ThemeAppearance) {
    let desired_palette = mise_theme_palette();
    let desired_mode = appearance.to_theme_mode();
    let cur = theme_signal().get();
    if cur.palette != Some(desired_palette) {
        set_custom_theme_palette(desired_palette);
    }
    if cur.mode != desired_mode || cur.custom.is_some() {
        set_theme_mode(desired_mode);
    }
}

/// Semantic material color view projected directly from `ironside_widget::ThemeTokens`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditorialPalette {
    pub canvas: Color,
    pub surface: Color,
    pub surface_muted: Color,
    /// Native macOS-style warm-stone sidebar backdrop distinct from the primary canvas.
    pub surface_sidebar: Color,
    /// Translucent frosted glass surface for floating chrome, pills, and overlays.
    pub surface_glass: Color,
    /// Smoked dark glass surface for legibility over food photography.
    pub surface_glass_dark: Color,
    /// Subtle specular hairline rim for glass surfaces.
    pub glass_border: Color,
    /// Soft translucent terracotta wash for active states and subtle highlights.
    pub accent_tint: Color,
    pub ink_primary: Color,
    pub ink_secondary: Color,
    /// High-contrast white ink over dish photography & dark glass pills.
    pub photo_ink: Color,
    pub photo_ink_muted: Color,
    pub accent_terracotta: Color,
    pub accent_sage: Color,
    pub timer_tray_bg: Color,
    pub timer_tray_fg: Color,
    pub divider: Color,
    pub is_dark: bool,
}

impl EditorialPalette {
    pub const fn from_theme_tokens(tokens: ThemeTokens, is_dark: bool) -> Self {
        let (
            surface_sidebar,
            surface_glass,
            surface_glass_dark,
            glass_border,
            accent_tint,
            timer_tray_bg,
        ) = if is_dark {
            (
                Color::rgb(0x16, 0x15, 0x14),
                Color::rgba(0x28, 0x26, 0x23, 0xCC),
                Color::rgba(0x14, 0x13, 0x12, 0xB8),
                Color::rgba(0xFF, 0xFF, 0xFF, 0x1C),
                Color::rgba(0xEB, 0x6D, 0x48, 0x24),
                Color::rgba(0x22, 0x20, 0x1E, 0xE6),
            )
        } else {
            (
                Color::rgb(0xEC, 0xEA, 0xE4),
                Color::rgba(0xFF, 0xFF, 0xFF, 0xCC),
                Color::rgba(0x18, 0x17, 0x15, 0x9E),
                Color::rgba(0xFF, 0xFF, 0xFF, 0x99),
                Color::rgba(0xD4, 0x52, 0x2E, 0x1A),
                Color::rgba(0x1C, 0x1A, 0x18, 0xE8),
            )
        };
        Self {
            canvas: tokens.surface_canvas,
            surface: tokens.surface_panel,
            surface_muted: tokens.surface_control,
            surface_sidebar,
            surface_glass,
            surface_glass_dark,
            glass_border,
            accent_tint,
            ink_primary: tokens.text_primary,
            ink_secondary: tokens.text_muted,
            photo_ink: Color::rgb(0xFF, 0xFF, 0xFF),
            photo_ink_muted: Color::rgba(0xFF, 0xFF, 0xFF, 0xCC),
            accent_terracotta: tokens.accent_primary,
            accent_sage: tokens.status_success,
            timer_tray_bg,
            timer_tray_fg: tokens.text_on_accent,
            divider: tokens.border_normal,
            is_dark,
        }
    }

    pub const fn for_appearance(appearance: ThemeAppearance) -> Self {
        Self::for_appearance_with_system(appearance, SystemColorScheme::Light)
    }

    pub const fn for_appearance_with_system(
        appearance: ThemeAppearance,
        system: SystemColorScheme,
    ) -> Self {
        let tokens = mise_theme_palette().for_mode(appearance.to_theme_mode(), system);
        Self::from_theme_tokens(tokens, appearance.is_dark(system))
    }

    /// Reads the live reactive `ironside_widget::current_theme_tokens()` so Mise views and
    /// built-in Ironside controls always stay in lockstep across `Light`, `Dark`, and `System`.
    pub fn from_current_theme() -> Self {
        let state = theme_signal().get();
        let tokens = current_theme_tokens();
        let is_dark = match state.mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => matches!(state.system, SystemColorScheme::Dark),
        };
        Self::from_theme_tokens(tokens, is_dark)
    }
}
