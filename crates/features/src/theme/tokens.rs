//! Strict 4pt/8pt spacing scale, 6-tier shape corner radius scale, 7-tier optical typography
//! scale, Apple Fluid Interfaces motion/elevation tokens, soft-glass materials, and HIG/M3 sizes.

use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, BoxShadow, Color, FontWeight, LinearGradient, Style, StyleTransition,
    TransitionEasing,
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

/// Converged 6-tier corner radius tokens (strict 4pt rhythm).
pub struct Radius;

impl Radius {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
    pub const PILL: f32 = 999.0;
}

/// Immutable typography token with size-specific optical tracking and 4pt baseline leading.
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
            font_size: Some(
                ironside_widget::current_accessibility_preferences()
                    .scale_font_size(self.font_size, None),
            ),
            line_height: Some(self.line_height_ratio()),
            font_weight: Some(self.font_weight),
            letter_spacing: self.letter_spacing,
            ..Style::empty()
        }
    }
}

/// 7-tier optical typography scale tuned for high-contrast editorial hierarchy & CJK legibility.
pub struct Typography;

impl Typography {
    pub const DISPLAY: TypeStyle = TypeStyle {
        font_size: 32.0,
        line_height: 36.0,
        font_weight: FontWeight::Bold,
        letter_spacing: Some(-0.4),
    };
    pub const TITLE_LG: TypeStyle = TypeStyle {
        font_size: 24.0,
        line_height: 32.0,
        font_weight: FontWeight::Bold,
        letter_spacing: Some(-0.2),
    };
    pub const TITLE_MD: TypeStyle = TypeStyle {
        font_size: 20.0,
        line_height: 28.0,
        font_weight: FontWeight::Bold,
        letter_spacing: None,
    };
    pub const TITLE_SM: TypeStyle = TypeStyle {
        font_size: 16.0,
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
        font_size: 13.0,
        line_height: 20.0,
        font_weight: FontWeight::SemiBold,
        letter_spacing: None,
    };
    pub const CAPTION: TypeStyle = TypeStyle {
        font_size: 11.0,
        line_height: 16.0,
        font_weight: FontWeight::Medium,
        letter_spacing: None,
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
    pub const PRESS_OPACITY: f32 = 0.90;
}

/// Soft-glass materials, specular inset highlights, and photographic scrim gradients.
pub struct Material;

impl Material {
    pub const BLUR_GLASS: f32 = 18.0;
    pub const BLUR_CHROME: f32 = 24.0;

    /// Subtle specular top-edge highlight simulating light catching frosted glass.
    pub const fn glass_highlight(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 1.0,
                blur_radius: 0.0,
                spread_radius: 0.0,
                color: Color::rgba(0xFF, 0xFF, 0xFF, 0x16),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 1.0,
                blur_radius: 0.0,
                spread_radius: 0.0,
                color: Color::rgba(0xFF, 0xFF, 0xFF, 0xB8),
            }
        }
    }

    /// Hairline rim for floating glass capsules and chrome bars.
    pub const fn glass_border(palette: EditorialPalette) -> Border {
        Border {
            width: ControlSize::DIVIDER_THICKNESS,
            color: palette.glass_border,
            style: BorderStyle::Solid,
        }
    }

    /// Bottom-weighted photographic scrim (`transparent -> warm dark charcoal`) so white
    /// headlines and metadata sit crisply directly on dish photography.
    pub const fn photo_bottom_scrim() -> LinearGradient {
        LinearGradient {
            angle_deg: 180.0,
            start: Color::rgba(0x14, 0x12, 0x10, 0x00),
            end: Color::rgba(0x14, 0x12, 0x10, 0xC8),
        }
    }

    /// Soft ambient brand wash for Pro paywall & onboarding showcase headers.
    pub const fn pro_hero_gradient(palette: EditorialPalette) -> LinearGradient {
        if palette.is_dark {
            LinearGradient {
                angle_deg: 135.0,
                start: Color::rgb(0x2E, 0x1F, 0x1A),
                end: Color::rgb(0x1B, 0x1A, 0x18),
            }
        } else {
            LinearGradient {
                angle_deg: 135.0,
                start: Color::rgb(0xFA, 0xE8, 0xDF),
                end: Color::rgb(0xF6, 0xF3, 0xEC),
            }
        }
    }
}

/// Material depth & refined warm-stone ambient shadow tokens differentiating cards from floating chrome.
pub struct Elevation;

impl Elevation {
    pub const fn card(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 4.0,
                blur_radius: 16.0,
                spread_radius: 0.0,
                color: Color::rgba(0x00, 0x00, 0x00, 0x4A),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 4.0,
                blur_radius: 16.0,
                spread_radius: 0.0,
                color: Color::rgba(0x18, 0x17, 0x15, 0x0D),
            }
        }
    }

    pub const fn card_hover(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 8.0,
                blur_radius: 24.0,
                spread_radius: 0.0,
                color: Color::rgba(0x00, 0x00, 0x00, 0x62),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 8.0,
                blur_radius: 24.0,
                spread_radius: 0.0,
                color: Color::rgba(0x18, 0x17, 0x15, 0x16),
            }
        }
    }

    pub const fn accent_cta(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 6.0,
                blur_radius: 18.0,
                spread_radius: 0.0,
                color: Color::rgba(0xEB, 0x6D, 0x48, 0x38),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 6.0,
                blur_radius: 18.0,
                spread_radius: 0.0,
                color: Color::rgba(0xD4, 0x52, 0x2E, 0x33),
            }
        }
    }

    pub const fn floating_tray(palette: EditorialPalette) -> BoxShadow {
        if palette.is_dark {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 10.0,
                blur_radius: 28.0,
                spread_radius: 0.0,
                color: Color::rgba(0x00, 0x00, 0x00, 0x7A),
            }
        } else {
            BoxShadow {
                offset_x: 0.0,
                offset_y: 10.0,
                blur_radius: 28.0,
                spread_radius: 0.0,
                color: Color::rgba(0x18, 0x17, 0x15, 0x22),
            }
        }
    }
}

/// Interactive hit-target and structural dimension tokens.
pub struct ControlSize;

impl ControlSize {
    pub const PAIRING_CODE_SIZE: f32 = 248.0;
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
    /// Fixed floating bottom tab bar height (4pt aligned, excluding home indicator safe area).
    pub const TAB_BAR_HEIGHT: f32 = 60.0;
    /// Featured hero dish photography height on compact phones.
    pub const HERO_IMAGE_HEIGHT: f32 = 240.0;
    /// Editorial recipe card cover image height.
    pub const CARD_IMAGE_HEIGHT: f32 = 200.0;
    /// Compact row dish thumbnail square dimension.
    pub const THUMB_SIZE: f32 = 56.0;
    /// Circular checklist indicator diameter (4pt aligned).
    pub const CHECKBOX_SIZE: f32 = 24.0;
    /// Full-width primary bottom CTA button height (4pt aligned).
    pub const PRIMARY_CTA_HEIGHT: f32 = 48.0;
    /// Desktop persistent left sidebar width (4pt aligned).
    pub const SIDEBAR_WIDTH: f32 = 232.0;
    /// Interactive sidebar navigation item height (meets Apple HIG >= 44pt).
    pub const SIDEBAR_ITEM_HEIGHT: f32 = 44.0;
    /// Left master list width in Desktop & iPad landscape Master-Detail split panes.
    pub const MASTER_PANE_WIDTH: f32 = 340.0;
    /// Supporting ingredients column width on wide standalone RecipeDetail screens.
    pub const DETAIL_SUPPORT_PANE_WIDTH: f32 = 300.0;
    /// Compact editorial recipe card cover image height inside 2-3 column grids.
    pub const GRID_CARD_IMAGE_HEIGHT: f32 = 168.0;
}
