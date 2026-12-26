//! Unified Mise Design System tokens (Apple HIG primary language + Material Design 3
//! adaptive breakpoints & canonical layout metrics).
//!
//! Single source of truth mirrored by repository root `DESIGN.md`.

mod layout;
mod palette;
mod tokens;

#[cfg(test)]
mod tests;

pub use layout::{LayoutMetrics, WindowSizeClass};
pub use palette::{
    EditorialPalette, ThemeAppearance, mise_dark_tokens, mise_light_tokens, mise_theme_palette,
    sync_mise_theme,
};
pub use tokens::{ControlSize, Elevation, Motion, Radius, Space, TypeStyle, Typography};
