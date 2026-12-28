//! [`WidgetTile`] + [`TileGrid`]: home-screen style widget cards on a fixed cell grid.

use std::rc::Rc;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{
    Color, FlexAlign, FontWeight, GridLayout, GridTrack, LayoutMode, Overflow, Style, TextOverflow,
};
use ironside_widget::current_theme_tokens;

use super::flex::{column, positive, row};
use super::tap::{Pressable, TOUCH_MIN};

/// Default edge of one grid cell (iOS small widget).
pub const TILE_CELL: f32 = 158.0;
/// Default gap between tiles.
pub const TILE_GAP: f32 = 12.0;

/// Footprint of a [`WidgetTile`] in grid cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TileSize {
    /// 1×1 cell.
    #[default]
    Small,
    /// 2×1 cells.
    Medium,
    /// 4×1 cells (full-width banner on a 4-column grid).
    Wide,
}

impl TileSize {
    /// `(columns, rows)` spanned by this size.
    pub fn span(self) -> (u16, u16) {
        match self {
            Self::Small => (1, 1),
            Self::Medium => (2, 1),
            Self::Wide => (4, 1),
        }
    }

    /// Pixel `(width, height)` for a grid with `cell` edge and `gap` spacing.
    pub fn dimensions(self, cell: f32, gap: f32) -> (f32, f32) {
        let (c, r) = self.span();
        let extent = |n: u16| n as f32 * cell + n.saturating_sub(1) as f32 * gap;
        (extent(c), extent(r))
    }
}

/// Rounded widget card: title / count top-left, optional accent pill top-right, body, caption.
///
/// Consumed into a [`WidgetNode`] via [`WidgetTile::into_node`] (or `WidgetNode::from`).
pub struct WidgetTile {
    body: WidgetNode,
    title: Option<String>,
    caption: Option<String>,
    action: Option<(String, Rc<dyn Fn()>)>,
    size: TileSize,
    cell: f32,
    gap: f32,
    background: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl WidgetTile {
    /// Small tile around `body`.
    pub fn new(body: WidgetNode) -> Self {
        Self {
            body,
            title: None,
            caption: None,
            action: None,
            size: TileSize::Small,
            cell: TILE_CELL,
            gap: TILE_GAP,
            background: None,
            semantic_key: None,
        }
    }

    /// Top-left title / count (e.g. `"3 of 8"`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Muted bottom caption.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Small dark pill button in the top-right corner.
    pub fn accent_action(mut self, label: impl Into<String>, on_tap: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_tap)));
        self
    }

    /// Footprint on the grid.
    pub fn size(mut self, size: TileSize) -> Self {
        self.size = size;
        self
    }

    /// Grid metrics used to compute the fixed size (match the [`TileGrid`] settings).
    pub fn cell(mut self, cell: f32, gap: f32) -> Self {
        self.cell = positive(cell, TILE_CELL);
        self.gap = if gap.is_finite() {
            gap.max(0.0)
        } else {
            TILE_GAP
        };
        self
    }

    /// Card colour; defaults to the theme's panel surface.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn pill(&self, label: &str, on_tap: Rc<dyn Fn()>) -> WidgetNode {
        let t = current_theme_tokens();
        let label = label.to_owned();
        let (bg, fg) = (t.text_primary, t.surface_panel);
        let child: Rc<dyn Fn() -> WidgetNode> = Rc::new(move || {
            WidgetNode::container(vec![WidgetNode::text(label.clone()).with_style(Style {
                font_size: Some(11.0),
                font_weight: Some(FontWeight::SemiBold),
                color: Some(fg),
                ..Style::empty()
            })])
            .with_style(Style {
                layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                height: Some(24.0),
                padding: Some(Insets::new(0.0, 10.0, 0.0, 10.0)),
                corner_radius: Some(12.0),
                background_color: Some(bg),
                ..Style::empty()
            })
        });
        let semantics = self
            .semantic_key
            .as_ref()
            .and_then(|k| SemanticKey::new(format!("{}/action", k.as_str())).ok())
            .map(|k| WidgetSemantics::new(k, SemanticRole::Button).with_label(self.action_label()));
        // 44pt tall hit box; negative vertical margin keeps the header compact.
        let slack = (TOUCH_MIN - 24.0) * 0.5;
        WidgetNode::component(
            Pressable::new(
                child,
                on_tap,
                Style {
                    layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                    min_height: Some(TOUCH_MIN),
                    margin: Some(Insets::new(-slack, 0.0, -slack, 0.0)),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                },
            )
            .semantics(semantics),
        )
    }

    fn action_label(&self) -> String {
        self.action
            .as_ref()
            .map(|(l, _)| l.clone())
            .unwrap_or_default()
    }

    /// Consumes the tile into a widget tree.
    pub fn into_node(self) -> WidgetNode {
        let t = current_theme_tokens();
        let (w, h) = self.size.dimensions(self.cell, self.gap);
        let (cols, rows) = self.size.span();
        let mut sections = Vec::new();
        if self.title.is_some() || self.action.is_some() {
            let mut head = vec![
                WidgetNode::text(self.title.clone().unwrap_or_default()).with_style(Style {
                    font_size: Some(13.0),
                    font_weight: Some(FontWeight::SemiBold),
                    color: Some(t.text_primary),
                    text_overflow: Some(TextOverflow::Ellipsis),
                    flex_grow: Some(1.0),
                    ..Style::empty()
                }),
            ];
            if let Some((label, on_tap)) = &self.action {
                head.push(self.pill(label, Rc::clone(on_tap)));
            }
            sections.push(WidgetNode::container(head).with_style(Style {
                layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 8.0),
                ..Style::empty()
            }));
        }
        sections.push(WidgetNode::container(vec![self.body]).with_style(Style {
            layout: column(FlexAlign::Center, FlexAlign::Stretch, 0.0),
            flex_grow: Some(1.0),
            ..Style::empty()
        }));
        if let Some(caption) = &self.caption {
            sections.push(WidgetNode::text(caption.clone()).with_style(Style {
                font_size: Some(11.0),
                color: Some(t.text_muted),
                text_overflow: Some(TextOverflow::Ellipsis),
                ..Style::empty()
            }));
        }
        let node = WidgetNode::container(sections).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 6.0),
            width: Some(w),
            height: Some(h),
            grid_column_span: Some(cols),
            grid_row_span: Some(rows),
            padding: Some(Insets::all(12.0)),
            corner_radius: Some(22.0),
            overflow: Some(Overflow::Clip),
            background_color: Some(self.background.unwrap_or(t.surface_panel)),
            ..Style::empty()
        });
        match self.semantic_key {
            Some(key) => {
                let mut s = WidgetSemantics::new(key, SemanticRole::Region);
                if let Some(title) = self.title {
                    s = s.with_label(title);
                }
                node.semantics(s)
            }
            None => node,
        }
    }
}

impl From<WidgetTile> for WidgetNode {
    fn from(tile: WidgetTile) -> Self {
        tile.into_node()
    }
}

/// Fixed-cell grid that lays out [`WidgetTile`]s (or any nodes) row by row.
pub struct TileGrid {
    children: Vec<WidgetNode>,
    columns: usize,
    cell: f32,
    gap: f32,
}

impl TileGrid {
    /// 2-column grid over `children`.
    pub fn new(children: Vec<WidgetNode>) -> Self {
        Self {
            children,
            columns: 2,
            cell: TILE_CELL,
            gap: TILE_GAP,
        }
    }

    /// Number of cell columns (at least 1).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Gap between cells.
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() {
            self.gap = gap.max(0.0);
        }
        self
    }

    /// Edge of one cell.
    pub fn cell(mut self, cell: f32) -> Self {
        self.cell = positive(cell, TILE_CELL);
        self
    }

    /// Grid layout descriptor for the current settings.
    pub fn layout(&self) -> GridLayout {
        GridLayout {
            columns: vec![GridTrack::Px(self.cell); self.columns],
            rows: Vec::new(),
            column_gap: self.gap,
            row_gap: self.gap,
        }
    }

    /// Consumes the grid into a widget tree.
    pub fn into_node(self) -> WidgetNode {
        let layout = self.layout();
        WidgetNode::container(self.children).with_style(Style {
            layout: Some(LayoutMode::Grid(layout)),
            ..Style::empty()
        })
    }
}

impl From<TileGrid> for WidgetNode {
    fn from(grid: TileGrid) -> Self {
        grid.into_node()
    }
}
