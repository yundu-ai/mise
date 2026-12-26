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

/// Mise Light Mode tokens mapped to `ironside_core::theme::ThemeTokens`.
pub const fn mise_light_tokens() -> ThemeTokens {
    ThemeTokens {
        surface_canvas: Color::rgb(0xF8, 0xF4, 0xEC),
        surface_panel: Color::rgb(0xFF, 0xFD, 0xF8),
        surface_control: Color::rgb(0xEF, 0xE8, 0xDC),
        surface_popup: Color::rgb(0xFF, 0xFD, 0xF8),
        text_primary: Color::rgb(0x23, 0x1F, 0x1B),
        text_muted: Color::rgb(0x6D, 0x62, 0x57),
        text_title: Color::rgb(0x23, 0x1F, 0x1B),
        text_on_accent: Color::rgb(0xFA, 0xF5, 0xEC),
        border_normal: Color::rgb(0xE2, 0xD8, 0xC8),
        border_focus: Color::rgb(0xC2, 0x59, 0x38),
        accent_primary: Color::rgb(0xC2, 0x59, 0x38),
        accent_hover: Color::rgb(0xAD, 0x4C, 0x2E),
        accent_active: Color::rgb(0x96, 0x40, 0x25),
        status_success: Color::rgb(0x4F, 0x6D, 0x5A),
        status_warning: Color::rgb(0xC2, 0x59, 0x38),
        status_danger: Color::rgb(0xB8, 0x3B, 0x2E),
        disabled_bg: Color::rgb(0xE2, 0xD8, 0xC8),
    }
}

/// Mise Warm Charcoal Dark Mode tokens mapped to `ironside_core::theme::ThemeTokens`.
pub const fn mise_dark_tokens() -> ThemeTokens {
    ThemeTokens {
        surface_canvas: Color::rgb(0x1B, 0x19, 0x17),
        surface_panel: Color::rgb(0x25, 0x22, 0x1F),
        surface_control: Color::rgb(0x31, 0x2C, 0x28),
        surface_popup: Color::rgb(0x25, 0x22, 0x1F),
        text_primary: Color::rgb(0xF4, 0xEE, 0xE4),
        text_muted: Color::rgb(0xB4, 0xA8, 0x9B),
        text_title: Color::rgb(0xF4, 0xEE, 0xE4),
        text_on_accent: Color::rgb(0xFA, 0xF5, 0xEC),
        border_normal: Color::rgb(0x3C, 0x36, 0x30),
        border_focus: Color::rgb(0xDF, 0x76, 0x55),
        accent_primary: Color::rgb(0xDF, 0x76, 0x55),
        accent_hover: Color::rgb(0xE8, 0x89, 0x6B),
        accent_active: Color::rgb(0xC8, 0x62, 0x43),
        status_success: Color::rgb(0x7B, 0x9E, 0x87),
        status_warning: Color::rgb(0xDF, 0x76, 0x55),
        status_danger: Color::rgb(0xD9, 0x5F, 0x52),
        disabled_bg: Color::rgb(0x3C, 0x36, 0x30),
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
