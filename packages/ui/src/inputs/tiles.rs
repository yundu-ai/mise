//! [`OptionTiles`]: grid of large single-choice tiles (glyph + title + subtitle).

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    Border, BorderStyle, BoxShadow, Color, FlexAlign, FlexDirection, FlexLayout, FontWeight,
    GridLayout, GridTrack, LayoutMode, Style,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::interact::{TOUCH_MIN, Tap, child_key, commit, cursor, fade, press_states};

/// One choice shown by [`OptionTiles`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TileOption {
    /// Primary label.
    pub title: String,
    /// Optional secondary line.
    pub subtitle: Option<String>,
    /// Optional glyph / emoji drawn at the top-left.
    pub glyph: Option<String>,
}

impl TileOption {
    /// Tile with only a title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// Adds a secondary line.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Adds a top-left glyph.
    pub fn glyph(mut self, glyph: impl Into<String>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }
}

/// Index reached from `current` after `key` in a `len`-item grid of `columns` columns.
pub fn tile_after_key(current: usize, len: usize, columns: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let cols = columns.max(1);
    let cur = current.min(len - 1);
    let next = match key {
        Key::ArrowRight => cur + 1,
        Key::ArrowLeft => cur.saturating_sub(1),
        Key::ArrowDown => cur + cols,
        Key::ArrowUp => cur.saturating_sub(cols),
        Key::Home => 0,
        Key::End => len - 1,
        _ => return None,
    };
    Some(next.min(len - 1))
}

/// Single-select tile grid; the selected tile is outlined and lifted.
pub struct OptionTiles {
    options: Vec<TileOption>,
    selected: Signal<usize>,
    columns: Option<usize>,
    tile_size: f32,
    on_change: Option<Rc<dyn Fn(usize)>>,
    accent: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl OptionTiles {
    /// Tiles for `options` with `selected` holding the active index.
    pub fn new(options: Vec<TileOption>, selected: Signal<usize>) -> Self {
        Self {
            options,
            selected,
            columns: None,
            tile_size: 96.0,
            on_change: None,
            accent: None,
            semantic_key: None,
        }
    }

    /// Column count (defaults to `min(len, 4)`).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    /// Tile edge length in px (minimum 44).
    pub fn tile_size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.tile_size = size.max(TOUCH_MIN);
        }
        self
    }

    /// Called with the newly selected index.
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Selected outline colour override (defaults to `text_primary`).
    pub fn accent_color(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    /// Exposes the tiles as a region of `Radio` children.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Effective column count.
    pub fn column_count(&self) -> usize {
        self.columns
            .unwrap_or_else(|| self.options.len().clamp(1, 4))
    }

    fn tile(&self, index: usize, active: bool) -> WidgetNode {
        let t = current_theme_tokens();
        let opt = self.options[index].clone();
        let size = self.tile_size;
        let accent = self.accent.unwrap_or(t.text_primary);
        let (sig, cb) = (self.selected.clone(), self.on_change.clone());
        let on_tap: Rc<dyn Fn()> = Rc::new(move || commit(&sig, cb.as_ref(), index));
        let label = opt.title.clone();
        let mut node = Tap::node(
            move || {
                let mut parts = Vec::new();
                if let Some(g) = &opt.glyph {
                    parts.push(WidgetNode::text(g.clone()).with_style(Style {
                        font_size: Some((size * 0.2).clamp(14.0, 28.0)),
                        color: Some(t.text_primary),
                        flex_grow: Some(1.0),
                        ..Style::empty()
                    }));
                }
                parts.push(WidgetNode::text(opt.title.clone()).with_style(Style {
                    font_size: Some(14.0),
                    font_weight: Some(FontWeight::Medium),
                    color: Some(t.text_primary),
                    ..Style::empty()
                }));
                if let Some(s) = &opt.subtitle {
                    parts.push(WidgetNode::text(s.clone()).with_style(Style {
                        font_size: Some(11.0),
                        color: Some(t.text_muted),
                        ..Style::empty()
                    }));
                }
                WidgetNode::container(parts).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        main_align: FlexAlign::End,
                        cross_align: FlexAlign::Start,
                        gap: 2.0,
                    })),
                    width: Some(size),
                    height: Some(size * 1.1),
                    padding: Some(Insets::all(12.0)),
                    corner_radius: Some(16.0),
                    background_color: Some(if active {
                        t.surface_panel
                    } else {
                        t.surface_control
                    }),
                    border: Some(Border {
                        width: 1.5,
                        color: if active { accent } else { Color::transparent() },
                        style: BorderStyle::Solid,
                    }),
                    box_shadow: active.then_some(BoxShadow {
                        offset_x: 0.0,
                        offset_y: 6.0,
                        blur_radius: 16.0,
                        spread_radius: 0.0,
                        color: fade(Color::black(), 0.14),
                    }),
                    cursor: cursor(true),
                    states: press_states(),
                    ..Style::empty()
                })
            },
            Some(on_tap),
        );
        if let Some(key) = self.semantic_key.as_ref().and_then(|k| child_key(k, index)) {
            node = node.semantics(
                WidgetSemantics::new(key, SemanticRole::Radio)
                    .with_label(label)
                    .with_state(SemanticState {
                        checked: Some(active),
                        selected: active,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}

impl Component for OptionTiles {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(!self.options.is_empty());
        let cols = self.column_count();
        let (sig, cb, len) = (
            self.selected.clone(),
            self.on_change.clone(),
            self.options.len(),
        );
        ctx.on_event(move |event| match event {
            Event::Keyboard(k) => match tile_after_key(sig.get_untracked(), len, cols, &k.key) {
                Some(next) => {
                    commit(&sig, cb.as_ref(), next);
                    EventPropagation::Stop
                }
                None => EventPropagation::Continue,
            },
            _ => EventPropagation::Continue,
        });

        let selected = self.selected.get();
        let tiles = (0..self.options.len())
            .map(|i| self.tile(i, i == selected))
            .collect();
        let mut node = WidgetNode::container(tiles).with_style(Style {
            layout: Some(LayoutMode::Grid(GridLayout {
                columns: vec![GridTrack::Px(self.tile_size); cols],
                rows: Vec::new(),
                column_gap: 10.0,
                row_gap: 10.0,
            })),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let value = self
                .options
                .get(selected)
                .map(|o| o.title.clone())
                .unwrap_or_default();
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Region).with_value(value),
            );
        }
        node
    }
}
