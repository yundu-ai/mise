//! [`SegmentedPills`]: single-choice pill row (shared track or free-floating chips).

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    BoxShadow, Color, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Overflow, Style,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::interact::{TOUCH_MIN, Tap, child_key, commit, cursor, fade, press_states};

/// Visual treatment of a [`SegmentedPills`] row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SegmentStyle {
    /// Shared recessed track; the selected segment is a raised surface (`7D | 30D | 90D`).
    #[default]
    Track,
    /// Independent capsules that may scroll horizontally (filter chips).
    Chips,
}

/// Index reached from `current` after `key` among `len` options (clamped, no wrap).
pub fn segment_after_key(current: usize, len: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let cur = current.min(len - 1);
    match key {
        Key::ArrowRight | Key::ArrowDown => Some((cur + 1).min(len - 1)),
        Key::ArrowLeft | Key::ArrowUp => Some(cur.saturating_sub(1)),
        Key::Home => Some(0),
        Key::End => Some(len - 1),
        _ => None,
    }
}

/// Single-select row of text segments bound to a `Signal<usize>` index.
pub struct SegmentedPills {
    options: Vec<String>,
    selected: Signal<usize>,
    style: SegmentStyle,
    on_change: Option<Rc<dyn Fn(usize)>>,
    track_color: Option<Color>,
    active_color: Option<Color>,
    text_color: Option<Color>,
    active_text_color: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

/// Resolved colours for one render pass.
#[derive(Clone, Copy)]
struct Palette {
    track: Color,
    active: Color,
    text: Color,
    active_text: Color,
}

impl SegmentedPills {
    /// Row of `options` with `selected` holding the active index.
    pub fn new(options: Vec<String>, selected: Signal<usize>) -> Self {
        Self {
            options,
            selected,
            style: SegmentStyle::Track,
            on_change: None,
            track_color: None,
            active_color: None,
            text_color: None,
            active_text_color: None,
            semantic_key: None,
        }
    }

    /// Chooses track or chip styling.
    pub fn style(mut self, style: SegmentStyle) -> Self {
        self.style = style;
        self
    }

    /// Called with the newly selected index.
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Track (or idle chip) background override.
    pub fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    /// Selected segment background override.
    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Idle label colour override.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Selected label colour override.
    pub fn active_text_color(mut self, color: Color) -> Self {
        self.active_text_color = Some(color);
        self
    }

    /// Exposes the row as `TabList` with one `Tab` child per option.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn palette(&self) -> Palette {
        let t = current_theme_tokens();
        let (active, active_text) = match self.style {
            SegmentStyle::Track => (t.surface_panel, t.text_primary),
            SegmentStyle::Chips => (t.text_primary, t.surface_canvas),
        };
        Palette {
            track: self.track_color.unwrap_or(t.surface_control),
            active: self.active_color.unwrap_or(active),
            text: self.text_color.unwrap_or(t.text_muted),
            active_text: self.active_text_color.unwrap_or(active_text),
        }
    }

    fn segment(&self, index: usize, active: bool, pal: Palette) -> WidgetNode {
        let label = self.options[index].clone();
        let chips = self.style == SegmentStyle::Chips;
        let (bg, fg) = match (active, chips) {
            (true, _) => (Some(pal.active), pal.active_text),
            (false, true) => (Some(pal.track), pal.text),
            (false, false) => (None, pal.text),
        };
        let shadow = (active && !chips).then_some(BoxShadow {
            offset_x: 0.0,
            offset_y: 1.0,
            blur_radius: 4.0,
            spread_radius: 0.0,
            color: fade(Color::black(), 0.12),
        });
        let (sig, cb) = (self.selected.clone(), self.on_change.clone());
        let on_tap: Rc<dyn Fn()> = Rc::new(move || commit(&sig, cb.as_ref(), index));
        let height = if chips { TOUCH_MIN } else { TOUCH_MIN - 8.0 };
        let mut node = Tap::node(
            move || {
                WidgetNode::container(vec![WidgetNode::text(label.clone()).with_style(Style {
                    font_size: Some(13.0),
                    font_weight: Some(if active {
                        FontWeight::SemiBold
                    } else {
                        FontWeight::Medium
                    }),
                    color: Some(fg),
                    ..Style::empty()
                })])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        main_align: FlexAlign::Center,
                        cross_align: FlexAlign::Center,
                        gap: 0.0,
                    })),
                    min_height: Some(height),
                    min_width: Some(64.0),
                    padding: Some(Insets::horizontal(14.0)),
                    corner_radius: Some(height * 0.5),
                    background_color: bg,
                    box_shadow: shadow,
                    flex_shrink: Some(0.0),
                    cursor: cursor(true),
                    states: press_states(),
                    ..Style::empty()
                })
            },
            Some(on_tap),
        );
        if let Some(key) = self.semantic_key.as_ref().and_then(|k| child_key(k, index)) {
            node = node.semantics(
                WidgetSemantics::new(key, SemanticRole::Tab)
                    .with_label(self.options[index].clone())
                    .with_state(SemanticState {
                        selected: active,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}

impl Component for SegmentedPills {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(!self.options.is_empty());
        let (sig, cb, len) = (
            self.selected.clone(),
            self.on_change.clone(),
            self.options.len(),
        );
        ctx.on_event(move |event| match event {
            Event::Keyboard(k) => match segment_after_key(sig.get_untracked(), len, &k.key) {
                Some(next) => {
                    commit(&sig, cb.as_ref(), next);
                    EventPropagation::Stop
                }
                None => EventPropagation::Continue,
            },
            _ => EventPropagation::Continue,
        });

        let pal = self.palette();
        let selected = self.selected.get();
        let segments = (0..self.options.len())
            .map(|i| self.segment(i, i == selected, pal))
            .collect();
        let track = self.style == SegmentStyle::Track;
        let mut node = WidgetNode::container(segments).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: if track { 2.0 } else { 8.0 },
            })),
            padding: track.then(|| Insets::all(4.0)),
            background_color: track.then_some(pal.track),
            corner_radius: track.then_some(TOUCH_MIN * 0.5),
            overflow_x: (!track).then_some(Overflow::Scroll),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let value = self.options.get(selected).cloned().unwrap_or_default();
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::TabList).with_value(value),
            );
        }
        node
    }
}
