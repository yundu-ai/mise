//! [`StagePicker`]: showcases a selectable carrier/variant on a centred stage
//! paired with an [`AmountStepper`] header, variant strip, and open/submit action.

mod stepper;
mod view;

use std::rc::Rc;

use ironside_core::semantic::SemanticKey;
use ironside_core::style::Color;
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, I18nContext};

use self::stepper::AmountFormatter;
pub use self::stepper::{AmountStepper, step_clamped};
pub use self::view::build_stage_vector;

pub(super) type SubmitCallback = Rc<dyn Fn(usize, &StageVariant, f32, bool)>;

/// Variant descriptor displayed on the [`StagePicker`] stage and bottom selector strip.
#[derive(Debug, Clone, PartialEq)]
pub struct StageVariant {
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
    /// Optional asset path (e.g. `"assets/models/paper_plane.glb"`).
    pub model_asset: Option<String>,
    pub accent: Option<Color>,
}

impl StageVariant {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            model_asset: None,
            accent: None,
        }
    }
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    pub fn model_asset(mut self, path: impl Into<String>) -> Self {
        self.model_asset = Some(path.into());
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
}

/// Combined showcase picker: [`AmountStepper`] + stage silhouette + variant strip + submit button.
pub struct StagePicker {
    pub(super) value: Signal<f32>,
    pub(super) selected: Signal<usize>,
    pub(super) opened: Signal<bool>,
    pub(super) variants: Vec<StageVariant>,
    pub(super) min: f32,
    pub(super) max: f32,
    pub(super) step: f32,
    pub(super) formatter: AmountFormatter,
    pub(super) subtitle: Option<AmountFormatter>,
    pub(super) i18n: I18nContext,
    pub(super) submit_label: Option<String>,
    pub(super) opened_label: Option<String>,
    pub(super) on_submit: Option<SubmitCallback>,
    pub(super) semantic_key: Option<SemanticKey>,
}

impl StagePicker {
    pub fn new(value: Signal<f32>, variants: Vec<StageVariant>) -> Self {
        Self {
            value,
            selected: Signal::new(0),
            opened: Signal::new(false),
            variants,
            min: 0.0,
            max: 1000.0,
            step: 10.0,
            formatter: Rc::new(|v| format!("{v:.0}")),
            subtitle: None,
            i18n: I18nContext::new(AppLocale::ZhCn),
            submit_label: None,
            opened_label: None,
            on_submit: None,
            semantic_key: None,
        }
    }
    pub fn selected(mut self, selected: Signal<usize>) -> Self {
        self.selected = selected;
        self
    }
    pub fn opened(mut self, opened: Signal<bool>) -> Self {
        self.opened = opened;
        self
    }
    pub fn step(mut self, step: f32) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }
    pub fn range(mut self, min: f32, max: f32) -> Self {
        if min.is_finite() && max.is_finite() {
            (self.min, self.max) = if min <= max { (min, max) } else { (max, min) };
        }
        self
    }
    pub fn formatter(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.formatter = Rc::new(f);
        self
    }
    pub fn subtitle_formatter(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.subtitle = Some(Rc::new(f));
        self
    }
    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit_label = Some(label.into());
        self
    }
    pub fn opened_label(mut self, label: impl Into<String>) -> Self {
        self.opened_label = Some(label.into());
        self
    }
    pub fn on_submit(mut self, f: impl Fn(usize, &StageVariant, f32, bool) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}
