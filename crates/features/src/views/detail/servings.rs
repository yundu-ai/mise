use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_i18n::I18nContext;

use crate::controls::{TapBox, card_border};
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, Radius, Space, Typography};

pub(super) fn compact_servings_stepper(
    sig: Signal<MiseUiState>,
    servings: f64,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let minus = stepper_btn(i18n.t("servings-decrease"), "−", palette, move || {
        sig.update(|st| st.detail_servings = (st.detail_servings - 1.0).max(0.5));
    });
    let plus = stepper_btn(i18n.t("servings-increase"), "＋", palette, move || {
        sig.update(|st| st.detail_servings = (st.detail_servings + 1.0).min(48.0));
    });
    let mut args = mise_i18n::FluentArgs::new();
    args.set("count", servings);
    let value = WidgetNode::text(i18n.t_args("servings-count", &args))
        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary));

    WidgetNode::container(vec![minus, value, plus]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        corner_radius: Some(Radius::PILL),
        padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
        ..Style::empty()
    })
}

fn stepper_btn(
    accessible: String,
    label: &str,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    let label = label.to_string();
    TapBox::labeled(
        accessible,
        move || {
            WidgetNode::text(label.clone())
                .with_style(Typography::TITLE_SM.with_color(palette.ink_primary))
        },
        Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            background_color: Some(palette.surface_muted),
            corner_radius: Some(Radius::PILL),
            width: Some(ControlSize::TOUCH_MIN_HEIGHT),
            height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            ..Style::empty()
        },
        on_tap,
    )
}
