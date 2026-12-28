//! Dark-styled catalog item cards, expanding [`QuantityStepper`], and [`FilterPillBar`].

mod stepper;

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState, VectorGraphicData};
use ironside_core::style::{
    Color, FlexAlign, FontWeight, LayoutMode, Overflow, Position, StackLayout, Style,
};
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, I18nContext};

use crate::cards::{Tap, child_key, column, dot, positive, rect_prim, row, text_node};
use crate::theme::{
    Motion, Radius, Spacing, active_tokens, pad_all, pad_xy, soft_shadow, solid_border, with_alpha,
};

pub use stepper::QuantityStepper;

/// Horizontal scrollable bar of clickable filter pills bound to `Signal<usize>`.
pub struct FilterPillBar {
    options: Vec<String>,
    selected: Signal<usize>,
    i18n: I18nContext,
    accent: Option<Color>,
    on_change: Option<Rc<dyn Fn(usize)>>,
    semantic_key: Option<SemanticKey>,
}

impl FilterPillBar {
    pub fn new(options: Vec<String>, selected: Signal<usize>) -> Self {
        Self {
            options,
            selected,
            i18n: I18nContext::new(AppLocale::ZhCn),
            accent: None,
            on_change: None,
            semantic_key: None,
        }
    }

    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}

impl Component for FilterPillBar {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let len = self.options.len();
        ctx.set_focusable(len > 0);
        let (sig, cb) = (self.selected, self.on_change.clone());
        ctx.on_event(move |event| {
            let Event::Keyboard(k) = event else {
                return EventPropagation::Continue;
            };
            if len == 0 {
                return EventPropagation::Continue;
            }
            let cur = sig.get_untracked().min(len - 1);
            let next = match k.key {
                Key::ArrowRight => (cur + 1).min(len - 1),
                Key::ArrowLeft => cur.saturating_sub(1),
                Key::Home => 0,
                Key::End => len - 1,
                _ => return EventPropagation::Continue,
            };
            if sig.set_if_changed(next)
                && let Some(cb) = &cb
            {
                cb(next);
            }
            EventPropagation::Stop
        });

        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let active_idx = if len == 0 {
            0
        } else {
            self.selected.get().min(len - 1)
        };
        let pills = self
            .options
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let active = i == active_idx;
                let bg = if active {
                    accent
                } else {
                    Color::rgba(255, 255, 255, 20)
                };
                let fg = if active {
                    t.text_on_accent
                } else {
                    Color::rgba(241, 245, 249, 200)
                };
                let (sig, cb) = (self.selected, self.on_change.clone());
                let on_tap: Rc<dyn Fn()> = Rc::new(move || {
                    if sig.set_if_changed(i)
                        && let Some(cb) = &cb
                    {
                        cb(i);
                    }
                });
                let sem = self
                    .semantic_key
                    .as_ref()
                    .and_then(|k| child_key(k, i))
                    .map(|k| {
                        WidgetSemantics::new(k, SemanticRole::Tab)
                            .with_label(label.clone())
                            .with_state(SemanticState {
                                selected: active,
                                ..SemanticState::default()
                            })
                    });
                let text = label.clone();
                WidgetNode::component(
                    Tap::new(
                        move || {
                            text_node(
                                text.clone(),
                                12.0,
                                if active {
                                    FontWeight::SemiBold
                                } else {
                                    FontWeight::Medium
                                },
                                fg,
                            )
                        },
                        Some(on_tap),
                        Style {
                            layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                            min_height: Some(32.0),
                            padding: Some(pad_xy(Spacing::SM, 6.0)),
                            background_color: Some(bg),
                            corner_radius: Some(Radius::PILL),
                            flex_shrink: Some(0.0),
                            transition: Some(Motion::PRESS),
                            ..Style::empty()
                        },
                    )
                    .semantics(sem),
                )
            })
            .collect();

        let node = WidgetNode::container(pills).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Center, Spacing::XS),
            overflow_x: Some(Overflow::Scroll),
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::TabList)
                    .with_label(self.i18n.t("widget-filter-bar-aria"))
                    .with_value(self.options.get(active_idx).cloned().unwrap_or_default()),
            ),
            None => node,
        }
    }
}

/// Dark product/item card with placeholder art, metadata, price, and embedded [`QuantityStepper`].
pub struct CatalogItemCard {
    title: String,
    spec: String,
    price: String,
    icon_tag: Option<String>,
    badge: Option<String>,
    count: Signal<u32>,
    max_qty: u32,
    width: f32,
    i18n: I18nContext,
    accent: Option<Color>,
    surface: Option<Color>,
    on_add: Option<Rc<dyn Fn(u32)>>,
    on_change: Option<Rc<dyn Fn(u32)>>,
    semantic_key: Option<SemanticKey>,
}

impl CatalogItemCard {
    pub fn new(
        title: impl Into<String>,
        spec: impl Into<String>,
        price: impl Into<String>,
        count: Signal<u32>,
    ) -> Self {
        Self {
            title: title.into(),
            spec: spec.into(),
            price: price.into(),
            icon_tag: None,
            badge: None,
            count,
            max_qty: 99,
            width: 184.0,
            i18n: I18nContext::new(AppLocale::ZhCn),
            accent: None,
            surface: None,
            on_add: None,
            on_change: None,
            semantic_key: None,
        }
    }

    pub fn icon_tag(mut self, tag: impl Into<String>) -> Self {
        self.icon_tag = Some(tag.into());
        self
    }
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn max_qty(mut self, max: u32) -> Self {
        self.max_qty = max.max(1);
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = positive(width, 184.0);
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
    pub fn surface(mut self, color: Color) -> Self {
        self.surface = Some(color);
        self
    }
    pub fn on_add(mut self, f: impl Fn(u32) + 'static) -> Self {
        self.on_add = Some(Rc::new(f));
        self
    }
    pub fn on_change(mut self, f: impl Fn(u32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn placeholder_art(w: f32, h: f32, accent: Color) -> VectorGraphicData {
        VectorGraphicData {
            title: "Item Placeholder".into(),
            description: None,
            view_box: [0.0, 0.0, w, h],
            primitives: vec![
                rect_prim(
                    0.0,
                    0.0,
                    w,
                    h,
                    10.0,
                    Some(with_alpha(accent, 22)),
                    None,
                    "bg",
                ),
                dot(w * 0.5, h * 0.52, h * 0.34, with_alpha(accent, 52), "halo"),
                dot(w * 0.5, h * 0.52, h * 0.2, with_alpha(accent, 110), "core"),
            ],
        }
    }
}

impl Component for CatalogItemCard {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let bg = self.surface.unwrap_or(Color::rgb(24, 24, 28));
        let (art_w, art_h) = ((self.width - Spacing::SM * 2.0).max(80.0), 96.0);

        let mut hero_children = vec![
            WidgetNode::vector_graphic(Arc::new(Self::placeholder_art(art_w, art_h, accent)))
                .with_style(Style {
                    width_percent: Some(100.0),
                    height: Some(art_h),
                    ..Style::empty()
                }),
        ];
        if let Some(tag) = &self.icon_tag {
            hero_children.push(
                WidgetNode::container(vec![text_node(
                    tag.clone(),
                    16.0,
                    FontWeight::Bold,
                    Color::white(),
                )])
                .with_style(Style {
                    position: Some(Position::Absolute),
                    layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                    width_percent: Some(100.0),
                    height: Some(art_h),
                    ..Style::empty()
                }),
            );
        }
        if let Some(badge) = &self.badge {
            hero_children.push(
                WidgetNode::container(vec![text_node(
                    badge.clone(),
                    10.0,
                    FontWeight::SemiBold,
                    t.text_on_accent,
                )])
                .with_style(Style {
                    position: Some(Position::Absolute),
                    padding: Some(pad_xy(Spacing::XS, 3.0)),
                    margin: Some(pad_all(Spacing::XS)),
                    background_color: Some(accent),
                    corner_radius: Some(Radius::PILL),
                    ..Style::empty()
                }),
            );
        }

        let hero = WidgetNode::container(hero_children).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            width_percent: Some(100.0),
            height: Some(art_h),
            corner_radius: Some(Radius::MD),
            overflow: Some(Overflow::Clip),
            ..Style::empty()
        });
        let mut stepper = QuantityStepper::new(self.count)
            .locale(&self.i18n)
            .max(self.max_qty)
            .accent(accent)
            .on_add_opt(self.on_add.clone());
        if let Some(cb) = &self.on_change {
            let cb = cb.clone();
            stepper = stepper.on_change(move |v| cb(v));
        }
        if let Some(k) = self.semantic_key.as_ref().and_then(|k| child_key(k, "qty")) {
            stepper = stepper.semantic_key(k);
        }

        let bottom = WidgetNode::container(vec![
            text_node(self.price.clone(), 16.0, FontWeight::Bold, Color::white()),
            WidgetNode::component(stepper),
        ])
        .with_style(Style {
            layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::XS),
            ..Style::empty()
        });

        let node = WidgetNode::container(vec![
            hero,
            WidgetNode::container(vec![
                text_node(
                    self.title.clone(),
                    14.0,
                    FontWeight::SemiBold,
                    Color::white(),
                ),
                text_node(
                    self.spec.clone(),
                    11.0,
                    FontWeight::Normal,
                    Color::rgba(203, 213, 225, 200),
                ),
            ])
            .with_style(Style {
                layout: column(FlexAlign::Start, FlexAlign::Stretch, 2.0),
                ..Style::empty()
            }),
            bottom,
        ])
        .with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM),
            width: Some(self.width),
            padding: Some(pad_all(Spacing::SM)),
            background_color: Some(bg),
            border: Some(solid_border(1.0, Color::rgba(255, 255, 255, 28))),
            corner_radius: Some(Radius::LG),
            box_shadow: Some(soft_shadow(8.0, 22.0, 48)),
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Article)
                    .with_label(self.title.clone())
                    .with_value(self.price.clone()),
            ),
            None => node,
        }
    }
}
