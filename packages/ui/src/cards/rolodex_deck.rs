//! [`RolodexCardDeck`]: vertical rolodex deck where the active card expands to full detail and
//! neighboring entries collapse into compact summary capsules.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, ScrollDelta, WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, pad_xy, soft_shadow, solid_border,
    with_alpha,
};

use super::{TOUCH_MIN, Tap, child_key, column, positive, row, text_node};

/// Single entry inside a [`RolodexCardDeck`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RolodexEntry {
    pub id: String,
    pub icon_tag: String,
    pub title: String,
    pub summary: String,
    pub detail_rows: Vec<(String, String)>,
    pub badge: Option<String>,
    pub accent: Option<Color>,
}

impl RolodexEntry {
    /// Creates an entry with `id`, short `icon_tag`, `title`, and collapsed `summary`.
    pub fn new(
        id: impl Into<String>,
        icon_tag: impl Into<String>,
        title: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            icon_tag: icon_tag.into(),
            title: title.into(),
            summary: summary.into(),
            detail_rows: Vec::new(),
            badge: None,
            accent: None,
        }
    }

    pub fn detail(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.detail_rows.push((label.into(), value.into()));
        self
    }

    pub fn details(mut self, rows: Vec<(String, String)>) -> Self {
        self.detail_rows = rows;
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
}

/// Steps `current` by `delta` within `0..len` (clamped, no wrap).
pub fn rolodex_step(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let cur = current.min(len - 1) as isize;
    (cur + delta).clamp(0, (len - 1) as isize) as usize
}

/// Maps vertical navigation keys to the next active index inside `0..len`.
pub fn rolodex_key_next(current: usize, len: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        Key::ArrowUp => Some(rolodex_step(current, len, -1)),
        Key::ArrowDown => Some(rolodex_step(current, len, 1)),
        Key::Home => Some(0),
        Key::End => Some(len - 1),
        _ => None,
    }
}

/// Vertical deck of cards with a reactive active index, click-to-focus capsules, wheel stepping,
/// and `ArrowUp` / `ArrowDown` keyboard navigation.
pub struct RolodexCardDeck {
    entries: Vec<RolodexEntry>,
    active: Signal<usize>,
    gap: f32,
    width: Option<f32>,
    on_select: Option<Rc<dyn Fn(usize)>>,
    semantic_key: Option<SemanticKey>,
}

impl RolodexCardDeck {
    /// Deck over `entries`, binding focus state to `active`.
    pub fn new(entries: Vec<RolodexEntry>, active: Signal<usize>) -> Self {
        Self {
            entries,
            active,
            gap: Spacing::XS,
            width: None,
            on_select: None,
            semantic_key: None,
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() {
            self.gap = gap.max(0.0);
        }
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 320.0));
        self
    }

    /// Called whenever the active index changes via click, wheel, or keyboard.
    pub fn on_select(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn build_expanded(&self, index: usize, entry: &RolodexEntry) -> WidgetNode {
        let t = active_tokens();
        let accent = entry.accent.unwrap_or(t.accent_primary);
        let mut head = vec![
            WidgetNode::container(vec![text_node(
                entry.icon_tag.clone(),
                12.0,
                FontWeight::Bold,
                accent,
            )])
            .with_style(Style {
                layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                min_width: Some(30.0),
                height: Some(30.0),
                padding: Some(pad_xy(6.0, 0.0)),
                corner_radius: Some(Radius::PILL),
                background_color: Some(with_alpha(accent, 34)),
                flex_shrink: Some(0.0),
                ..Style::empty()
            }),
            WidgetNode::container(vec![
                text_node(entry.title.clone(), 16.0, FontWeight::Bold, t.text_primary),
                text_node(
                    entry.summary.clone(),
                    12.0,
                    FontWeight::Normal,
                    t.text_muted,
                ),
            ])
            .with_style(Style {
                layout: column(FlexAlign::Start, FlexAlign::Stretch, 2.0),
                flex_grow: Some(1.0),
                ..Style::empty()
            }),
        ];
        if let Some(badge) = &entry.badge {
            head.push(
                WidgetNode::container(vec![text_node(
                    badge.clone(),
                    11.0,
                    FontWeight::SemiBold,
                    t.text_on_accent,
                )])
                .with_style(Style {
                    padding: Some(pad_xy(Spacing::XS, 4.0)),
                    background_color: Some(accent),
                    corner_radius: Some(Radius::PILL),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                }),
            );
        }

        let mut body = vec![WidgetNode::container(head).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Center, Spacing::SM),
            ..Style::empty()
        })];

        if !entry.detail_rows.is_empty() {
            body.push(WidgetNode::container(Vec::new()).with_style(Style {
                height: Some(1.0),
                background_color: Some(with_alpha(t.border_normal, 90)),
                ..Style::empty()
            }));
            let details: Vec<WidgetNode> = entry
                .detail_rows
                .iter()
                .map(|(k, v)| {
                    WidgetNode::container(vec![
                        text_node(k.clone(), 12.0, FontWeight::Normal, t.text_muted),
                        text_node(v.clone(), 13.0, FontWeight::SemiBold, t.text_primary),
                    ])
                    .with_style(Style {
                        layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::SM),
                        ..Style::empty()
                    })
                })
                .collect();
            body.push(WidgetNode::container(details).with_style(Style {
                layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::XS),
                ..Style::empty()
            }));
        }

        let node = WidgetNode::container(body).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM),
            padding: Some(pad_xy(Spacing::MD, Spacing::MD)),
            background_color: Some(t.surface_panel),
            border: Some(solid_border(1.5, with_alpha(accent, 140))),
            corner_radius: Some(Radius::LG),
            box_shadow: Some(soft_shadow(10.0, 24.0, 36)),
            transition: Some(Motion::SPRING),
            ..Style::empty()
        });
        match self.semantic_key.as_ref().and_then(|k| child_key(k, index)) {
            Some(key) => node.semantics(
                WidgetSemantics::new(key, SemanticRole::Article)
                    .with_label(entry.title.clone())
                    .with_value(entry.summary.clone())
                    .with_state(SemanticState {
                        expanded: Some(true),
                        selected: true,
                        ..SemanticState::default()
                    }),
            ),
            None => node,
        }
    }

    fn build_collapsed(&self, index: usize, entry: &RolodexEntry, dist: usize) -> WidgetNode {
        let t = active_tokens();
        let accent = entry.accent.unwrap_or(t.accent_primary);
        let opacity = (1.0 - 0.14 * (dist.saturating_sub(1) as f32)).clamp(0.58, 0.94);
        let (tag, title, summary) = (
            entry.icon_tag.clone(),
            entry.title.clone(),
            entry.summary.clone(),
        );
        let sig = self.active.clone();
        let cb = self.on_select.clone();
        let on_tap: Rc<dyn Fn()> = Rc::new(move || {
            if sig.set_if_changed(index)
                && let Some(cb) = &cb
            {
                cb(index);
            }
        });
        let sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, index))
            .map(|key| {
                WidgetSemantics::new(key, SemanticRole::Button)
                    .with_label(entry.title.clone())
                    .with_value(entry.summary.clone())
                    .with_state(SemanticState {
                        expanded: Some(false),
                        selected: false,
                        ..SemanticState::default()
                    })
            });

        let capsule = Tap::new(
            move || {
                WidgetNode::container(vec![
                    WidgetNode::container(vec![text_node(
                        tag.clone(),
                        11.0,
                        FontWeight::SemiBold,
                        accent,
                    )])
                    .with_style(Style {
                        layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                        min_width: Some(26.0),
                        height: Some(26.0),
                        padding: Some(pad_xy(6.0, 0.0)),
                        corner_radius: Some(Radius::PILL),
                        background_color: Some(with_alpha(accent, 26)),
                        flex_shrink: Some(0.0),
                        ..Style::empty()
                    }),
                    text_node(title.clone(), 13.0, FontWeight::SemiBold, t.text_primary),
                    text_node(summary.clone(), 12.0, FontWeight::Normal, t.text_muted),
                ])
                .with_style(Style {
                    layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::SM),
                    width_percent: Some(100.0),
                    ..Style::empty()
                })
            },
            Some(on_tap),
            Style {
                layout: row(FlexAlign::Start, FlexAlign::Center, 0.0),
                min_height: Some(TOUCH_MIN),
                padding: Some(pad_xy(Spacing::MD, Spacing::XS)),
                background_color: Some(t.surface_control),
                border: Some(hairline_border(t, 80)),
                corner_radius: Some(Radius::PILL),
                opacity: Some(opacity),
                box_shadow: Some(soft_shadow(2.0, 8.0, 18)),
                transition: Some(Motion::SPRING),
                ..Style::empty()
            },
        )
        .semantics(sem);
        WidgetNode::keyed_component(format!("rolodex-{}", entry.id), capsule)
    }
}

impl Component for RolodexCardDeck {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let len = self.entries.len();
        ctx.set_focusable(len > 0);
        let sig = self.active.clone();
        let cb = self.on_select.clone();
        ctx.on_event(move |event| {
            let cur = sig.get_untracked();
            let next = match event {
                Event::Keyboard(k) => rolodex_key_next(cur, len, &k.key),
                Event::Wheel(w) => {
                    let dy = match w.delta {
                        ScrollDelta::Lines(_, y) | ScrollDelta::Pixels(_, y) => y,
                    };
                    if dy > 0.0 {
                        Some(rolodex_step(cur, len, 1))
                    } else if dy < 0.0 {
                        Some(rolodex_step(cur, len, -1))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let Some(next) = next else {
                return EventPropagation::Continue;
            };
            if sig.set_if_changed(next)
                && let Some(cb) = &cb
            {
                cb(next);
            }
            EventPropagation::Stop
        });

        let active_idx = if len == 0 {
            0
        } else {
            self.active.get().min(len - 1)
        };
        let cards: Vec<WidgetNode> = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                if i == active_idx {
                    self.build_expanded(i, entry)
                } else {
                    self.build_collapsed(i, entry, i.abs_diff(active_idx))
                }
            })
            .collect();

        let node = WidgetNode::container(cards).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, self.gap),
            width: self.width,
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => {
                let val = self
                    .entries
                    .get(active_idx)
                    .map(|e| e.title.clone())
                    .unwrap_or_default();
                node.semantics(
                    WidgetSemantics::new(key.clone(), SemanticRole::List)
                        .with_label("Rolodex Deck")
                        .with_value(val),
                )
            }
            None => node,
        }
    }
}
