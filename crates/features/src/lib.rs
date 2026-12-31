//! Shared cross-platform business UI features, Design Tokens, adaptive layouts, and media assets.
//!
//! Pure Ironside declarative UI with zero OS windowing (`winit`), zero mobile FFI symbols,
//! and zero direct SQLite bypassing — every business mutation routes through [`mise_runtime::MiseRuntime`].

pub mod adaptive;
pub mod brand;
pub mod controls;
pub mod demo;
pub mod icons;
pub mod media;
pub mod state;
#[cfg(test)]
mod tests;
pub mod theme;
#[cfg(test)]
mod v1_tests;
pub mod views;

pub use adaptive::{card_grid, master_detail_split};
pub use brand::{mise_brand_lockup, mise_brand_symbol};
pub use controls::{
    PrimaryCta, SegmentStyle, SegmentedPills, TapBox, TapPill, card_border, hairline_bottom,
    hairline_right, hairline_top, icon_circle_button, photo_glass_badge, segment_after_key,
};
pub use icons::{MiseIcon, mise_icon_node};
pub use media::{
    DecodedDishTexture, IMG_BEEF_RADISH, IMG_GINGER_NOODLES, IMG_MISO_SALMON, IMG_STEAMED_EGG,
    build_builtin_bitmap_registry, cover_image_for_recipe, decode_builtin_dish_textures,
};
pub use state::{EditRecipeForm, MiseScreen, MiseUiState};
pub use theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Material, Motion, Radius, Space,
    ThemeAppearance, TypeStyle, Typography, WindowSizeClass, mise_theme_palette, sync_mise_theme,
};
