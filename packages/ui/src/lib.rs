//! Domain-agnostic reusable UI controls built on Ironside for mobile and desktop applications.
//!
//! Every control is theme-aware (via [`ironside_widget::current_theme_tokens`]), exposes
//! semantic roles for accessibility and agent automation, and avoids any dependency on `mise-core`,
//! `winit`, or web runtimes.

pub mod calendar;
pub mod cards;
pub mod charts;
pub mod feedback;
pub mod inputs;
pub mod navigation;
pub mod overlays;
pub mod pickers;
pub mod showcase;
pub mod surfaces;
pub mod theme;
pub mod vector;

// Existing exports (inputs / overlays / surfaces / charts) preserved without breaking names.
pub use charts::{
    BarColors, BubbleItem, BubblePack, BubblePackChart, BubblePlacement, CircularGauge, DotColors,
    DotMeter, DotState, GaugeRing, GaugeStyle, GaugeVariant, HierarchyBubbleItem, MiniBarChart,
    PackedCircle, hit_test, pack_bubbles, pack_circles,
};
pub use inputs::{
    AmountStepper, ArcDial, CalendarCell, DialTick, MonthCalendar, OptionTiles, SegmentStyle,
    SegmentedPills, TileOption, Weekday, YearMonthDay, add_days, calendar_after_key, days_in_month,
    is_leap_year, month_grid, month_name, segment_after_key, shift_month, snap, step_value,
    tile_after_key, weekday_of,
};
pub use overlays::{
    ActionFan, CheckStep, DockItem, FanAction, FloatingDock, PageDirection, PageEntry, PagedArrows,
    ScanFrame, StepState, VerificationSheet, completed, corner_paths, next_index, progress_label,
    scan_band_top, stagger_ease, stagger_offset,
};
pub use surfaces::{
    AURORA_PALETTE, CardAction, ExpandableStack, GenerationCard, GenerationPhase,
    PLATE_PLACEHOLDERS, PlateGrid, PlateItem, ReceiptCard, SpiralBinder, StackItem, TILE_CELL,
    TILE_GAP, TileGrid, TileSize, WidgetTile, aurora_stops, aurora_vector, placeholder_color,
    ring_positions, star_field, toggled, wrap_phase,
};

// Added exports (conflicting root names aliased cleanly; original names remain inside each module).
pub use calendar::{CalendarEventBadge, NotebookCalendar, NotebookDay, week_row_for_day};
pub use cards::{
    AURORA_STOPS, CatalogItemCard, DateStepperWidget, ExtractedField, ExtractedLineItem,
    FilterPillBar, GenerationRevealCard, HabitHeatmapWidget, LedgerRow, MicroWidgetCard,
    QuantityStepper, QuickLedgerWidget, RevealPhase, RolodexCardDeck, RolodexEntry,
    ScanExtractCard, ScanMode, StickyNoteWidget, TimelineBlock, TimelineStripWidget,
    TrackerBarWidget, build_aurora_vector, build_dissolve_vector, build_ring_vector,
    rolodex_key_next, rolodex_step,
};
pub use feedback::{
    CheckStatus, VerificationCheck, VerificationSheet as ProgressiveVerificationSheet,
    check_badge_vector, is_all_settled, is_all_verified, progress_summary,
};
pub use navigation::{
    CutoutItem, CutoutItemGrid, DockItem as CapsuleDockItem, FloatingCapsuleDock, QuickAction,
    QuickActionFan,
};
pub use pickers::{
    AmountStepper as StageAmountStepper, ArcDialPicker, CalendarDayMark, CalendarDayStrip,
    DayEntry, StagePicker, StageVariant, value_from_arc_ratio,
};
pub use showcase::{PopupBookCarousel, PopupScene};
pub use theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, mix_color, pad_all, pad_xy,
    soft_shadow, solid_border, with_alpha,
};
