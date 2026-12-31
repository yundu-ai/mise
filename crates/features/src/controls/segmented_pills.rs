//! Single-select segmented pill bar shared by wide tablet navigation chrome.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, StateStyle,
    Style,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::interaction::attach_tap_handler;
use crate::theme::{ControlSize, EditorialPalette, Elevation, Motion, Radius, Space, Typography};

/// Visual treatment of a [`SegmentedPills`] row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SegmentStyle {
    /// Shared recessed track; the selected segment is a raised surface.
    #[default]
    Track,
    /// Independent capsules that may scroll horizontally.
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

#[derive(Clone, Copy)]
struct ResolvedColors {
    track: Color,
    active: Color,
    text: Color,
    active_text: Color,
}

impl SegmentedPills {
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

    pub fn style(mut self, style: SegmentStyle) -> Self {
        self.style = style;
        self
    }

    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn active_text_color(mut self, color: Color) -> Self {
        self.active_text_color = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn resolve_colors(&self) -> ResolvedColors {
        let tokens = current_theme_tokens();
        let (active, active_text) = match self.style {
            SegmentStyle::Track => (tokens.surface_panel, tokens.text_primary),
            SegmentStyle::Chips => (tokens.text_primary, tokens.surface_canvas),
        };
        ResolvedColors {
            track: self.track_color.unwrap_or(tokens.surface_control),
            active: self.active_color.unwrap_or(active),
            text: self.text_color.unwrap_or(tokens.text_muted),
            active_text: self.active_text_color.unwrap_or(active_text),
        }
    }

    fn segment(&self, index: usize, active: bool, colors: ResolvedColors) -> WidgetNode {
        let label = self.options[index].clone();
        let chips = self.style == SegmentStyle::Chips;
        let (bg, fg) = match (active, chips) {
            (true, _) => (Some(colors.active), colors.active_text),
            (false, true) => (Some(colors.track), colors.text),
            (false, false) => (None, colors.text),
        };
        let palette = EditorialPalette::from_current_theme();
        let shadow = (active && !chips).then_some(Elevation::card(palette));
        let sig = self.selected;
        let cb = self.on_change.clone();
        let on_tap: Rc<dyn Fn()> = Rc::new(move || commit_selection(&sig, cb.as_ref(), index));
        let text_style = if active {
            Typography::CALLOUT_STRONG.with_color(fg)
        } else {
            Typography::CALLOUT.with_color(fg)
        };
        let mut node = WidgetNode::component(SegmentTab {
            label: label.clone(),
            text_style,
            bg,
            shadow,
            on_tap,
        });
        if let Some(key) = self
            .semantic_key
            .as_ref()
            .and_then(|parent| SemanticKey::new(format!("{}/{index}", parent.as_str())).ok())
        {
            node = node.semantics(
                WidgetSemantics::new(key, SemanticRole::Tab)
                    .with_label(label)
                    .with_state(SemanticState {
                        selected: active,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}

struct SegmentTab {
    label: String,
    text_style: Style,
    bg: Option<Color>,
    shadow: Option<ironside_core::style::BoxShadow>,
    on_tap: Rc<dyn Fn()>,
}

impl Component for SegmentTab {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        attach_tap_handler(ctx, Rc::clone(&self.on_tap));
        WidgetNode::container(vec![
            WidgetNode::text(self.label.clone()).with_style(self.text_style.clone()),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            padding: Some(Insets::new(Space::XS, Space::MD, Space::XS, Space::MD)),
            corner_radius: Some(Radius::PILL),
            background_color: self.bg,
            box_shadow: self.shadow,
            flex_shrink: Some(0.0),
            cursor: Some(CursorShape::Pointer),
            transition: Some(Motion::PRESS_FEEDBACK),
            states: Some(Box::new(StateStyle {
                pressed: Style {
                    opacity: Some(Motion::PRESS_OPACITY),
                    ..Style::empty()
                },
                ..StateStyle::default()
            })),
            ..Style::empty()
        })
    }
}

fn commit_selection(sig: &Signal<usize>, cb: Option<&Rc<dyn Fn(usize)>>, next: usize) {
    if sig.set_if_changed(next)
        && let Some(cb) = cb
    {
        cb(next);
    }
}

impl Component for SegmentedPills {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(!self.options.is_empty());
        let (sig, cb, len) = (self.selected, self.on_change.clone(), self.options.len());
        ctx.on_event(move |event| match event {
            Event::Keyboard(k) => match segment_after_key(sig.get_untracked(), len, &k.key) {
                Some(next) => {
                    commit_selection(&sig, cb.as_ref(), next);
                    EventPropagation::Stop
                }
                None => EventPropagation::Continue,
            },
            _ => EventPropagation::Continue,
        });

        let colors = self.resolve_colors();
        let selected = self.selected.get();
        let segments = (0..self.options.len())
            .map(|i| self.segment(i, i == selected, colors))
            .collect();
        let track = self.style == SegmentStyle::Track;
        let mut node = WidgetNode::container(segments).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: if track { Space::XXS } else { Space::XS },
            })),
            padding: track.then(|| Insets::all(Space::XXS)),
            background_color: track.then_some(colors.track),
            corner_radius: track.then_some(Radius::PILL),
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
