//! [`CutoutItemGrid`]: filterable multi-column grid of cutout-style circular visual items.

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Transform;
use ironside_core::semantic::{
    SemanticKey, SemanticRole, StrokeLineCap, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FlexWrap, FontWeight, GridLayout,
    GridTrack, LayoutMode, Position, StackAlign, StackLayout, StateStyle, Style,
};
use ironside_core::text::TextAlign;
use ironside_reactivity::Signal;

use super::{ActionButton, centered_flex, child_key};
use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, mix_color, pad_all, pad_xy,
    soft_shadow, with_alpha,
};

/// Default category chip label matching all items.
pub const ALL_CATEGORY: &str = "All";
/// Plate visual diameter (pt).
const PLATE_SIZE: f32 = 88.0;

/// Single item card displayed in a [`CutoutItemGrid`].
#[derive(Debug, Clone, PartialEq)]
pub struct CutoutItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub category: String,
    pub badge: Option<String>,
    pub accent: Option<Color>,
    pub glyph: String,
}

impl CutoutItem {
    /// Creates a new grid item without an optional badge or accent override.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        category: impl Into<String>,
        glyph: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            category: category.into(),
            badge: None,
            accent: None,
            glyph: glyph.into(),
        }
    }

    /// Sets an optional corner badge label (e.g. `"×4"` or `"New"`).
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Overrides the tint color used for this item's circular plate graphic.
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
}

/// Top category pill strip paired with a multi-column grid of circular cutout visual cards.
pub struct CutoutItemGrid {
    items: Vec<CutoutItem>,
    selected_category: Signal<String>,
    categories: Option<Vec<String>>,
    columns: usize,
    on_select: Option<Rc<dyn Fn(String)>>,
    semantic_key: Option<SemanticKey>,
}

impl CutoutItemGrid {
    /// Creates a 3-column grid bound to `selected_category`.
    pub fn new(items: Vec<CutoutItem>, selected_category: Signal<String>) -> Self {
        Self {
            items,
            selected_category,
            categories: None,
            columns: 3,
            on_select: None,
            semantic_key: None,
        }
    }

    /// Overrides the category pill labels (defaults to `"All"` plus unique item categories).
    pub fn categories(mut self, categories: Vec<String>) -> Self {
        self.categories = Some(categories);
        self
    }

    /// Sets the column count (clamped to at least `1`; default `3`).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Callback invoked with the tapped item's `id`.
    pub fn on_select(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Attaches a base semantic key for the grid and its interactive children.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Returns the category pills to display, auto-including `"All"` when not customized.
    pub fn resolved_categories(&self) -> Vec<String> {
        if let Some(custom) = &self.categories {
            return custom.clone();
        }
        let mut out = vec![ALL_CATEGORY.to_owned()];
        for item in &self.items {
            if !item.category.is_empty() && !out.iter().any(|c| c == &item.category) {
                out.push(item.category.clone());
            }
        }
        out
    }

    /// Returns items matching the active category (all items when `"All"` or empty).
    pub fn filtered_items(&self) -> Vec<&CutoutItem> {
        let active = self.selected_category.get();
        if active.is_empty() || active == ALL_CATEGORY {
            return self.items.iter().collect();
        }
        self.items
            .iter()
            .filter(|item| item.category == active)
            .collect()
    }

    /// Builds the soft-edged organic plate/badge vector graphic behind an item glyph.
    pub fn build_plate_vector(
        item: &CutoutItem,
        accent: Color,
        surface: Color,
        border: Color,
    ) -> VectorGraphicData {
        let outer = mix_color(surface, accent, 0.14);
        let rim = mix_color(border, accent, 0.25);
        let inner = mix_color(surface, Color::white(), 0.35);
        let halo = with_alpha(accent, 42);
        let highlight = with_alpha(Color::white(), 120);
        let blob_path =
            "M 50 7 C 75 5 94 24 93 50 C 92 75 74 94 49 93 C 23 92 6 73 7 49 C 8 24 26 9 50 7 Z";
        let arc_path = "M 27 31 A 28 28 0 0 1 67 24";

        VectorGraphicData {
            title: item.title.clone(),
            description: Some(format!("{} cutout plate", item.title)),
            view_box: [0.0, 0.0, 100.0, 100.0],
            primitives: vec![
                VectorPrimitive::Ellipse {
                    cx: 50.0,
                    cy: 56.0,
                    rx: 38.0,
                    ry: 35.0,
                    fill: Some(VectorColor::fixed(with_alpha(Color::rgb(0, 0, 0), 22))),
                    stroke: None,
                    stroke_width: None,
                    stroke_linecap: None,
                    stroke_linejoin: None,
                    label: Some("plate-shadow".into()),
                },
                VectorPrimitive::Path {
                    d: blob_path.into(),
                    fill: Some(VectorColor::fixed(outer)),
                    stroke: Some(VectorColor::fixed(with_alpha(rim, 140))),
                    stroke_width: Some(1.6),
                    stroke_linecap: None,
                    stroke_linejoin: None,
                    label: Some("plate-organic".into()),
                },
                VectorPrimitive::Circle {
                    cx: 50.0,
                    cy: 49.0,
                    r: 34.0,
                    fill: Some(VectorColor::fixed(inner)),
                    stroke: Some(VectorColor::fixed(halo)),
                    stroke_width: Some(2.0),
                    stroke_linecap: None,
                    stroke_linejoin: None,
                    label: Some("plate-well".into()),
                },
                VectorPrimitive::Path {
                    d: arc_path.into(),
                    fill: None,
                    stroke: Some(VectorColor::fixed(highlight)),
                    stroke_width: Some(2.6),
                    stroke_linecap: Some(StrokeLineCap::Round),
                    stroke_linejoin: None,
                    label: Some("plate-specular".into()),
                },
            ],
        }
    }

    fn filter_bar(&self, categories: &[String], active: &str) -> WidgetNode {
        let tokens = active_tokens();
        let pills: Vec<WidgetNode> = categories
            .iter()
            .map(|cat| {
                let is_active = cat == active;
                let bg = if is_active {
                    tokens.text_primary
                } else {
                    with_alpha(tokens.surface_control, 200)
                };
                let fg = if is_active {
                    tokens.surface_canvas
                } else {
                    tokens.text_muted
                };
                let label = cat.clone();
                let next = cat.clone();
                let signal = self.selected_category.clone();
                let tap = Rc::new(move || signal.set(next.clone()));

                ActionButton::new(
                    cat.clone(),
                    move || {
                        let text = WidgetNode::text(label.clone()).with_style(Style {
                            font_size: Some(13.0),
                            font_weight: Some(if is_active {
                                FontWeight::SemiBold
                            } else {
                                FontWeight::Medium
                            }),
                            color: Some(fg),
                            ..Style::empty()
                        });
                        WidgetNode::container(vec![text]).with_style(Style {
                            layout: Some(centered_flex(FlexDirection::Row, 0.0)),
                            padding: Some(pad_xy(Spacing::SM + 2.0, Spacing::XXS + 3.0)),
                            min_height: Some(32.0),
                            corner_radius: Some(Radius::PILL),
                            background_color: Some(bg),
                            border: if is_active {
                                None
                            } else {
                                Some(hairline_border(tokens, 90))
                            },
                            cursor: Some(CursorShape::Pointer),
                            transition: Some(Motion::PRESS),
                            states: Some(Box::new(StateStyle {
                                pressed: Style {
                                    transform: Some(Transform::scale(
                                        Motion::PRESS_SCALE,
                                        Motion::PRESS_SCALE,
                                    )),
                                    ..Style::empty()
                                },
                                ..StateStyle::default()
                            })),
                            ..Style::empty()
                        })
                    },
                    tap,
                )
                .role(SemanticRole::Tab)
                .selected(is_active)
                .key(child_key(self.semantic_key.as_ref(), &format!("cat-{cat}")))
                .into_node()
            })
            .collect();

        let mut bar = WidgetNode::container(pills).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: Spacing::XS,
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            ..Style::empty()
        });
        if let Some(tab_key) = self
            .semantic_key
            .as_ref()
            .and_then(|key| child_key(Some(key), "categories"))
        {
            bar = bar.semantics(WidgetSemantics::new(tab_key, SemanticRole::TabList));
        }
        bar
    }

    fn item_card(&self, item: &CutoutItem) -> WidgetNode {
        let tokens = active_tokens();
        let accent = item.accent.unwrap_or(tokens.accent_primary);
        let vg = Arc::new(Self::build_plate_vector(
            item,
            accent,
            tokens.surface_panel,
            tokens.border_normal,
        ));
        let glyph = item.glyph.clone();
        let badge = item.badge.clone();
        let title = item.title.clone();
        let subtitle = item.subtitle.clone();
        let id = item.id.clone();
        let on_select = self.on_select.clone();
        let tap = Rc::new(move || {
            if let Some(cb) = &on_select {
                cb(id.clone());
            }
        });

        ActionButton::new(
            item.title.clone(),
            move || {
                let mut stack_children = vec![
                    WidgetNode::vector_graphic(Arc::clone(&vg)).with_style(Style {
                        width: Some(PLATE_SIZE),
                        height: Some(PLATE_SIZE),
                        ..Style::empty()
                    }),
                    WidgetNode::text(glyph.clone()).with_style(Style {
                        font_size: Some(30.0),
                        font_weight: Some(FontWeight::Medium),
                        color: Some(tokens.text_primary),
                        ..Style::empty()
                    }),
                ];
                if let Some(text) = &badge {
                    stack_children.push(
                        WidgetNode::container(vec![WidgetNode::text(text.clone()).with_style(
                            Style {
                                font_size: Some(11.0),
                                font_weight: Some(FontWeight::SemiBold),
                                color: Some(tokens.text_on_accent),
                                ..Style::empty()
                            },
                        )])
                        .with_style(Style {
                            position: Some(Position::Absolute),
                            inset: Some(ironside_core::geometry::Insets::new(
                                Some(2.0),
                                Some(2.0),
                                None,
                                None,
                            )),
                            padding: Some(pad_xy(6.0, 2.0)),
                            corner_radius: Some(Radius::PILL),
                            background_color: Some(accent),
                            box_shadow: Some(soft_shadow(2.0, 6.0, 45)),
                            ..Style::empty()
                        }),
                    );
                }

                let visual = WidgetNode::container(stack_children).with_style(Style {
                    layout: Some(LayoutMode::Stack(StackLayout {
                        align: StackAlign::Center,
                    })),
                    width: Some(PLATE_SIZE),
                    height: Some(PLATE_SIZE),
                    ..Style::empty()
                });
                let title_node = WidgetNode::text(title.clone()).with_style(Style {
                    font_size: Some(13.0),
                    font_weight: Some(FontWeight::SemiBold),
                    color: Some(tokens.text_primary),
                    text_align: Some(TextAlign::Center),
                    ..Style::empty()
                });
                let sub_node = WidgetNode::text(subtitle.clone()).with_style(Style {
                    font_size: Some(11.0),
                    color: Some(tokens.text_muted),
                    text_align: Some(TextAlign::Center),
                    ..Style::empty()
                });

                WidgetNode::container(vec![visual, title_node, sub_node]).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        main_align: FlexAlign::Start,
                        cross_align: FlexAlign::Center,
                        gap: Spacing::XXS,
                    })),
                    padding: Some(pad_all(Spacing::XS)),
                    corner_radius: Some(Radius::LG),
                    cursor: Some(CursorShape::Pointer),
                    transition: Some(Motion::PRESS),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            background_color: Some(with_alpha(tokens.surface_control, 120)),
                            transform: Some(Transform::translate(0.0, -2.0)),
                            ..Style::empty()
                        },
                        pressed: Style {
                            transform: Some(Transform::scale(
                                Motion::PRESS_SCALE,
                                Motion::PRESS_SCALE,
                            )),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            tap,
        )
        .key(child_key(
            self.semantic_key.as_ref(),
            &format!("item-{}", item.id),
        ))
        .into_node()
    }
}

impl Component for CutoutItemGrid {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let categories = self.resolved_categories();
        let active = self.selected_category.get();
        let cards: Vec<WidgetNode> = self
            .filtered_items()
            .into_iter()
            .map(|item| self.item_card(item))
            .collect();

        let tracks = vec![GridTrack::Fr(1.0); self.columns];
        let mut grid = WidgetNode::container(cards).with_style(Style {
            layout: Some(LayoutMode::Grid(GridLayout {
                columns: tracks,
                rows: Vec::new(),
                column_gap: Spacing::SM,
                row_gap: Spacing::MD,
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            grid = grid.semantics(WidgetSemantics::new(key.clone(), SemanticRole::Grid));
        }

        WidgetNode::container(vec![self.filter_bar(&categories, &active), grid]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Stretch,
                gap: Spacing::MD,
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    }
}
