use ironside_widget::{SystemColorScheme, current_theme_tokens, set_system_color_scheme};

use super::{
    ControlSize, EditorialPalette, LayoutMetrics, Radius, Space, ThemeAppearance, Typography,
    WindowSizeClass, mise_dark_tokens, mise_light_tokens, sync_mise_theme,
};

fn assert_multiple_of_4(value: f32, name: &str) {
    assert_eq!(
        value % 4.0,
        0.0,
        "token `{name}` ({value}pt) must align to the 4pt baseline grid"
    );
}

#[test]
fn spacing_and_radius_tokens_align_to_4pt_grid() {
    for (name, v) in [
        ("Space::XXS", Space::XXS),
        ("Space::XS", Space::XS),
        ("Space::SM", Space::SM),
        ("Space::MD", Space::MD),
        ("Space::LG", Space::LG),
        ("Space::XL", Space::XL),
        ("Space::XXL", Space::XXL),
        ("Radius::NONE", Radius::NONE),
        ("Radius::XS", Radius::XS),
        ("Radius::SM", Radius::SM),
        ("Radius::MD", Radius::MD),
        ("Radius::LG", Radius::LG),
    ] {
        assert_multiple_of_4(v, name);
    }
}

#[test]
fn typography_line_heights_align_to_4pt_baseline_and_preserve_hierarchy() {
    let scale = [
        Typography::DISPLAY,
        Typography::TITLE_LG,
        Typography::TITLE_MD,
        Typography::TITLE_SM,
        Typography::BODY,
        Typography::CALLOUT,
        Typography::CAPTION,
    ];
    for style in scale {
        assert_multiple_of_4(style.line_height, "Typography.line_height");
        assert!(style.line_height > style.font_size);
        let ratio = style.line_height_ratio();
        assert!(
            (1.1..=1.7).contains(&ratio),
            "Ironside Style::line_height is a multiplier; got {ratio}"
        );
    }
    // Optical tracking invariant: display heading tightens (< 0); small CJK caption stays neutral (0).
    assert!(Typography::DISPLAY.letter_spacing.unwrap_or(0.0) < 0.0);
    assert!(Typography::CAPTION.letter_spacing.is_none());
    for pair in scale.windows(2) {
        assert!(
            pair[0].font_size > pair[1].font_size,
            "type scale must be strictly descending"
        );
    }
}

#[test]
fn interactive_controls_meet_hig_minimum_touch_target() {
    const {
        assert!(ControlSize::TOUCH_MIN_HEIGHT >= 44.0);
        assert!(ControlSize::COOK_ACTION_HEIGHT >= 48.0);
        assert!(ControlSize::INPUT_HEIGHT >= ControlSize::TOUCH_MIN_HEIGHT);
    }
    assert_multiple_of_4(ControlSize::TEXTAREA_HEIGHT, "ControlSize::TEXTAREA_HEIGHT");
    assert_multiple_of_4(ControlSize::TAB_BAR_HEIGHT, "ControlSize::TAB_BAR_HEIGHT");
    assert_multiple_of_4(ControlSize::CHECKBOX_SIZE, "ControlSize::CHECKBOX_SIZE");
    assert_multiple_of_4(
        ControlSize::PRIMARY_CTA_HEIGHT,
        "ControlSize::PRIMARY_CTA_HEIGHT",
    );
}

#[test]
fn window_size_classes_follow_m3_breakpoints_and_derive_metrics() {
    assert_eq!(WindowSizeClass::from_width(390.0), WindowSizeClass::Compact);
    assert_eq!(WindowSizeClass::from_width(599.0), WindowSizeClass::Compact);
    assert_eq!(WindowSizeClass::from_width(600.0), WindowSizeClass::Medium);
    assert_eq!(WindowSizeClass::from_width(768.0), WindowSizeClass::Medium);
    assert_eq!(
        WindowSizeClass::from_width(840.0),
        WindowSizeClass::Expanded
    );
    assert_eq!(
        WindowSizeClass::from_width(1040.0),
        WindowSizeClass::Expanded
    );
    assert_eq!(WindowSizeClass::from_width(1200.0), WindowSizeClass::Large);
    assert_eq!(
        WindowSizeClass::from_width(1600.0),
        WindowSizeClass::ExtraLarge
    );

    let mobile = LayoutMetrics::for_viewport_width(390.0);
    assert!(mobile.is_compact());
    assert_eq!(mobile.page_margin, Space::MD);
    assert_eq!(mobile.feed_columns, 1);
    assert!(!mobile.uses_split_detail);
    assert!(mobile.form_field_width <= 390.0 - 2.0 * Space::MD);

    let desktop = LayoutMetrics::for_viewport_width(1040.0);
    assert!(!desktop.is_compact());
    assert_eq!(desktop.page_margin, Space::LG);
    assert_eq!(desktop.pane_gap, Space::LG);
    assert_eq!(desktop.feed_columns, 2);
    assert!(desktop.uses_split_detail);
    assert_eq!(desktop.form_field_width, ControlSize::FIELD_MAX_WIDTH);
}

#[test]
fn mise_theme_syncs_with_ironside_widget_across_light_dark_and_system() {
    sync_mise_theme(ThemeAppearance::Light);
    assert_eq!(current_theme_tokens(), mise_light_tokens());
    assert!(!EditorialPalette::from_current_theme().is_dark);

    sync_mise_theme(ThemeAppearance::WarmCharcoalDark);
    assert_eq!(current_theme_tokens(), mise_dark_tokens());
    assert!(EditorialPalette::from_current_theme().is_dark);

    set_system_color_scheme(SystemColorScheme::Light);
    sync_mise_theme(ThemeAppearance::System);
    assert_eq!(current_theme_tokens(), mise_light_tokens());

    set_system_color_scheme(SystemColorScheme::Dark);
    assert_eq!(current_theme_tokens(), mise_dark_tokens());
    assert!(EditorialPalette::from_current_theme().is_dark);
}
