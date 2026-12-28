//! [`ScanExtractCard`]: document scanning viewfinder that switches into a structured extraction
//! card with header metadata, highlighted fields, line items, total bar, and confirm action.

mod overlay;
mod view;

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{Color, FlexAlign, Style};
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, I18nContext};

use crate::theme::{Motion, Radius, Spacing, active_tokens, hairline_border, pad_all, soft_shadow};

use crate::cards::{column, positive, unit};

pub use overlay::build_scan_overlay;

/// Visual mode of a [`ScanExtractCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScanMode {
    /// Live document preview with vector highlight boxes and progress readout.
    #[default]
    Scanning,
    /// Structured extraction result with metadata, line items, total, and action buttons.
    Extracted,
}

impl ScanMode {
    /// Returns the opposite mode (`Scanning` ↔ `Extracted`).
    pub const fn toggled(self) -> Self {
        match self {
            Self::Scanning => Self::Extracted,
            Self::Extracted => Self::Scanning,
        }
    }
}

/// Key-value metadata field extracted from a scanned document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedField {
    pub label: String,
    pub value: String,
    pub highlight: bool,
}

impl ExtractedField {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            highlight: false,
        }
    }

    pub fn highlighted(mut self) -> Self {
        self.highlight = true;
        self
    }
}

/// Single extracted line item row (title, optional meta subtitle, right-aligned amount).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedLineItem {
    pub title: String,
    pub meta: Option<String>,
    pub amount: String,
}

impl ExtractedLineItem {
    pub fn new(title: impl Into<String>, amount: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            meta: None,
            amount: amount.into(),
        }
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }
}

/// Interactive document scanning & structured extraction card.
pub struct ScanExtractCard {
    pub(super) title: String,
    pub(super) subtitle: Option<String>,
    pub(super) glyph: Option<String>,
    pub(super) badge: Option<String>,
    mode: Signal<ScanMode>,
    pub(super) fields: Vec<ExtractedField>,
    pub(super) items: Vec<ExtractedLineItem>,
    pub(super) i18n: I18nContext,
    pub(super) total_label: Option<String>,
    pub(super) total_value: Option<String>,
    pub(super) scan_hint: Option<String>,
    pub(super) scan_progress: f32,
    pub(super) retake_label: Option<String>,
    pub(super) confirm_label: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) preview_height: f32,
    accent: Option<Color>,
    on_mode_change: Option<Rc<dyn Fn(ScanMode)>>,
    pub(super) on_confirm: Option<Rc<dyn Fn()>>,
    pub(super) semantic_key: Option<SemanticKey>,
}

impl ScanExtractCard {
    pub fn new(title: impl Into<String>, mode: Signal<ScanMode>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            glyph: None,
            badge: None,
            mode,
            fields: Vec::new(),
            items: Vec::new(),
            i18n: I18nContext::new(AppLocale::ZhCn),
            total_label: None,
            total_value: None,
            scan_hint: None,
            scan_progress: 0.48,
            retake_label: None,
            confirm_label: None,
            width: None,
            preview_height: 188.0,
            accent: None,
            on_mode_change: None,
            on_confirm: None,
            semantic_key: None,
        }
    }

    pub fn subtitle(mut self, s: impl Into<String>) -> Self {
        self.subtitle = Some(s.into());
        self
    }
    pub fn glyph(mut self, g: impl Into<String>) -> Self {
        self.glyph = Some(g.into());
        self
    }
    pub fn badge(mut self, b: impl Into<String>) -> Self {
        self.badge = Some(b.into());
        self
    }
    pub fn field(mut self, f: ExtractedField) -> Self {
        self.fields.push(f);
        self
    }
    pub fn fields(mut self, f: Vec<ExtractedField>) -> Self {
        self.fields = f;
        self
    }
    pub fn item(mut self, i: ExtractedLineItem) -> Self {
        self.items.push(i);
        self
    }
    pub fn items(mut self, i: Vec<ExtractedLineItem>) -> Self {
        self.items = i;
        self
    }
    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn total(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.total_label = Some(label.into());
        self.total_value = Some(value.into());
        self
    }
    pub fn scan_hint(mut self, hint: impl Into<String>) -> Self {
        self.scan_hint = Some(hint.into());
        self
    }
    pub fn scan_progress(mut self, progress: f32) -> Self {
        self.scan_progress = unit(progress);
        self
    }
    pub fn retake_label(mut self, label: impl Into<String>) -> Self {
        self.retake_label = Some(label.into());
        self
    }
    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 320.0));
        self
    }
    pub fn preview_height(mut self, h: f32) -> Self {
        self.preview_height = positive(h, 188.0).max(120.0);
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
    pub fn on_mode_change(mut self, f: impl Fn(ScanMode) + 'static) -> Self {
        self.on_mode_change = Some(Rc::new(f));
        self
    }
    pub fn on_confirm(mut self, f: impl Fn() + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    pub(super) fn toggle_cb(&self) -> Rc<dyn Fn()> {
        let (sig, cb) = (self.mode, self.on_mode_change.clone());
        Rc::new(move || {
            let next = sig.get_untracked().toggled();
            sig.set(next);
            if let Some(cb) = &cb {
                cb(next);
            }
        })
    }
}

impl Component for ScanExtractCard {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let mode = self.mode.get();
        let inner = match mode {
            ScanMode::Scanning => self.build_scanning(t, accent),
            ScanMode::Extracted => self.build_extracted(t, accent),
        };
        let node = WidgetNode::container(vec![inner]).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 0.0),
            width: self.width,
            padding: Some(pad_all(Spacing::MD)),
            background_color: Some(t.surface_panel),
            border: Some(hairline_border(t, 95)),
            corner_radius: Some(Radius::LG),
            box_shadow: Some(soft_shadow(8.0, 22.0, 32)),
            transition: Some(Motion::SPRING),
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Article)
                    .with_label(self.title.clone())
                    .with_value(if mode == ScanMode::Scanning {
                        "scanning"
                    } else {
                        "extracted"
                    })
                    .with_state(SemanticState {
                        busy: mode == ScanMode::Scanning,
                        ..SemanticState::default()
                    }),
            ),
            None => node,
        }
    }
}
