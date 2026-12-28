//! Hierarchical packed-bubble chart (`BubblePackChart`) and deterministic packing geometry.

mod layout;
mod view;

use std::rc::Rc;

use ironside_core::semantic::SemanticKey;
use ironside_core::style::Color;
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, I18nContext};

pub use layout::pack_bubbles;

/// Hierarchical node displayed inside a [`BubblePackChart`].
#[derive(Debug, Clone, PartialEq)]
pub struct BubbleItem {
    pub id: String,
    pub label: String,
    pub value: f64,
    pub color: Option<Color>,
    pub subtitle: Option<String>,
    pub children: Vec<BubbleItem>,
}

impl BubbleItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            color: None,
            subtitle: None,
            children: Vec::new(),
        }
    }
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    pub fn children(mut self, children: Vec<BubbleItem>) -> Self {
        self.children = children;
        self
    }
}

/// Computed circle placement returned by [`pack_bubbles`].
#[derive(Debug, Clone, PartialEq)]
pub struct BubblePlacement {
    pub id: String,
    pub label: String,
    pub value: f64,
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
    pub color: Option<Color>,
}

/// Interactive hierarchical bubble chart with drill-down selection and linked detail rows.
#[derive(Clone)]
pub struct BubblePackChart {
    items: Vec<BubbleItem>,
    selected: Option<Signal<Option<String>>>,
    width: f32,
    height: f32,
    padding: f32,
    title: Option<String>,
    i18n: I18nContext,
    on_select: Option<Rc<dyn Fn(Option<String>)>>,
    semantic_key: Option<SemanticKey>,
}

impl BubblePackChart {
    pub fn new(items: Vec<BubbleItem>) -> Self {
        Self {
            items,
            selected: None,
            width: 360.0,
            height: 240.0,
            padding: 6.0,
            title: None,
            i18n: I18nContext::new(AppLocale::ZhCn),
            on_select: None,
            semantic_key: None,
        }
    }
    pub fn selected(mut self, signal: Signal<Option<String>>) -> Self {
        self.selected = Some(signal);
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(64.0);
        }
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.height = height.max(64.0);
        }
        self
    }
    pub fn padding(mut self, padding: f32) -> Self {
        if padding.is_finite() {
            self.padding = padding.max(0.0);
        }
        self
    }
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn on_select(mut self, handler: impl Fn(Option<String>) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}
