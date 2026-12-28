//! Material Design 3 five-tier Window Size Classes and derived responsive layout metrics.

use ironside_core::geometry::Insets;

use super::tokens::{ControlSize, Space};

/// Five-tier responsive width breakpoints (logical points / dp) per Material Design 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WindowSizeClass {
    /// `< 600pt`: portrait phones and narrow split views (4-col grid, 16pt margins).
    Compact,
    /// `600..840pt`: tablets in portrait, foldables, landscape phones (8-col grid, 24pt margins).
    Medium,
    /// `840..1200pt`: tablets in landscape, standard desktop windows (8-col grid, 24pt margins).
    Expanded,
    /// `1200..1600pt`: large desktop monitors (12-col grid, 32pt margins).
    Large,
    /// `>= 1600pt`: ultra-wide displays (12-col grid, centered max-width lock).
    ExtraLarge,
}

impl WindowSizeClass {
    pub const MEDIUM_MIN: f32 = 600.0;
    pub const EXPANDED_MIN: f32 = 840.0;
    pub const LARGE_MIN: f32 = 1200.0;
    pub const EXTRA_LARGE_MIN: f32 = 1600.0;

    pub fn from_width(width: f32) -> Self {
        if width < Self::MEDIUM_MIN {
            Self::Compact
        } else if width < Self::EXPANDED_MIN {
            Self::Medium
        } else if width < Self::LARGE_MIN {
            Self::Expanded
        } else if width < Self::EXTRA_LARGE_MIN {
            Self::Large
        } else {
            Self::ExtraLarge
        }
    }

    pub const fn grid_columns(self) -> usize {
        match self {
            Self::Compact => 4,
            Self::Medium | Self::Expanded => 8,
            Self::Large | Self::ExtraLarge => 12,
        }
    }

    pub const fn feed_columns(self) -> usize {
        match self {
            Self::Compact => 1,
            Self::Medium | Self::Expanded => 2,
            Self::Large | Self::ExtraLarge => 3,
        }
    }
}

/// Concrete spacing and pane geometry derived strictly from `WindowSizeClass` and `Space`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutMetrics {
    pub size_class: WindowSizeClass,
    pub viewport_width: f32,
    pub page_margin: f32,
    pub pane_gap: f32,
    pub section_gap: f32,
    pub card_padding: f32,
    pub card_gap: f32,
    pub uses_split_detail: bool,
    pub feed_columns: usize,
    pub form_field_width: f32,
}

impl LayoutMetrics {
    pub fn for_viewport_width(viewport_width: f32) -> Self {
        let size_class = WindowSizeClass::from_width(viewport_width);
        let (page_margin, pane_gap, section_gap, card_padding) = match size_class {
            WindowSizeClass::Compact => (Space::MD, Space::MD, Space::MD, Space::MD),
            WindowSizeClass::Medium | WindowSizeClass::Expanded => {
                (Space::LG, Space::LG, Space::LG, Space::LG)
            }
            WindowSizeClass::Large | WindowSizeClass::ExtraLarge => {
                (Space::XL, Space::LG, Space::LG, Space::LG)
            }
        };
        let available_inner = (viewport_width - page_margin * 2.0 - card_padding * 2.0).max(240.0);
        let form_field_width = available_inner.min(ControlSize::FIELD_MAX_WIDTH);

        Self {
            size_class,
            viewport_width,
            page_margin,
            pane_gap,
            section_gap,
            card_padding,
            card_gap: Space::MD,
            uses_split_detail: size_class >= WindowSizeClass::Expanded,
            feed_columns: size_class.feed_columns(),
            form_field_width,
        }
    }

    pub const fn is_compact(self) -> bool {
        matches!(self.size_class, WindowSizeClass::Compact)
    }

    pub fn page_insets(self) -> Insets<f32> {
        Insets::all(self.page_margin)
    }

    pub fn card_insets(self) -> Insets<f32> {
        Insets::all(self.card_padding)
    }

    pub fn master_pane_insets(self) -> Insets<f32> {
        Insets::new(0.0, self.pane_gap, 0.0, 0.0)
    }
}
