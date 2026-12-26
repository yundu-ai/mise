//! [`PagedArrows`]: centred page content flanked by thin arrows with a caption underneath.

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorGraphicData};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, StateStyle,
    Style, StyleTransition, TextModifiers, TransitionEasing,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::paint::centered;
use super::tap::{Callback, Tap, child_key};
use crate::vector::{line, stroke_path};

/// Arrow hit target (px), ≥ 44pt.
const ARROW_HIT: f32 = 48.0;

/// Paging direction for [`next_index`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageDirection {
    /// Towards index `0`.
    Previous,
    /// Towards the last index.
    Next,
}

/// Index reached from `index` in `dir` over `len` pages; `None` at an edge without `wrap`
/// or when there are no pages. Out-of-range `index` is clamped first.
pub fn next_index(index: usize, len: usize, dir: PageDirection, wrap: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let index = index.min(len - 1);
    match dir {
        PageDirection::Next if index + 1 < len => Some(index + 1),
        PageDirection::Next if wrap && len > 1 => Some(0),
        PageDirection::Previous if index > 0 => Some(index - 1),
        PageDirection::Previous if wrap && len > 1 => Some(len - 1),
        _ => None,
    }
}

/// One page of a [`PagedArrows`].
#[derive(Clone)]
pub struct PageEntry {
    /// Caption shown under the content.
    pub title: String,
    /// Builds the page content.
    pub body: Rc<dyn Fn() -> WidgetNode>,
}

impl PageEntry {
    /// Creates a page.
    pub fn new(title: impl Into<String>, body: impl Fn() -> WidgetNode + 'static) -> Self {
        Self {
            title: title.into(),
            body: Rc::new(body),
        }
    }
}

type IndexCallback = Rc<dyn Fn(usize)>;

/// Pager showing one page at a time with thin ←/→ arrows (faded and inert at the ends unless
/// wrapping), an italic caption, and ArrowLeft / ArrowRight keyboard paging.
pub struct PagedArrows {
    pages: Vec<PageEntry>,
    index: Signal<usize>,
    on_change: Option<IndexCallback>,
    wrap: bool,
    accent: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl PagedArrows {
    /// Pager over `pages` with the current page in `index`.
    pub fn new(pages: Vec<PageEntry>, index: Signal<usize>) -> Self {
        Self {
            pages,
            index,
            on_change: None,
            wrap: false,
            accent: None,
            semantic_key: None,
        }
    }

    /// Called with the new index after every page change.
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Wraps from the last page to the first and back (default `false`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Arrow and caption colour (default theme accent).
    pub fn accent_color(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn step_callback(&self, dir: PageDirection) -> Callback {
        let (index, len, wrap) = (self.index.clone(), self.pages.len(), self.wrap);
        let on_change = self.on_change.clone();
        Rc::new(move || {
            if let Some(next) = next_index(index.get(), len, dir, wrap) {
                index.set(next);
                if let Some(cb) = &on_change {
                    cb(next);
                }
            }
        })
    }

    fn arrow(&self, dir: PageDirection, color: Color) -> WidgetNode {
        let enabled = next_index(self.index.get(), self.pages.len(), dir, self.wrap).is_some();
        let opacity = if enabled { 1.0 } else { 0.25 };
        let graphic = Arc::new(arrow_graphic(dir, color));
        let (label, key) = match dir {
            PageDirection::Previous => ("Previous page", "previous"),
            PageDirection::Next => ("Next page", "next"),
        };
        Tap::node(
            label,
            move || {
                let icon = WidgetNode::vector_graphic(Arc::clone(&graphic)).with_style(Style {
                    width: Some(24.0),
                    height: Some(12.0),
                    ..Style::empty()
                });
                WidgetNode::container(vec![icon]).with_style(Style {
                    layout: Some(centered(FlexDirection::Row, 0.0)),
                    width: Some(ARROW_HIT),
                    height: Some(ARROW_HIT),
                    flex_shrink: Some(0.0),
                    opacity: Some(opacity),
                    cursor: Some(if enabled {
                        CursorShape::Pointer
                    } else {
                        CursorShape::Default
                    }),
                    transition: Some(StyleTransition::new(160, TransitionEasing::EaseOut)),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            opacity: Some(if enabled { 0.7 } else { opacity }),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            self.step_callback(dir),
        )
        .enabled(enabled)
        .key(child_key(self.semantic_key.as_ref(), key))
        .into_node()
    }
}

/// Thin horizontal arrow (shaft + open chevron) inside a `24 × 12` view box.
fn arrow_graphic(dir: PageDirection, color: Color) -> VectorGraphicData {
    let (tip, tail, sign) = match dir {
        PageDirection::Previous => (1.0, 23.0, 1.0),
        PageDirection::Next => (23.0, 1.0, -1.0),
    };
    let head = tip + 6.0 * sign;
    VectorGraphicData {
        title: "arrow".into(),
        description: None,
        view_box: [0.0, 0.0, 24.0, 12.0],
        primitives: vec![
            line([tail, 6.0], [tip, 6.0], color, 1.5, "shaft"),
            stroke_path(
                format!("M {head:.1} 1 L {tip:.1} 6 L {head:.1} 11"),
                color,
                1.5,
                "head",
            ),
        ],
    }
}

impl Component for PagedArrows {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(!self.pages.is_empty());
        let prev = self.step_callback(PageDirection::Previous);
        let next = self.step_callback(PageDirection::Next);
        ctx.on_event(move |event| match event {
            Event::Keyboard(k) if k.key == Key::ArrowLeft => {
                prev();
                EventPropagation::Stop
            }
            Event::Keyboard(k) if k.key == Key::ArrowRight => {
                next();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });

        if self.pages.is_empty() {
            return WidgetNode::empty();
        }
        let len = self.pages.len();
        let tokens = current_theme_tokens();
        let accent = self.accent.unwrap_or(tokens.accent_primary);
        let current = self.index.get().min(len - 1);
        let page = &self.pages[current];
        let content = WidgetNode::container(vec![(page.body)()]).with_style(Style {
            layout: Some(centered(FlexDirection::Column, 0.0)),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        let row = WidgetNode::container(vec![
            self.arrow(PageDirection::Previous, accent),
            content,
            self.arrow(PageDirection::Next, accent),
        ])
        .with_style(Style {
            layout: Some(centered(FlexDirection::Row, 12.0)),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        let caption = WidgetNode::text(page.title.clone()).with_style(Style {
            font_size: Some(18.0),
            font_weight: Some(FontWeight::SemiBold),
            text_modifiers: Some(TextModifiers::ITALIC),
            color: Some(accent),
            ..Style::empty()
        });
        let mut node = WidgetNode::container(vec![row, caption]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 20.0,
            })),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::TabPanel)
                    .with_label(page.title.clone())
                    .with_value(format!("{} of {len}", current + 1)),
            );
        }
        node
    }
}
