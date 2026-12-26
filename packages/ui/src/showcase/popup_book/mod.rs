//! [`PopupBookCarousel`]: isometric 3D origami popup-book carousel rendered with vector geometry.

mod geometry;

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Transform;
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorGraphicData};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, StateStyle,
    Style,
};
use ironside_core::text::TextAlign;
use ironside_reactivity::Signal;

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, pad_xy, soft_shadow, with_alpha,
};

use self::geometry::{build_scene_vector, clamp_fold};

/// Single room scene displayed inside a [`PopupBookCarousel`].
#[derive(Debug, Clone, PartialEq)]
pub struct PopupScene {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub model_asset: Option<String>,
    pub wall_left: Color,
    pub wall_right: Color,
    pub floor: Color,
    pub accent: Color,
}

impl PopupScene {
    /// Creates a popup-book scene with wall, floor, and accent palette colors.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        wall_left: Color,
        wall_right: Color,
        floor: Color,
        accent: Color,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            model_asset: None,
            wall_left,
            wall_right,
            floor,
            accent,
        }
    }

    /// Sets an optional subtitle shown below the scene title.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Associates an optional 3D asset reference (e.g. `"assets/models/popup_book.glb"`).
    pub fn model_asset(mut self, asset: impl Into<String>) -> Self {
        self.model_asset = Some(asset.into());
        self
    }
}

fn caption_text(
    text: impl Into<String>,
    size: f32,
    weight: FontWeight,
    color: Color,
) -> WidgetNode {
    WidgetNode::text(text).with_style(Style {
        font_size: Some(size),
        font_weight: Some(weight),
        color: Some(color),
        text_align: Some(TextAlign::Center),
        ..Style::empty()
    })
}

fn center_flex(direction: FlexDirection, gap: f32) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction,
        main_align: FlexAlign::Center,
        cross_align: FlexAlign::Center,
        gap,
    }))
}

struct ArrowButton {
    glyph: &'static str,
    label: &'static str,
    on_tap: Rc<dyn Fn()>,
    key: Option<SemanticKey>,
}

impl Component for ArrowButton {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let on_tap = Rc::clone(&self.on_tap);
        ctx.on_event(move |event| {
            let fire = match event {
                Event::Pointer(p) => {
                    p.kind == PointerEventKind::Down && p.button == PointerButton::Left
                }
                Event::Keyboard(k) => matches!(k.key, Key::Enter | Key::Space),
                _ => false,
            };
            if fire {
                on_tap();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let tokens = active_tokens();
        let node = WidgetNode::container(vec![WidgetNode::text(self.glyph).with_style(Style {
            font_size: Some(22.0),
            font_weight: Some(FontWeight::Medium),
            color: Some(tokens.text_primary),
            ..Style::empty()
        })])
        .with_style(Style {
            layout: center_flex(FlexDirection::Row, 0.0),
            width: Some(42.0),
            height: Some(42.0),
            corner_radius: Some(Radius::PILL),
            background_color: Some(with_alpha(tokens.surface_popup, 210)),
            backdrop_blur: Some(16.0),
            border: Some(hairline_border(tokens, 110)),
            box_shadow: Some(soft_shadow(4.0, 14.0, 38)),
            cursor: Some(CursorShape::Pointer),
            transition: Some(Motion::PRESS),
            flex_shrink: Some(0.0),
            states: Some(Box::new(StateStyle {
                hovered: Style {
                    transform: Some(Transform::scale(1.06, 1.06)),
                    ..Style::empty()
                },
                pressed: Style {
                    transform: Some(Transform::scale(Motion::PRESS_SCALE, Motion::PRESS_SCALE)),
                    ..Style::empty()
                },
                ..StateStyle::default()
            })),
            ..Style::empty()
        });
        match &self.key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Button).with_label(self.label),
            ),
            None => node,
        }
    }
}

/// Interactive carousel of isometric origami popup-book scenes with keyboard and arrow navigation.
pub struct PopupBookCarousel {
    scenes: Vec<PopupScene>,
    current: Signal<usize>,
    fold_angle: f32,
    width: f32,
    height: f32,
    on_change: Option<Rc<dyn Fn(usize)>>,
    semantic_key: Option<SemanticKey>,
}

impl PopupBookCarousel {
    /// Creates a popup-book carousel bound to `current`.
    pub fn new(scenes: Vec<PopupScene>, current: Signal<usize>) -> Self {
        Self {
            scenes,
            current,
            fold_angle: 1.0,
            width: 520.0,
            height: 340.0,
            on_change: None,
            semantic_key: None,
        }
    }

    /// Sets book fold openness (`0.0` = closed, `1.0` = fully open).
    pub fn fold_angle(mut self, angle: f32) -> Self {
        self.fold_angle = clamp_fold(angle);
        self
    }

    /// Overrides the viewport size of the isometric vector illustration.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        if width.is_finite() && height.is_finite() {
            self.width = width.max(200.0);
            self.height = height.max(160.0);
        }
        self
    }

    /// Callback invoked with the new scene index on arrow button or key navigation.
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Attaches a base semantic key for the carousel figure and arrow buttons.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Renders `scene` into an isometric `VectorGraphicData` scene respecting `fold_angle`.
    pub fn build_vector_data(&self, scene: &PopupScene) -> VectorGraphicData {
        build_scene_vector(scene, self.fold_angle, self.width, self.height)
    }

    fn shift_handler(&self, step: isize) -> Rc<dyn Fn()> {
        let len = self.scenes.len();
        let current = self.current.clone();
        let on_change = self.on_change.clone();
        Rc::new(move || {
            if len == 0 {
                return;
            }
            let cur = (current.get() % len) as isize;
            let next = (cur + step).rem_euclid(len as isize) as usize;
            current.set(next);
            if let Some(cb) = &on_change {
                cb(next);
            }
        })
    }

    fn arrow(
        &self,
        glyph: &'static str,
        label: &'static str,
        suffix: &str,
        on_tap: Rc<dyn Fn()>,
    ) -> WidgetNode {
        WidgetNode::component(ArrowButton {
            glyph,
            label,
            on_tap,
            key: self
                .semantic_key
                .as_ref()
                .and_then(|k| SemanticKey::new(format!("{}/{suffix}", k.as_str())).ok()),
        })
    }
}

impl Component for PopupBookCarousel {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let prev = self.shift_handler(-1);
        let next = self.shift_handler(1);
        let (prev_k, next_k) = (Rc::clone(&prev), Rc::clone(&next));
        ctx.on_event(move |event| match event {
            Event::Keyboard(k) if k.key == Key::ArrowLeft => {
                prev_k();
                EventPropagation::Stop
            }
            Event::Keyboard(k) if k.key == Key::ArrowRight => {
                next_k();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });

        let tokens = active_tokens();
        if self.scenes.is_empty() {
            return WidgetNode::empty();
        }
        let active_idx = self.current.get() % self.scenes.len();
        let scene = &self.scenes[active_idx];
        let art =
            WidgetNode::vector_graphic(Arc::new(self.build_vector_data(scene))).with_style(Style {
                width: Some(self.width),
                height: Some(self.height),
                flex_shrink: Some(1.0),
                ..Style::empty()
            });
        let stage = WidgetNode::container(vec![
            self.arrow("‹", "Previous scene", "prev", prev),
            art,
            self.arrow("›", "Next scene", "next", next),
        ])
        .with_style(Style {
            layout: center_flex(FlexDirection::Row, Spacing::MD),
            width_percent: Some(100.0),
            ..Style::empty()
        });

        let dots: Vec<WidgetNode> = (0..self.scenes.len())
            .map(|i| {
                let on = i == active_idx;
                let bg = if on {
                    scene.accent
                } else {
                    with_alpha(tokens.text_muted, 90)
                };
                WidgetNode::container(Vec::new()).with_style(Style {
                    width: Some(if on { 18.0 } else { 6.0 }),
                    height: Some(6.0),
                    corner_radius: Some(Radius::PILL),
                    background_color: Some(bg),
                    transition: Some(Motion::SPRING),
                    ..Style::empty()
                })
            })
            .collect();

        let mut caption_items = vec![caption_text(
            scene.title.clone(),
            18.0,
            FontWeight::SemiBold,
            tokens.text_title,
        )];
        if let Some(sub) = &scene.subtitle {
            caption_items.push(caption_text(
                sub.clone(),
                13.0,
                FontWeight::Normal,
                tokens.text_muted,
            ));
        }
        if let Some(asset) = &scene.model_asset {
            let chip = WidgetNode::container(vec![caption_text(
                asset.clone(),
                11.0,
                FontWeight::Normal,
                tokens.text_muted,
            )])
            .with_style(Style {
                padding: Some(pad_xy(Spacing::XS, 3.0)),
                corner_radius: Some(Radius::PILL),
                background_color: Some(with_alpha(tokens.surface_control, 160)),
                border: Some(hairline_border(tokens, 80)),
                ..Style::empty()
            });
            caption_items.push(chip);
        }
        caption_items.push(WidgetNode::container(dots).with_style(Style {
            layout: center_flex(FlexDirection::Row, 6.0),
            ..Style::empty()
        }));

        let caption = WidgetNode::container(caption_items).with_style(Style {
            layout: center_flex(FlexDirection::Column, Spacing::XXS + 2.0),
            ..Style::empty()
        });
        let mut root = WidgetNode::container(vec![stage, caption]).with_style(Style {
            layout: center_flex(FlexDirection::Column, Spacing::MD),
            width_percent: Some(100.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            root = root.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Figure)
                    .with_label(scene.title.clone())
                    .with_value(format!("{} / {}", active_idx + 1, self.scenes.len())),
            );
        }
        root
    }
}
