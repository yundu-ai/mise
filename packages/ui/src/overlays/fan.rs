//! [`ActionFan`]: a `+` trigger that blurs the screen and fans out a row of square action tiles.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, OverlaySpec, WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::{Insets, Transform};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, StateStyle,
    Style, StyleTransition, TransitionEasing,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::paint::{centered, soft_shadow, with_alpha};
use super::stagger::{stagger_ease, stagger_offset};
use super::tap::{Callback, Tap, child_key};
use crate::vector::unit;

/// One tile of an [`ActionFan`].
#[derive(Clone)]
pub struct FanAction {
    /// Short icon glyph drawn in the tile's top-left corner (e.g. `"→"`).
    pub glyph: String,
    /// Title shown at the bottom of the tile; use `\n` for an explicit two-line break.
    pub title: String,
    /// Invoked after the fan closes when this tile is activated.
    pub on_tap: Rc<dyn Fn()>,
}

impl FanAction {
    /// Creates an action tile.
    pub fn new(
        glyph: impl Into<String>,
        title: impl Into<String>,
        on_tap: impl Fn() + 'static,
    ) -> Self {
        Self {
            glyph: glyph.into(),
            title: title.into(),
            on_tap: Rc::new(on_tap),
        }
    }
}

/// `+` trigger that opens a blurred full-screen scrim with a staggered row of action tiles;
/// the trigger turns into `×`, and Escape / scrim tap / `×` closes it.
pub struct ActionFan {
    open: Signal<bool>,
    actions: Vec<FanAction>,
    backdrop_blur: f32,
    tile_size: f32,
    progress: f32,
    scrim: Option<Color>,
    tile_color: Option<Color>,
    tile_hover_color: Option<Color>,
    on_dismiss: Option<Callback>,
    semantic_key: Option<SemanticKey>,
}

impl ActionFan {
    /// Fan driven by `open`, showing `actions` left to right.
    pub fn new(open: Signal<bool>, actions: Vec<FanAction>) -> Self {
        Self {
            open,
            actions,
            backdrop_blur: 24.0,
            tile_size: 88.0,
            progress: 1.0,
            scrim: None,
            tile_color: None,
            tile_hover_color: None,
            on_dismiss: None,
            semantic_key: None,
        }
    }

    /// Blur radius applied to content behind the scrim (default `24`).
    pub fn backdrop_blur(mut self, radius: f32) -> Self {
        if radius.is_finite() {
            self.backdrop_blur = radius.max(0.0);
        }
        self
    }

    /// Tile width in px (height is `1.25 ×` width; default `88`, min `64`).
    pub fn tile_size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.tile_size = size.max(64.0);
        }
        self
    }

    /// Host-driven open animation progress (`0.0..=1.0`, default `1.0` = settled).
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = unit(progress);
        self
    }

    /// Scrim tint drawn over the blurred background.
    pub fn scrim_color(mut self, color: Color) -> Self {
        self.scrim = Some(color);
        self
    }

    /// Resting tile background.
    pub fn tile_color(mut self, color: Color) -> Self {
        self.tile_color = Some(color);
        self
    }

    /// Hovered tile background (default white).
    pub fn tile_hover_color(mut self, color: Color) -> Self {
        self.tile_hover_color = Some(color);
        self
    }

    /// Called whenever the fan closes without choosing an action.
    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn dismiss_callback(&self) -> Callback {
        let open = self.open.clone();
        let on_dismiss = self.on_dismiss.clone();
        Rc::new(move || {
            if open.get() {
                open.set(false);
                if let Some(cb) = &on_dismiss {
                    cb();
                }
            }
        })
    }

    fn round_button(
        &self,
        glyph: &str,
        bg: Color,
        fg: Color,
        on_tap: Callback,
        key: &str,
    ) -> WidgetNode {
        let glyph = glyph.to_owned();
        let label = if glyph == "+" {
            "Open actions"
        } else {
            "Close actions"
        };
        Tap::node(
            label,
            move || {
                WidgetNode::container(vec![WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(20.0),
                    color: Some(fg),
                    ..Style::empty()
                })])
                .with_style(Style {
                    layout: Some(centered(FlexDirection::Row, 0.0)),
                    width: Some(44.0),
                    height: Some(44.0),
                    corner_radius: Some(22.0),
                    background_color: Some(bg),
                    cursor: Some(CursorShape::Pointer),
                    flex_shrink: Some(0.0),
                    box_shadow: Some(soft_shadow(4.0, 12.0, 40)),
                    ..Style::empty()
                })
            },
            on_tap,
        )
        .key(child_key(self.semantic_key.as_ref(), key))
        .into_node()
    }

    fn tile(&self, index: usize, action: &FanAction) -> WidgetNode {
        let tokens = current_theme_tokens();
        let bg = self
            .tile_color
            .unwrap_or_else(|| with_alpha(tokens.surface_control, 220));
        let hover = self.tile_hover_color.unwrap_or(Color::white());
        let (dx, dy) = stagger_offset(index, self.actions.len(), self.progress);
        let opacity = stagger_ease(index, self.actions.len(), self.progress);
        let (w, glyph, title) = (self.tile_size, action.glyph.clone(), action.title.clone());
        let fg = tokens.text_primary;
        let open = self.open.clone();
        let user_tap = Rc::clone(&action.on_tap);
        let on_tap: Callback = Rc::new(move || {
            open.set(false);
            user_tap();
        });
        Tap::node(
            action.title.replace('\n', " "),
            move || {
                let glyph_node = WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(15.0),
                    color: Some(fg),
                    ..Style::empty()
                });
                let title_node = WidgetNode::text(title.clone()).with_style(Style {
                    font_size: Some(14.0),
                    font_weight: Some(FontWeight::Medium),
                    line_height: Some(1.15),
                    color: Some(fg),
                    ..Style::empty()
                });
                WidgetNode::container(vec![glyph_node, title_node]).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        main_align: FlexAlign::SpaceBetween,
                        cross_align: FlexAlign::Start,
                        gap: 0.0,
                    })),
                    width: Some(w),
                    height: Some(w * 1.25),
                    padding: Some(Insets::all(12.0)),
                    corner_radius: Some(14.0),
                    background_color: Some(bg),
                    opacity: Some(opacity),
                    transform: Some(Transform::translate(dx, dy)),
                    transition: Some(StyleTransition::new(
                        220 + 40 * index as u32,
                        TransitionEasing::EaseOut,
                    )),
                    cursor: Some(CursorShape::Pointer),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            background_color: Some(hover),
                            transform: Some(Transform::translate(dx, dy - 3.0)),
                            box_shadow: Some(soft_shadow(8.0, 20.0, 36)),
                            ..Style::empty()
                        },
                        pressed: Style {
                            background_color: Some(hover),
                            transform: Some(Transform::scale(0.97, 0.97)),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            on_tap,
        )
        .key(child_key(
            self.semantic_key.as_ref(),
            &format!("action-{index}"),
        ))
        .into_node()
    }
}

impl Component for ActionFan {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let dismiss = self.dismiss_callback();
        let on_key = Rc::clone(&dismiss);
        let open_sig = self.open.clone();
        ctx.on_event(move |event| match event {
            Event::Dismiss(_) if open_sig.get() => {
                on_key();
                EventPropagation::Stop
            }
            Event::Keyboard(k) if k.key == Key::Escape && open_sig.get() => {
                on_key();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });

        let tokens = current_theme_tokens();
        if !self.open.get() {
            let open = self.open.clone();
            let trigger: Callback = Rc::new(move || open.set(true));
            return self.round_button(
                "+",
                tokens.surface_popup,
                tokens.text_primary,
                trigger,
                "trigger",
            );
        }

        let close = self.round_button(
            "×",
            tokens.text_primary,
            tokens.surface_popup,
            Rc::clone(&dismiss),
            "close",
        );
        let tiles: Vec<WidgetNode> = self
            .actions
            .iter()
            .enumerate()
            .map(|(i, a)| self.tile(i, a))
            .collect();
        let row = WidgetNode::container(tiles).with_style(Style {
            layout: Some(centered(FlexDirection::Row, 10.0)),
            ..Style::empty()
        });
        let panel = WidgetNode::container(vec![close, row]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: 24.0,
            })),
            padding: Some(Insets::new(24.0, 16.0, 24.0, 16.0)),
            ..Style::empty()
        });
        let scrim_color = self
            .scrim
            .unwrap_or_else(|| with_alpha(tokens.surface_canvas, 150));
        let blur = self.backdrop_blur;
        let mut scrim = Tap::node(
            "Dismiss",
            move || {
                WidgetNode::container(Vec::new()).with_style(Style {
                    width_percent: Some(100.0),
                    height_percent: Some(100.0),
                    background_color: Some(scrim_color),
                    backdrop_blur: Some(blur),
                    ..Style::empty()
                })
            },
            dismiss,
        )
        .into_node()
        .with_style(Style {
            position: Some(ironside_core::style::Position::Absolute),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            scrim = scrim.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Menu).with_state(SemanticState {
                    expanded: Some(true),
                    modal: true,
                    ..SemanticState::default()
                }),
            );
        }
        let layer = WidgetNode::container(vec![scrim, panel]).with_style(Style {
            layout: Some(LayoutMode::Stack(ironside_core::style::StackLayout {
                align: ironside_core::style::StackAlign::TopCenter,
            })),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        });
        let spacer = WidgetNode::container(Vec::new()).with_style(Style {
            width: Some(44.0),
            height: Some(44.0),
            ..Style::empty()
        });
        WidgetNode::container(vec![
            spacer,
            WidgetNode::overlay(OverlaySpec::modal().with_backdrop(None), layer),
        ])
    }
}
