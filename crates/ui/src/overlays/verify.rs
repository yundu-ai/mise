//! [`VerificationSheet`]: bottom sheet that reveals a sentence segment by segment as checks pass.

use std::rc::Rc;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    Color, CornerRadii, CursorShape, FlexAlign, FlexDirection, FlexLayout, FlexWrap, FontWeight,
    LayoutMode, Style,
};
use ironside_widget::current_theme_tokens;

use super::paint::{centered, soft_shadow, with_alpha};
use super::tap::{Callback, Tap, child_key};

/// Progress of one [`CheckStep`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepState {
    /// Not reached yet; rendered faded.
    #[default]
    Pending,
    /// Currently being verified; rendered legible without a mark.
    Checking,
    /// Verified; rendered legible with a `✓`.
    Passed,
    /// Verification failed; rendered in the danger colour with a `✕`.
    Failed,
}

/// One segment of the sentence shown by a [`VerificationSheet`].
#[derive(Debug, Clone, PartialEq)]
pub struct CheckStep {
    /// Text of the segment (e.g. `"paid 6 times, last in Mar 2024,"`).
    pub text: String,
    /// Verification progress of the segment.
    pub state: StepState,
}

impl CheckStep {
    /// Creates a segment.
    pub fn new(text: impl Into<String>, state: StepState) -> Self {
        Self {
            text: text.into(),
            state,
        }
    }
}

/// Number of steps that finished (passed or failed).
pub fn completed(steps: &[CheckStep]) -> usize {
    steps
        .iter()
        .filter(|s| matches!(s.state, StepState::Passed | StepState::Failed))
        .count()
}

/// Default subtitle: `"Checking {n} of {total}"`, with `n` the step currently in progress.
pub fn progress_label(steps: &[CheckStep]) -> String {
    let (n, total) = progress_pair(steps);
    format!("Checking {n} of {total}")
}

fn progress_pair(steps: &[CheckStep]) -> (usize, usize) {
    let total = steps.len();
    ((completed(steps) + 1).min(total), total)
}

type SubtitleFn = Rc<dyn Fn(usize, usize) -> String>;

/// Bottom sheet with avatar + title + progress subtitle whose body sentence sharpens
/// segment by segment as each [`CheckStep`] passes.
pub struct VerificationSheet {
    title: String,
    steps: Vec<CheckStep>,
    subtitle_fn: Option<SubtitleFn>,
    on_close: Option<Callback>,
    avatar: Option<WidgetNode>,
    success: Option<WidgetNode>,
    background: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl VerificationSheet {
    /// Sheet titled `title` revealing `steps` in order.
    pub fn new(title: impl Into<String>, steps: Vec<CheckStep>) -> Self {
        Self {
            title: title.into(),
            steps,
            subtitle_fn: None,
            on_close: None,
            avatar: None,
            success: None,
            background: None,
            semantic_key: None,
        }
    }

    /// Custom subtitle from `(current, total)`; defaults to [`progress_label`].
    pub fn subtitle_fn(mut self, f: impl Fn(usize, usize) -> String + 'static) -> Self {
        self.subtitle_fn = Some(Rc::new(f));
        self
    }

    /// Shows a `×` button in the header invoking `f`.
    pub fn on_close(mut self, f: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// Leading header avatar (rendered at its own size).
    pub fn avatar(mut self, avatar: WidgetNode) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// Content shown below the sentence once every step has passed.
    pub fn success(mut self, node: WidgetNode) -> Self {
        self.success = Some(node);
        self
    }

    /// Sheet background (defaults to the theme popup surface).
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// `true` when there is at least one step and all of them passed.
    pub fn all_passed(&self) -> bool {
        !self.steps.is_empty() && self.steps.iter().all(|s| s.state == StepState::Passed)
    }

    /// Subtitle text produced by `subtitle_fn` or [`progress_label`].
    pub fn subtitle(&self) -> String {
        let (n, total) = progress_pair(&self.steps);
        match &self.subtitle_fn {
            Some(f) => f(n, total),
            None => progress_label(&self.steps),
        }
    }

    fn header(&mut self) -> WidgetNode {
        let tokens = current_theme_tokens();
        let mut children = Vec::new();
        if let Some(avatar) = self.avatar.take() {
            children.push(avatar);
        }
        let titles = WidgetNode::container(vec![
            WidgetNode::text(self.title.clone()).with_style(Style {
                font_size: Some(15.0),
                font_weight: Some(FontWeight::SemiBold),
                color: Some(tokens.text_title),
                ..Style::empty()
            }),
            WidgetNode::text(self.subtitle()).with_style(Style {
                font_size: Some(12.0),
                color: Some(tokens.text_muted),
                ..Style::empty()
            }),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Start,
                gap: 2.0,
            })),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        children.push(titles);
        if let Some(on_close) = self.on_close.clone() {
            let (bg, fg) = (with_alpha(tokens.text_primary, 28), tokens.text_muted);
            children.push(
                Tap::node(
                    "Close",
                    move || {
                        let dot =
                            WidgetNode::container(vec![WidgetNode::text("×").with_style(Style {
                                font_size: Some(14.0),
                                color: Some(fg),
                                ..Style::empty()
                            })])
                            .with_style(Style {
                                layout: Some(centered(FlexDirection::Row, 0.0)),
                                width: Some(26.0),
                                height: Some(26.0),
                                corner_radius: Some(13.0),
                                background_color: Some(bg),
                                ..Style::empty()
                            });
                        // 44pt hit target around the 26pt visual.
                        WidgetNode::container(vec![dot]).with_style(Style {
                            layout: Some(centered(FlexDirection::Row, 0.0)),
                            width: Some(44.0),
                            height: Some(44.0),
                            cursor: Some(CursorShape::Pointer),
                            ..Style::empty()
                        })
                    },
                    on_close,
                )
                .key(child_key(self.semantic_key.as_ref(), "close"))
                .into_node(),
            );
        }
        WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: 10.0,
            })),
            ..Style::empty()
        })
    }

    fn sentence(&self) -> WidgetNode {
        let tokens = current_theme_tokens();
        let mut words = Vec::new();
        for step in &self.steps {
            let (color, opacity, mark) = match step.state {
                StepState::Pending => (tokens.text_primary, 0.22, None),
                StepState::Checking => (tokens.text_primary, 0.6, None),
                StepState::Passed => (tokens.text_primary, 1.0, Some(("✓", tokens.status_success))),
                StepState::Failed => (tokens.status_danger, 1.0, Some(("✕", tokens.status_danger))),
            };
            for word in step.text.split_whitespace() {
                words.push(WidgetNode::text(word).with_style(Style {
                    font_size: Some(22.0),
                    font_weight: Some(FontWeight::SemiBold),
                    color: Some(color),
                    opacity: Some(opacity),
                    ..Style::empty()
                }));
            }
            if let Some((glyph, mark_color)) = mark {
                words.push(WidgetNode::text(glyph).with_style(Style {
                    font_size: Some(18.0),
                    font_weight: Some(FontWeight::Bold),
                    color: Some(mark_color),
                    ..Style::empty()
                }));
            }
        }
        WidgetNode::container(words).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Baseline,
                gap: 6.0,
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            ..Style::empty()
        })
    }

    /// Builds the sheet node (top-rounded panel with grabber, header, sentence, success area).
    pub fn into_node(mut self) -> WidgetNode {
        let tokens = current_theme_tokens();
        let grabber = WidgetNode::container(Vec::new()).with_style(Style {
            width: Some(36.0),
            height: Some(4.0),
            corner_radius: Some(2.0),
            background_color: Some(with_alpha(tokens.text_muted, 90)),
            align_self: Some(FlexAlign::Center),
            ..Style::empty()
        });
        let header = self.header();
        let mut children = vec![grabber, header, self.sentence()];
        let done = self.all_passed();
        if let Some(success) = self.success.take().filter(|_| done) {
            children.push(success);
        }
        let mut node = WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Stretch,
                gap: 14.0,
            })),
            padding: Some(Insets::new(8.0, 18.0, 24.0, 18.0)),
            background_color: Some(self.background.unwrap_or(tokens.surface_popup)),
            corner_radii: Some(CornerRadii {
                top_left: 28.0,
                top_right: 28.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            }),
            box_shadow: Some(soft_shadow(-6.0, 24.0, 60)),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let subtitle = self.subtitle();
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Status)
                    .with_label(self.title.clone())
                    .with_value(subtitle)
                    .with_state(SemanticState {
                        busy: !done,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}

impl From<VerificationSheet> for WidgetNode {
    fn from(sheet: VerificationSheet) -> Self {
        sheet.into_node()
    }
}
