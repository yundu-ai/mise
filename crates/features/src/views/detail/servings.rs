use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_i18n::I18nContext;
use mise_ui::QuantityStepper;

use crate::controls::card_border;
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Radius, Space, Typography};

pub(super) fn compact_servings_stepper(
    sig: Signal<MiseUiState>,
    servings: f64,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut args = mise_i18n::FluentArgs::new();
    args.set("count", servings);
    let value = WidgetNode::text(i18n.t_args("servings-count", &args))
        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary));

    let count_sig = Signal::new((servings.round() as u32).clamp(1, 48));
    let stepper = WidgetNode::component(
        QuantityStepper::new(count_sig)
            .min(1)
            .max(48)
            .locale(i18n)
            .accent(palette.accent_terracotta)
            .text_color(palette.ink_primary)
            .increment_label(i18n.t("servings-increase"))
            .decrement_label(i18n.t("servings-decrease"))
            .on_change(move |next| {
                sig.update(|st| st.detail_servings = (next.max(1)) as f64);
            })
            .semantic_key(SemanticKey::new("mise/detail/servings_stepper").expect("valid key")),
    );

    WidgetNode::container(vec![value, stepper]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        corner_radius: Some(Radius::PILL),
        padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::SM)),
        ..Style::empty()
    })
}
