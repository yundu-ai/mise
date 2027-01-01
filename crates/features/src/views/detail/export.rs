//! Offline export of the saved recipe, independent of the serving preview.
use super::*;
use mise_runtime::RecipeExport;

pub(super) fn section(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    id: mise_core::RecipeId,
) -> WidgetNode {
    let mut children = vec![
        WidgetNode::text(snap.i18n.t("recipe-export-title"))
            .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary)),
    ];
    for (key, format) in [
        ("recipe-export-bundle", RecipeExport::Bundle),
        ("recipe-export-markdown", RecipeExport::Markdown),
        ("recipe-export-contract", RecipeExport::Contract),
    ] {
        children.push(TapPill::outlined(
            snap.i18n.t(key),
            palette.surface,
            palette.ink_primary,
            palette.divider,
            move || sig.update(|s| s.export_recipe(id, format)),
        ));
    }
    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..Default::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
