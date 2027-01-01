//! "菜谱" (Library) feature views (Soft-Glass & Warm Stone Material):
//! - Borderless elevated dish cards with floating smoked-glass metadata & quick-add pills
//! - Responsive 1-col (phone) / 2-3 col photography grid + shared Master-Detail split

mod cards;
mod filters;
#[cfg(test)]
mod tests;

use crate::views::PlatformNative;
use cards::{compact_master_row, editorial_recipe_card};
pub use filters::collection_filter_row;
use filters::filter_chip;
use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_core::text::TextEditor;
use ironside_reactivity::Signal;
use ironside_widget::SearchBar;
use mise_core::{AdScreenContext, NativeAdCard, NativeAdPlacement, NativeAdPolicy, Recipe};
use mise_i18n::I18nContext;
use mise_plugins::UiSlotId;

use crate::adaptive::{card_grid, master_detail_split};
use crate::controls::TapPill;
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};
use crate::views::{detail_view_embedded, native_ad_card, render_ui_slot_panel};

/// Native-backed instant search bar filtering recipes by title, subtitle, ingredients, or tags.
pub fn library_search_bar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    _palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let field_w = (layout.viewport_width - layout.page_margin * 2.0).clamp(220.0, 640.0);
    WidgetNode::component(LibrarySearchBar {
        sig,
        initial: snap.search_query.clone(),
        placeholder: snap.i18n.t("library-search-ph"),
        clear_label: snap.i18n.t("library-search-clear"),
        field_w,
    })
}

struct LibrarySearchBar {
    sig: Signal<MiseUiState>,
    initial: String,
    placeholder: String,
    clear_label: String,
    field_w: f32,
}

impl Component for LibrarySearchBar {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let sig = self.sig;
        let initial = self.initial.clone();
        let editor_sig = ctx.use_state("mise_library_search_ed", move || {
            let mut ed = TextEditor::new();
            ed.text = initial;
            ed.cursor_position = ed.text.len();
            Signal::new(ed)
        });
        WidgetNode::component(
            SearchBar::new(editor_sig)
                .placeholder(self.placeholder.clone())
                .clear_label(self.clear_label.clone())
                .width(self.field_w)
                .height(ControlSize::INPUT_HEIGHT)
                .corner_radius(Radius::PILL)
                .semantic_key(SemanticKey::new("mise/library/search").expect("valid key"))
                .on_change(move |val| sig.update(|st| st.set_search_query(val)))
                .platform_native(),
        )
    }
}

/// Responsive Library feed: 1 column on Compact phones, 2-3 columns on tablets & desktops.
pub fn library_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    library_view_with_filters(sig, snap, palette, layout, true)
}

pub fn library_view_with_filters(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    show_collection_chips: bool,
) -> WidgetNode {
    let mut sections = vec![library_search_bar(sig, snap, palette, layout)];
    if show_collection_chips && !snap.collections.is_empty() {
        sections.push(collection_filter_row(sig, snap, palette));
    }

    library_feed(sig, snap, palette, layout, sections)
}

pub fn library_feed(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    mut sections: Vec<WidgetNode>,
) -> WidgetNode {
    let visible = snap.library_recipes();
    if visible.is_empty() {
        sections.push(empty_library_card(sig, &snap.i18n, palette));
    } else {
        let show_ad = snap.commerce_preview()
            && NativeAdPolicy::should_render_ad(
                snap.entitlement,
                AdScreenContext::Library,
                NativeAdPlacement::RecipeFeed,
            );
        let limit = snap.library_limit;
        let cards: Vec<WidgetNode> = visible
            .iter()
            .take(limit)
            .enumerate()
            .map(|(index, recipe)| {
                let card = editorial_recipe_card(sig, recipe, snap, palette);
                if index + 2 == limit && visible.len() > limit {
                    let key = ironside_core::semantic::SemanticKey::new(format!(
                        "mise/library/more/{limit}"
                    ))
                    .expect("valid pagination key");
                    WidgetNode::container(vec![card]).with_semantic_key(key)
                } else {
                    card
                }
            })
            .collect();
        let gap = if layout.is_compact() {
            Space::MD
        } else {
            layout.pane_gap
        };
        sections.push(card_grid(cards, layout.feed_columns, gap));

        if visible.len() > limit {
            sections.push(filter_chip(
                snap.i18n.t("library-more"),
                false,
                palette,
                move || {
                    sig.update(|st| st.library_limit += MiseUiState::LIBRARY_BATCH);
                },
            ));
        }

        if show_ad {
            let card = mise_runtime::localize_native_ad_card(
                NativeAdCard::sponsored_sample(NativeAdPlacement::RecipeFeed),
                &snap.i18n,
            );
            sections.push(native_ad_card(&card, sig, &snap.i18n, palette));
        }
    }

    if snap.developer_mode_visible() {
        if let Some(plugin_tab) = render_ui_slot_panel(
            UiSlotId::LibrarySidebarTab,
            &snap.library_sidebar_slots,
            sig,
            &snap.i18n,
            palette,
        ) {
            sections.push(plugin_tab);
        }
    }

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Two-pane Master-Detail view shared by Desktop and iPad landscape (`layout.uses_split_detail`).
pub fn library_master_detail_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    library_master_detail_view_with_filters(sig, snap, palette, layout, true)
}

pub fn library_master_detail_view_with_filters(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    show_collection_chips: bool,
) -> WidgetNode {
    let mut master_children = vec![library_search_bar(sig, snap, palette, layout)];
    if show_collection_chips && !snap.collections.is_empty() {
        master_children.push(collection_filter_row(sig, snap, palette));
    }

    let visible = filtered_recipes(snap);
    if visible.is_empty() {
        master_children.push(empty_library_card(sig, &snap.i18n, palette));
    } else {
        for recipe in visible.iter().take(snap.library_limit) {
            let selected = snap.selected_recipe_id == Some(recipe.id);
            master_children.push(compact_master_row(
                sig, recipe, selected, &snap.i18n, palette,
            ));
        }
    }

    if visible.len() > snap.library_limit {
        master_children.push(filter_chip(
            snap.i18n.t("library-more"),
            false,
            palette,
            move || sig.update(|st| st.library_limit += MiseUiState::LIBRARY_BATCH),
        ));
    }

    if snap.developer_mode_visible() {
        if let Some(plugin_tab) = render_ui_slot_panel(
            UiSlotId::LibrarySidebarTab,
            &snap.library_sidebar_slots,
            sig,
            &snap.i18n,
            palette,
        ) {
            master_children.push(plugin_tab);
        }
    }

    let master = WidgetNode::container(master_children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let detail = detail_view_embedded(sig, snap, palette, layout);
    master_detail_split(master, detail, layout, palette)
}

impl MiseUiState {
    pub fn library_recipes(&self) -> Vec<&Recipe> {
        let visible = filtered_recipes(self);
        if !self.layout_metrics().is_compact() || visible.len() <= 1 {
            return visible;
        }
        // Stable O(N) counting sort over the 3-bit boolean key (8 buckets) avoids O(N log N)
        // repeated cover_key/thumbnail_only lookups on large 3,000-recipe libraries.
        let mut buckets: [Vec<&Recipe>; 8] = std::array::from_fn(|_| Vec::new());
        for recipe in visible {
            let no_cover = usize::from(self.cover_key(recipe).is_none());
            let thumb_only = usize::from(self.thumbnail_only(recipe));
            let no_ext = usize::from(recipe.origin.external_source().is_none());
            let key = (no_cover << 2) | (thumb_only << 1) | no_ext;
            buckets[key].push(recipe);
        }
        let total: usize = buckets.iter().map(Vec::len).sum();
        let mut ordered = Vec::with_capacity(total);
        for bucket in buckets {
            ordered.extend(bucket);
        }
        ordered
    }
}

fn contains_case_insensitive(haystack: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    // Fast path: CJK / non-cased queries (e.g. "面") never need per-recipe String allocations.
    if !needle_lower
        .chars()
        .any(|c| c.is_alphabetic() && c.to_uppercase().any(|u| u != c))
    {
        return haystack.contains(needle_lower);
    }
    if haystack.is_ascii() && needle_lower.is_ascii() {
        return haystack
            .as_bytes()
            .windows(needle_lower.len())
            .any(|w| w.eq_ignore_ascii_case(needle_lower.as_bytes()));
    }
    haystack.to_lowercase().contains(needle_lower)
}

fn filtered_recipes(snap: &MiseUiState) -> Vec<&Recipe> {
    let query = snap.search_query.trim().to_lowercase();
    snap.recipes
        .iter()
        .filter(|r| match snap.selected_collection_id {
            Some(cid) => r.collection_ids.contains(&cid),
            None => true,
        })
        .filter(|r| {
            if query.is_empty() {
                return true;
            }
            contains_case_insensitive(&r.title, &query)
                || r.subtitle
                    .as_deref()
                    .is_some_and(|sub| contains_case_insensitive(sub, &query))
                || r.ingredients
                    .iter()
                    .any(|ing| contains_case_insensitive(&ing.name, &query))
                || snap.collections.iter().any(|c| {
                    r.collection_ids.contains(&c.id) && contains_case_insensitive(&c.name, &query)
                })
        })
        .collect()
}

fn empty_library_card(
    sig: Signal<MiseUiState>,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    WidgetNode::container(vec![
        WidgetNode::text(i18n.t("library-empty-title"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("library-empty-desc"))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::chip(
            i18n.t("library-empty-cta"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || sig.update(|st| st.screen = MiseScreen::InboxSync),
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
        padding: Some(Insets::all(Space::LG)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
