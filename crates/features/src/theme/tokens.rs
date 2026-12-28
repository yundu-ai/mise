//! Strict 4pt/8pt spacing scale, 5-tier shape corner radius scale, 7-tier optical typography
//! scale, Apple Fluid Interfaces motion/elevation tokens, and HIG/M3 control size tokens.

use ironside_core::geometry::Insets;
use ironside_core::style::{
    BoxShadow, Color, FontWeight, Style, StyleTransition, TransitionEasing,
};

use super::palette::EditorialPalette;

/// Strict 8pt primary rhythm with 4pt fine increments (intersection of Apple HIG & M3).
pub struct Space;

impl Space {
    pub const XXS: f32 = 4.0;
    pub const XS: f32 = 8.0;
    pub const SM: f32 = 12.0;
    pub const MD: f32 = 16.0;
    pub const LG: f32 = 24.0;
    pub const XL: f32 = 32.0;
    pub const XXL: f32 = 48.0;
}

/// Converged 5-tier corner radius tokens (eliminates ad-hoc 14/18/22 values).
pub struct Radius;

impl Radius {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const PILL: f32 = 999.0;
}

/// Immutable typography token with size-specific optical tracking and 4pt baseline leading.
///
/// `line_height` stores the target baseline-aligned line height in points; [`TypeStyle::line_height_ratio`]
/// converts it to Ironside's unitless `Style::line_height` multiplier (`line_height / font_size`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeStyle {
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: FontWeight,
    pub letter_spacing: Option<f32>,
}

impl TypeStyle {
    /// Unitless line-height multiplier expected by Ironside's `Style::line_height`.
    pub fn line_height_ratio(self) -> f32 {
        self.line_height / self.font_size
    }

    /// Materializes a complete `Style` with the given foreground ink color.
    pub fn with_color(self, color: Color) -> Style {
        Style {
            color: Some(color),
            font_size: Some(self.font_size),
            line_height: Some(self.line_height_ratio()),
            font_weight: Some(self.font_weight),
            letter_spacing: self.letter_spacing,
            ..Style::empty()
        }
    }
}

/// 7-tier optical editorial typography scale (tight negative tracking on display headings,
/// neutral body tracking, positive tracking on small uppercase captions).
pub struct Typography;

impl Typography {
    pub const DISPLAY: TypeStyle = TypeStyle {
        font_size: 30.0,
        line_height: 36.0,
        font_weight: FontWeight::Bold,
        letter_spacing: Some(-0.2),
    };
    pub const TITLE_LG: TypeStyle = TypeStyle {
        font_size: 24.0,
        line_height: 32.0,
        font_weight: FontWeight::Bold,
        letter_spacing: None,
    };
    pub const TITLE_MD: TypeStyle = TypeStyle {
        font_size: 20.0,
        line_height: 28.0,
        font_weight: FontWeight::Bold,
        letter_spacing: None,
    };
    pub const TITLE_SM: TypeStyle = TypeStyle {
        font_size: 17.0,
        line_height: 24.0,
        font_weight: FontWeight::SemiBold,
        letter_spacing: None,
    };
    pub const BODY: TypeStyle = TypeStyle {
        font_size: 15.0,
        line_height: 24.0,
        font_weight: FontWeight::Normal,
        letter_spacing: None,
    };
    pub const CALLOUT: TypeStyle = TypeStyle {
        font_size: 13.0,
        line_height: 20.0,
        font_weight: FontWeight::Normal,
        letter_spacing: None,
    };
    pub const CALLOUT_STRONG: TypeStyle = TypeStyle {
        font_size: 14.0,
        line_height: 20.0,
        font_weight: FontWeight::SemiBold,
        letter_spacing: None,
    };
    pub const CAPTION: TypeStyle = TypeStyle {
        font_size: 11.0,
        line_height: 16.0,
        font_weight: FontWeight::Medium,
        letter_spacing: Some(0.1),
    };
}

/// Apple Fluid Interfaces motion & spring tokens (interruptible, critically damped by default).
pub struct Motion;

impl Motion {
    /// Immediate pointer-down press feedback (100ms ease-out, paired with `scale(0.97)`).
    pub const PRESS_FEEDBACK: StyleTransition =
        StyleTransition::new(100, TransitionEasing::EaseOut);
    /// Critically damped default UI spring (`damping ratio ~1.0`, zero distracting overshoot).
    pub const SPRING_DEFAULT: StyleTransition = StyleTransition::new(
        350,
        TransitionEasing::Spring {
            stiffness: 320.0,
            damping: 36.0,
        },
    );
    /// Slightly under-damped spring (`damping ratio ~0.8`) reserved for momentum-driven sheets/flicks.
    pub const SPRING_MOMENTUM: StyleTransition = StyleTransition::new(
        350,
        TransitionEasing::Spring {
            stiffness: 320.0,
            damping: 28.0,
        },
    );
    /// Non-vestibular cross-fade fallback for `prefers-reduced-motion`.
    pub const REDUCED_FADE: StyleTransition = StyleTransition::new(180, TransitionEasing::EaseOut);
    /// Tactile scale factor applied immediately on pointer-down.
    pub const PRESS_SCALE: f32 = 0.97;
    /// Subtle opacity attenuation on press.
    pub const PRESS_OPACITY: f32 = 0.92;
}

/// Material depth & warm ambient shadow tokens differentiating cards from floating chrome.
pub struct Elevation;

impl Elevation {
    pub const fn card(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 2.0,
                blur_radius: 10.0,
                spread_radius: 0.0,
                color: Color::rgba(0x00, 0x00, 0x00, 0x42),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 2.0,
                blur_radius: 8.0,
                spread_radius: 0.0,
                color: Color::rgba(0x23, 0x1F, 0x1B, 0x0F),
            }
        }
    }

    pub const fn card_hover(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 4.0,
                blur_radius: 16.0,
                spread_radius: 0.0,
                color: Color::rgba(0x00, 0x00, 0x00, 0x5C),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 4.0,
                blur_radius: 14.0,
                spread_radius: 0.0,
                color: Color::rgba(0x23, 0x1F, 0x1B, 0x18),
            }
        }
    }

    pub const fn floating_tray(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 8.0,
                blur_radius: 24.0,
                spread_radius: 0.0,
                color: Color::rgba(0x00, 0x00, 0x00, 0x70),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 8.0,
                blur_radius: 24.0,
                spread_radius: 0.0,
                color: Color::rgba(0x23, 0x1F, 0x1B, 0x26),
            }
        }
    }
}

/// Interactive hit-target and structural dimension tokens.
pub struct ControlSize;

impl ControlSize {
    /// Apple HIG minimum touch target height across iOS / touchscreens.
    pub const TOUCH_MIN_HEIGHT: f32 = 44.0;
    /// Enlarged primary cooking action height (covers M3 48dp target for kitchen ergonomics).
    pub const COOK_ACTION_HEIGHT: f32 = 48.0;
    /// Standard pill button padding (12pt vertical + 20pt line height = 44pt hit target).
    pub const PILL_PADDING: Insets<f32> = Insets {
        top: Space::SM,
        right: Space::MD,
        bottom: Space::SM,
        left: Space::MD,
    };
    /// Single-line `.native()` text input height.
    pub const INPUT_HEIGHT: f32 = 44.0;
    /// Multi-line `.native()` editorial notes textarea height (4pt aligned).
    pub const TEXTAREA_HEIGHT: f32 = 104.0;
    /// Standard `.native()` date picker width.
    pub const DATE_PICKER_WIDTH: f32 = 160.0;
    /// Comfortable maximum form field width on wide viewports.
    pub const FIELD_MAX_WIDTH: f32 = 480.0;
    /// Maximum trailing control width inside a horizontal `FormRow` so leading labels never wrap.
    pub const FORM_ROW_CONTROL_MAX_WIDTH: f32 = 320.0;
    /// Maximum centered content width on desktop / ultra-wide displays.
    pub const CONTENT_MAX_WIDTH: f32 = 1120.0;
    /// Optimal single-column reading measure (60-75 chars) for detail & editor screens.
    pub const READING_MAX_WIDTH: f32 = 720.0;
    /// Hairline section divider thickness.
    pub const DIVIDER_THICKNESS: f32 = 1.0;
    /// Fixed native-style bottom tab bar height (excluding home indicator safe area).
    pub const TAB_BAR_HEIGHT: f32 = 58.0;
    /// Featured hero dish photography height on compact phones.
    pub const HERO_IMAGE_HEIGHT: f32 = 216.0;
    /// Editorial recipe card cover image height.
    pub const CARD_IMAGE_HEIGHT: f32 = 188.0;
    /// Compact row dish thumbnail square dimension.
    pub const THUMB_SIZE: f32 = 56.0;
    /// Circular checklist indicator diameter.
    pub const CHECKBOX_SIZE: f32 = 22.0;
    /// Full-width primary bottom CTA button height.
    pub const PRIMARY_CTA_HEIGHT: f32 = 50.0;
    /// Desktop persistent left sidebar width (4pt aligned).
    pub const SIDEBAR_WIDTH: f32 = 228.0;
    /// Interactive sidebar navigation item height (meets Apple HIG >= 44pt).
    pub const SIDEBAR_ITEM_HEIGHT: f32 = 44.0;
    /// Left master list width in Desktop & iPad landscape Master-Detail split panes.
    pub const MASTER_PANE_WIDTH: f32 = 340.0;
    /// Supporting ingredients column width on wide standalone RecipeDetail screens.
    pub const DETAIL_SUPPORT_PANE_WIDTH: f32 = 300.0;
    /// Compact editorial recipe card cover image height inside 2-3 column grids.
    pub const GRID_CARD_IMAGE_HEIGHT: f32 = 160.0;
}
