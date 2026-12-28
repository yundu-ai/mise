//! Warm editorial magazine color palette backed by `ironside_widget::theme` (`ThemePalette`,
//! `ThemeTokens`, `ThemeMode::{Light, Dark, System}`, and reactive `THEME_SIGNAL`).
//! Values stay strictly aligned with `assets/logo/README.md` and `docs/designs/DESIGN.md`.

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

/// Mise Light Mode tokens — crisp modern warm kitchen palette (60/30/10 hierarchy).
pub const fn mise_light_tokens() -> ThemeTokens {
    ThemeTokens {
        surface_canvas: Color::rgb(0xF7, 0xF5, 0xF0),
        surface_panel: Color::rgb(0xFF, 0xFF, 0xFF),
        surface_control: Color::rgb(0xEF, 0xEC, 0xE6),
        surface_popup: Color::rgb(0xFF, 0xFF, 0xFF),
        text_primary: Color::rgb(0x1C, 0x19, 0x17),
        text_muted: Color::rgb(0x6E, 0x68, 0x60),
        text_title: Color::rgb(0x1C, 0x19, 0x17),
        text_on_accent: Color::rgb(0xFF, 0xFF, 0xFF),
        border_normal: Color::rgb(0xE8, 0xE3, 0xDA),
        border_focus: Color::rgb(0xD9, 0x4E, 0x28),
        accent_primary: Color::rgb(0xD9, 0x4E, 0x28),
        accent_hover: Color::rgb(0xC2, 0x41, 0x1E),
        accent_active: Color::rgb(0xA8, 0x35, 0x16),
        status_success: Color::rgb(0x2F, 0x7D, 0x5B),
        status_warning: Color::rgb(0xD9, 0x4E, 0x28),
        status_danger: Color::rgb(0xC8, 0x3A, 0x2B),
        disabled_bg: Color::rgb(0xE8, 0xE3, 0xDA),
    }
}

/// Mise Warm Charcoal Dark Mode tokens — OLED-friendly layered charcoal surfaces.
pub const fn mise_dark_tokens() -> ThemeTokens {
    ThemeTokens {
        surface_canvas: Color::rgb(0x14, 0x13, 0x12),
        surface_panel: Color::rgb(0x1F, 0x1D, 0x1B),
        surface_control: Color::rgb(0x2B, 0x28, 0x25),
        surface_popup: Color::rgb(0x24, 0x22, 0x1F),
        text_primary: Color::rgb(0xF5, 0xF3, 0xEF),
        text_muted: Color::rgb(0xA3, 0x9C, 0x93),
        text_title: Color::rgb(0xF5, 0xF3, 0xEF),
        text_on_accent: Color::rgb(0xFF, 0xFF, 0xFF),
        border_normal: Color::rgb(0x32, 0x2E, 0x2A),
        border_focus: Color::rgb(0xEE, 0x6C, 0x45),
        accent_primary: Color::rgb(0xEE, 0x6C, 0x45),
        accent_hover: Color::rgb(0xF5, 0x7E, 0x5A),
        accent_active: Color::rgb(0xD8, 0x59, 0x34),
        status_success: Color::rgb(0x52, 0xA8, 0x82),
        status_warning: Color::rgb(0xEE, 0x6C, 0x45),
        status_danger: Color::rgb(0xE0, 0x5A, 0x4D),
        disabled_bg: Color::rgb(0x32, 0x2E, 0x2A),
    }
}

/// Paired Mise light/dark palette for `ironside_widget::set_custom_theme_palette`.
pub const fn mise_theme_palette() -> ThemePalette {
    ThemePalette::new(mise_light_tokens(), mise_dark_tokens())
}

/// Registers Mise's paired palette into `ironside_widget::theme` and syncs the active `ThemeMode`
/// (`Light`, `Dark`, or `System`) so all built-in widgets share the exact same editorial colors.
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

/// Semantic editorial color view projected directly from `ironside_widget::ThemeTokens`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditorialPalette {
    pub canvas: Color,
    pub surface: Color,
    pub surface_muted: Color,
    pub ink_primary: Color,
    pub ink_secondary: Color,
    pub accent_terracotta: Color,
    pub accent_sage: Color,
    pub timer_tray_bg: Color,
    pub timer_tray_fg: Color,
    pub divider: Color,
    pub is_dark: bool,
}

impl EditorialPalette {
    pub const fn from_theme_tokens(tokens: ThemeTokens, is_dark: bool) -> Self {
        let timer_tray_bg = if is_dark {
            Color::rgb(0x36, 0x2D, 0x26)
        } else {
            Color::rgb(0x2B, 0x25, 0x20)
        };
        Self {
            canvas: tokens.surface_canvas,
            surface: tokens.surface_panel,
            surface_muted: tokens.surface_control,
            ink_primary: tokens.text_primary,
            ink_secondary: tokens.text_muted,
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
