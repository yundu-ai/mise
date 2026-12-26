//! [`QuickActionFan`]: desktop floating trigger that expands into a fanned row of quick action cards.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, OverlaySpec, WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::{Insets, Transform};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Position,
    StackAlign, StackLayout, StateStyle, Style,
};
use ironside_reactivity::Signal;

use super::{ActionButton, TapFn, centered_flex, child_key};
use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, pad_all, soft_shadow, solid_border,
    with_alpha,
};

const TRIGGER_SIZE: f32 = 46.0;
const CARD_WIDTH: f32 = 128.0;
const CARD_HEIGHT: f32 = 148.0;

/// One quick action tile displayed inside a [`QuickActionFan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickAction {
    pub id: String,
    pub glyph: String,
    pub title: String,
    pub description: Option<String>,
}

impl QuickAction {
    /// Creates a quick action card.
    pub fn new(id: impl Into<String>, glyph: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            glyph: glyph.into(),
            title: title.into(),
            description: None,
        }
    }

    /// Adds an optional single-line supporting description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Computes `(offset_y, angle_rad, z_index)` for a card in a horizontal fan spread.
pub fn fan_pose(index: usize, count: usize) -> (f32, f32, i32) {
    if count <= 1 {
        return (0.0, 0.0, 1);
    }
    let mid = (count - 1) as f32 * 0.5;
    let delta = index as f32 - mid;
    let norm = delta / mid;
    let angle = norm * 0.14;
    let offset_y = norm * norm * 16.0;
    let z = (count as i32) - delta.abs().round() as i32;
    (offset_y, angle, z)
}

fn compose_translate_rotate(dx: f32, dy: f32, angle: f32) -> Transform {
    let r = Transform::rotate(angle);
    Transform {
        a: r.a,
        b: r.b,
        c: r.c,
        d: r.d,
        e: dx,
        f: dy,
    }
}

/// Floating circular trigger that opens a frosted scrim and horizontal fan of quick action cards.
pub struct QuickActionFan {
    open: Signal<bool>,
    actions: Vec<QuickAction>,
    focused_index: Option<Signal<usize>>,
    trigger_glyph: String,
    close_glyph: String,
    backdrop_blur: f32,
    on_select: Option<Rc<dyn Fn(String)>>,
    on_dismiss: Option<TapFn>,
    semantic_key: Option<SemanticKey>,
}

impl QuickActionFan {
    /// Creates a quick action fan bound to `open`.
    pub fn new(open: Signal<bool>, actions: Vec<QuickAction>) -> Self {
        Self {
            open,
            actions,
            focused_index: None,
            trigger_glyph: "+".into(),
            close_glyph: "×".into(),
            backdrop_blur: 24.0,
            on_select: None,
            on_dismiss: None,
            semantic_key: None,
        }
    }

    /// Binds an external signal tracking the keyboard-focused action index.
    pub fn focused_index(mut self, index: Signal<usize>) -> Self {
        self.focused_index = Some(index);
        self
    }

    /// Overrides the glyph displayed while collapsed (default `"+"`).
    pub fn trigger_glyph(mut self, glyph: impl Into<String>) -> Self {
        self.trigger_glyph = glyph.into();
        self
    }

    /// Overrides the glyph displayed while expanded (default `"×"`).
    pub fn close_glyph(mut self, glyph: impl Into<String>) -> Self {
        self.close_glyph = glyph.into();
        self
    }

    /// Sets the blur radius applied to the backdrop scrim (default `24.0`).
    pub fn backdrop_blur(mut self, radius: f32) -> Self {
        if radius.is_finite() {
            self.backdrop_blur = radius.max(0.0);
        }
        self
    }

    /// Callback invoked with the activated action's `id` after closing the fan.
    pub fn on_select(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Callback invoked when the fan closes without selecting an action.
    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    /// Attaches a base semantic key for the trigger, scrim menu, and action cards.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn dismiss_fn(&self) -> TapFn {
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

    fn round_trigger(
        &self,
        glyph: String,
        bg: Color,
        fg: Color,
        on_tap: TapFn,
        suffix: &str,
    ) -> WidgetNode {
        let is_open = self.open.get();
        let label = if is_open {
            "Close quick actions"
        } else {
            "Open quick actions"
        };
        ActionButton::new(
            label,
            move || {
                WidgetNode::container(vec![WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(22.0),
                    font_weight: Some(FontWeight::Medium),
                    color: Some(fg),
                    ..Style::empty()
                })])
                .with_style(Style {
                    layout: Some(centered_flex(FlexDirection::Row, 0.0)),
                    width: Some(TRIGGER_SIZE),
                    height: Some(TRIGGER_SIZE),
                    corner_radius: Some(Radius::PILL),
                    background_color: Some(bg),
                    box_shadow: Some(soft_shadow(6.0, 16.0, 56)),
                    cursor: Some(CursorShape::Pointer),
                    transition: Some(Motion::SPRING),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            transform: Some(Transform::scale(1.05, 1.05)),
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
            on_tap,
        )
        .expanded(is_open)
        .key(child_key(self.semantic_key.as_ref(), suffix))
        .into_node()
    }

    fn action_card(&self, index: usize, action: &QuickAction, is_focused: bool) -> WidgetNode {
        let tokens = active_tokens();
        let (offset_y, angle, z_index) = fan_pose(index, self.actions.len());
        let rise = if is_focused { -8.0 } else { 0.0 };
        let base_transform = compose_translate_rotate(0.0, offset_y + rise, angle);
        let bg = if is_focused {
            tokens.surface_popup
        } else {
            with_alpha(tokens.surface_control, 232)
        };
        let border = if is_focused {
            solid_border(1.5, tokens.border_focus)
        } else {
            hairline_border(tokens, 110)
        };
        let glyph = action.glyph.clone();
        let title = action.title.clone();
        let description = action.description.clone();
        let id = action.id.clone();
        let open = self.open.clone();
        let on_select = self.on_select.clone();
        let tap: TapFn = Rc::new(move || {
            open.set(false);
            if let Some(cb) = &on_select {
                cb(id.clone());
            }
        });

        ActionButton::new(
            action.title.clone(),
            move || {
                let mut content = vec![
                    WidgetNode::text(glyph.clone()).with_style(Style {
                        font_size: Some(22.0),
                        color: Some(tokens.accent_primary),
                        ..Style::empty()
                    }),
                    WidgetNode::text(title.clone()).with_style(Style {
                        font_size: Some(14.0),
                        font_weight: Some(FontWeight::SemiBold),
                        color: Some(tokens.text_title),
                        ..Style::empty()
                    }),
                ];
                if let Some(desc) = &description {
                    content.push(WidgetNode::text(desc.clone()).with_style(Style {
                        font_size: Some(11.0),
                        line_height: Some(1.25),
                        color: Some(tokens.text_muted),
                        ..Style::empty()
                    }));
                }

                let top_icon = content.remove(0);
                let footer = WidgetNode::container(content).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        main_align: FlexAlign::End,
                        cross_align: FlexAlign::Start,
                        gap: Spacing::XXS,
                    })),
                    ..Style::empty()
                });

                WidgetNode::container(vec![top_icon, footer]).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        main_align: FlexAlign::SpaceBetween,
                        cross_align: FlexAlign::Start,
                        gap: Spacing::XS,
                    })),
                    width: Some(CARD_WIDTH),
                    height: Some(CARD_HEIGHT),
                    padding: Some(pad_all(Spacing::SM + 2.0)),
                    corner_radius: Some(Radius::LG),
                    background_color: Some(bg),
                    border: Some(border),
                    box_shadow: Some(soft_shadow(
                        if is_focused { 16.0 } else { 10.0 },
                        if is_focused { 28.0 } else { 20.0 },
                        if is_focused { 66 } else { 42 },
                    )),
                    z_index: Some(if is_focused { z_index + 10 } else { z_index }),
                    transform: Some(base_transform),
                    transition: Some(Motion::MOMENTUM),
                    cursor: Some(CursorShape::Pointer),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            background_color: Some(tokens.surface_popup),
                            transform: Some(compose_translate_rotate(0.0, offset_y - 10.0, 0.0)),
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
        .role(SemanticRole::MenuItem)
        .selected(is_focused)
        .key(child_key(
            self.semantic_key.as_ref(),
            &format!("action-{}", action.id),
        ))
        .into_node()
    }
}

impl Component for QuickActionFan {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let focus = self
            .focused_index
            .clone()
            .unwrap_or_else(|| ctx.use_state("fan_focus", || Signal::new(0usize)));
        let count = self.actions.len();
        let dismiss = self.dismiss_fn();
        let on_esc = Rc::clone(&dismiss);
        let open_sig = self.open.clone();
        let focus_ev = focus.clone();
        let action_ids: Vec<String> = self.actions.iter().map(|a| a.id.clone()).collect();
        let on_select_ev = self.on_select.clone();

        ctx.on_event(move |event| {
            if !open_sig.get() {
                return EventPropagation::Continue;
            }
            match event {
                Event::Dismiss(_) => {
                    on_esc();
                    EventPropagation::Stop
                }
                Event::Keyboard(k) => match k.key {
                    Key::Escape => {
                        on_esc();
                        EventPropagation::Stop
                    }
                    Key::ArrowLeft if count > 0 => {
                        let cur = focus_ev.get() % count;
                        focus_ev.set(if cur == 0 { count - 1 } else { cur - 1 });
                        EventPropagation::Stop
                    }
                    Key::ArrowRight if count > 0 => {
                        focus_ev.set((focus_ev.get() + 1) % count);
                        EventPropagation::Stop
                    }
                    Key::Enter | Key::Space if count > 0 => {
                        let idx = focus_ev.get() % count;
                        open_sig.set(false);
                        if let Some(cb) = &on_select_ev {
                            cb(action_ids[idx].clone());
                        }
                        EventPropagation::Stop
                    }
                    _ => EventPropagation::Continue,
                },
                _ => EventPropagation::Continue,
            }
        });

        let tokens = active_tokens();
        if !self.open.get() {
            let open = self.open.clone();
            let tap: TapFn = Rc::new(move || open.set(true));
            return self.round_trigger(
                self.trigger_glyph.clone(),
                tokens.surface_popup,
                tokens.text_primary,
                tap,
                "trigger",
            );
        }

        let current_focus = if count == 0 { 0 } else { focus.get() % count };
        let close = self.round_trigger(
            self.close_glyph.clone(),
            tokens.text_primary,
            tokens.surface_canvas,
            Rc::clone(&dismiss),
            "close",
        );
        let cards: Vec<WidgetNode> = self
            .actions
            .iter()
            .enumerate()
            .map(|(i, action)| self.action_card(i, action, i == current_focus))
            .collect();
        let fan_row = WidgetNode::container(cards).with_style(Style {
            layout: Some(centered_flex(FlexDirection::Row, Spacing::SM)),
            padding: Some(Insets::new(
                Spacing::MD,
                Spacing::MD,
                Spacing::LG,
                Spacing::MD,
            )),
            ..Style::empty()
        });
        let panel = WidgetNode::container(vec![close, fan_row]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: Spacing::LG,
            })),
            ..Style::empty()
        });

        let scrim_bg = with_alpha(tokens.surface_canvas, 148);
        let blur = self.backdrop_blur;
        let mut scrim = ActionButton::new(
            "Dismiss quick actions",
            move || {
                WidgetNode::container(Vec::new()).with_style(Style {
                    width_percent: Some(100.0),
                    height_percent: Some(100.0),
                    background_color: Some(scrim_bg),
                    backdrop_blur: Some(blur),
                    ..Style::empty()
                })
            },
            dismiss,
        )
        .into_node()
        .with_style(Style {
            position: Some(Position::Absolute),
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
            layout: Some(LayoutMode::Stack(StackLayout {
                align: StackAlign::Center,
            })),
            width_percent: Some(100.0),
            height_percent: Some(100.0),
            ..Style::empty()
        });
        let placeholder = WidgetNode::container(Vec::new()).with_style(Style {
            width: Some(TRIGGER_SIZE),
            height: Some(TRIGGER_SIZE),
            ..Style::empty()
        });
        WidgetNode::container(vec![
            placeholder,
            WidgetNode::overlay(OverlaySpec::modal().with_backdrop(None), layer),
        ])
    }
}
