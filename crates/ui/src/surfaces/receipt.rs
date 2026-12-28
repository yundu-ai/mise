//! [`ReceiptCard`]: data-driven receipt / bill / itemised list card.

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use ironside_widget::current_theme_tokens;

use super::flex::{column, positive, row};

/// Itemised receipt: merchant header, meta pairs, line items, summary, total and footer.
///
/// Generic enough for bills, orders or ingredient lists (`line("Flour", "200 g")`).
#[derive(Debug, Clone)]
pub struct ReceiptCard {
    title: String,
    subtitle: Option<String>,
    glyph: Option<String>,
    meta: Vec<(String, String)>,
    lines: Vec<(String, String)>,
    summary: Vec<(String, String)>,
    total: Option<(String, String)>,
    footer: Option<(String, String)>,
    width: Option<f32>,
    background: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl ReceiptCard {
    /// Receipt headed by `title` (merchant / document name).
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            glyph: None,
            meta: Vec::new(),
            lines: Vec::new(),
            summary: Vec::new(),
            total: None,
            footer: None,
            width: None,
            background: None,
            semantic_key: None,
        }
    }

    /// Secondary header line (address, author…).
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Leading glyph drawn in a round badge next to the title.
    pub fn glyph(mut self, glyph: impl Into<String>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }

    /// Adds a two-column meta row (e.g. date / time, order no. / table). Repeatable.
    pub fn meta(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.meta.push((left.into(), right.into()));
        self
    }

    /// Adds a line item. Repeatable.
    pub fn line(mut self, name: impl Into<String>, amount: impl Into<String>) -> Self {
        self.lines.push((name.into(), amount.into()));
        self
    }

    /// Adds a muted summary row (subtotal, tax…). Repeatable.
    pub fn summary(mut self, name: impl Into<String>, amount: impl Into<String>) -> Self {
        self.summary.push((name.into(), amount.into()));
        self
    }

    /// Sets the emphasised total row.
    pub fn total(mut self, name: impl Into<String>, amount: impl Into<String>) -> Self {
        self.total = Some((name.into(), amount.into()));
        self
    }

    /// Sets the small footer row (payment method / auth code…).
    pub fn footer(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.footer = Some((left.into(), right.into()));
        self
    }

    /// Fixed card width (defaults to filling the parent).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 320.0));
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Number of non-empty sections rendered (header, meta, lines, summary, total, footer).
    pub fn section_count(&self) -> usize {
        1 + usize::from(!self.meta.is_empty())
            + usize::from(!self.lines.is_empty())
            + usize::from(!self.summary.is_empty())
            + usize::from(self.total.is_some())
            + usize::from(self.footer.is_some())
    }

    /// Accessible one-line summary (`title, n items, total`).
    pub fn accessible_value(&self) -> String {
        let mut s = format!("{}, {} items", self.title, self.lines.len());
        if let Some((name, amount)) = &self.total {
            s.push_str(&format!(", {name} {amount}"));
        }
        s
    }
}

fn text(s: &str, size: f32, weight: FontWeight, color: Color) -> WidgetNode {
    WidgetNode::text(s.to_owned()).with_style(Style {
        font_size: Some(size),
        font_weight: Some(weight),
        color: Some(color),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}

fn pair(left: WidgetNode, right: WidgetNode) -> WidgetNode {
    WidgetNode::container(vec![left, right]).with_style(Style {
        layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 12.0),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn stack(rows: Vec<WidgetNode>, gap: f32) -> WidgetNode {
    WidgetNode::container(rows).with_style(Style {
        layout: column(FlexAlign::Start, FlexAlign::Stretch, gap),
        ..Style::empty()
    })
}

impl Component for ReceiptCard {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = current_theme_tokens();
        let (fg, muted) = (t.text_primary, t.text_muted);
        let divider = || {
            WidgetNode::container(Vec::new()).with_style(Style {
                height: Some(1.0),
                background_color: Some(t.border_normal),
                ..Style::empty()
            })
        };
        let mut head = Vec::new();
        if let Some(glyph) = &self.glyph {
            head.push(
                WidgetNode::container(vec![text(glyph, 13.0, FontWeight::Medium, fg)]).with_style(
                    Style {
                        layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                        width: Some(28.0),
                        height: Some(28.0),
                        corner_radius: Some(14.0),
                        background_color: Some(t.surface_control),
                        flex_shrink: Some(0.0),
                        ..Style::empty()
                    },
                ),
            );
        }
        let mut titles = vec![text(&self.title, 14.0, FontWeight::SemiBold, fg)];
        if let Some(sub) = &self.subtitle {
            titles.push(text(sub, 11.0, FontWeight::Normal, muted));
        }
        head.push(stack(titles, 2.0));
        let mut sections = vec![WidgetNode::container(head).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Center, 10.0),
            ..Style::empty()
        })];

        let mut push = |node: WidgetNode| {
            sections.push(divider());
            sections.push(node);
        };
        let rows = |items: &[(String, String)], size: f32, color: Color, weight: FontWeight| {
            items
                .iter()
                .map(|(l, r)| pair(text(l, size, weight, color), text(r, size, weight, color)))
                .collect::<Vec<_>>()
        };
        if !self.meta.is_empty() {
            push(stack(rows(&self.meta, 11.0, fg, FontWeight::Medium), 2.0));
        }
        if !self.lines.is_empty() {
            push(stack(rows(&self.lines, 12.0, fg, FontWeight::Medium), 4.0));
        }
        let mut tail = rows(&self.summary, 11.0, muted, FontWeight::Normal);
        if let Some((name, amount)) = &self.total {
            tail.push(pair(
                text(name, 13.0, FontWeight::SemiBold, fg),
                text(amount, 24.0, FontWeight::Bold, fg),
            ));
        }
        if !tail.is_empty() {
            push(stack(tail, 4.0));
        }
        if let Some((l, r)) = &self.footer {
            push(pair(
                text(l, 10.0, FontWeight::Normal, muted),
                text(r, 10.0, FontWeight::Normal, muted),
            ));
        }

        let node = WidgetNode::container(sections).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 12.0),
            width: self.width,
            padding: Some(Insets::all(16.0)),
            corner_radius: Some(16.0),
            background_color: Some(self.background.unwrap_or(t.surface_panel)),
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Article)
                    .with_label(self.title.clone())
                    .with_value(self.accessible_value()),
            ),
            None => node,
        }
    }
}
