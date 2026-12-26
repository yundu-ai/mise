//! [`PlateGrid`]: grid of round plate images with bold title and muted subtitle.

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::scene::ImageId;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{
    Color, FlexAlign, FontWeight, GridLayout, GridTrack, LayoutMode, Overflow, Style,
};
use ironside_core::text::TextAlign;
use ironside_widget::current_theme_tokens;

use super::flex::{column, positive};
use super::tap::Pressable;

/// Soft fallback fills cycled for plates without image or explicit colour.
pub const PLATE_PLACEHOLDERS: [Color; 6] = [
    Color::rgb(238, 214, 196),
    Color::rgb(214, 226, 205),
    Color::rgb(206, 220, 236),
    Color::rgb(240, 226, 182),
    Color::rgb(232, 206, 214),
    Color::rgb(220, 212, 236),
];

/// Placeholder fill used for item `index` when it has no image or colour.
pub fn placeholder_color(index: usize) -> Color {
    PLATE_PLACEHOLDERS[index % PLATE_PLACEHOLDERS.len()]
}

/// One plate of a [`PlateGrid`].
#[derive(Debug, Clone, PartialEq)]
pub struct PlateItem {
    /// Bold title under the plate.
    pub title: String,
    /// Optional muted subtitle (e.g. `"Had 3 times"`).
    pub subtitle: Option<String>,
    /// Round image; falls back to a coloured disc.
    pub image: Option<ImageId>,
    /// Disc colour when `image` is `None`.
    pub placeholder_color: Option<Color>,
}

impl PlateItem {
    /// Plate titled `title` with no image.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            image: None,
            placeholder_color: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn image(mut self, image: ImageId) -> Self {
        self.image = Some(image);
        self
    }

    pub fn placeholder_color(mut self, color: Color) -> Self {
        self.placeholder_color = Some(color);
        self
    }
}

/// Grid of circular plates (images or placeholder discs) with captions; optionally selectable.
pub struct PlateGrid {
    items: Vec<PlateItem>,
    columns: usize,
    plate_size: f32,
    on_select: Option<Rc<dyn Fn(usize)>>,
    semantic_key: Option<SemanticKey>,
}

impl PlateGrid {
    /// 3-column grid of 96pt plates.
    pub fn new(items: Vec<PlateItem>) -> Self {
        Self {
            items,
            columns: 3,
            plate_size: 96.0,
            on_select: None,
            semantic_key: None,
        }
    }

    /// Number of equal-width columns (at least 1).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Plate diameter in points.
    pub fn plate_size(mut self, size: f32) -> Self {
        self.plate_size = positive(size, self.plate_size).max(24.0);
        self
    }

    /// Makes plates tappable / keyboard-activatable; receives the item index.
    pub fn on_select(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Grid layout descriptor (equal `1fr` columns).
    pub fn layout(&self) -> GridLayout {
        GridLayout {
            columns: vec![GridTrack::Fr(1.0); self.columns],
            rows: Vec::new(),
            column_gap: 12.0,
            row_gap: 20.0,
        }
    }

    fn cell_content(item: &PlateItem, index: usize, size: f32) -> WidgetNode {
        let t = current_theme_tokens();
        let disc_style = Style {
            width: Some(size),
            height: Some(size),
            corner_radius: Some(size * 0.5),
            overflow: Some(Overflow::Clip),
            flex_shrink: Some(0.0),
            ..Style::empty()
        };
        let plate = match item.image {
            Some(id) => WidgetNode::image_with_alt(id, item.title.clone()).with_style(disc_style),
            None => WidgetNode::container(Vec::new()).with_style(Style {
                background_color: Some(
                    item.placeholder_color
                        .unwrap_or_else(|| placeholder_color(index)),
                ),
                ..disc_style
            }),
        };
        let mut children = vec![
            plate,
            WidgetNode::text(item.title.clone()).with_style(Style {
                font_size: Some(14.0),
                font_weight: Some(FontWeight::Bold),
                color: Some(t.text_primary),
                text_align: Some(TextAlign::Center),
                margin: Some(Insets::new(6.0, 0.0, 0.0, 0.0)),
                ..Style::empty()
            }),
        ];
        if let Some(sub) = &item.subtitle {
            children.push(WidgetNode::text(sub.clone()).with_style(Style {
                font_size: Some(12.0),
                color: Some(t.text_muted),
                text_align: Some(TextAlign::Center),
                ..Style::empty()
            }));
        }
        WidgetNode::container(children).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Center, 2.0),
            ..Style::empty()
        })
    }
}

impl Component for PlateGrid {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let size = self.plate_size;
        let cells = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let Some(on_select) = &self.on_select else {
                    return Self::cell_content(item, i, size);
                };
                let owned = item.clone();
                let child: Rc<dyn Fn() -> WidgetNode> =
                    Rc::new(move || Self::cell_content(&owned, i, size));
                let cb = Rc::clone(on_select);
                let semantics = self
                    .semantic_key
                    .as_ref()
                    .and_then(|k| SemanticKey::new(format!("{}/plate-{i}", k.as_str())).ok())
                    .map(|k| {
                        let mut s = WidgetSemantics::new(k, SemanticRole::Button)
                            .with_label(item.title.clone());
                        if let Some(sub) = &item.subtitle {
                            s = s.with_value(sub.clone());
                        }
                        s
                    });
                let pressable = Pressable::new(
                    child,
                    Rc::new(move || cb(i)),
                    Style {
                        layout: column(FlexAlign::Start, FlexAlign::Center, 0.0),
                        corner_radius: Some(12.0),
                        ..Style::empty()
                    },
                )
                .semantics(semantics);
                WidgetNode::keyed_component(format!("plate-{i}"), pressable)
            })
            .collect();
        let node = WidgetNode::container(cells).with_style(Style {
            layout: Some(LayoutMode::Grid(self.layout())),
            // A definite width keeps `1fr` tracks from growing to the titles' max-content width.
            width_percent: Some(100.0),
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => node.semantics(WidgetSemantics::new(key.clone(), SemanticRole::Grid)),
            None => node,
        }
    }
}
