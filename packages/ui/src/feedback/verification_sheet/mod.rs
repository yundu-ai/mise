//! [`VerificationSheet`]: bottom progressive verification panel with compact completion badge.

mod vector;

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{Color, CornerRadii, CursorShape, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, pad_all, soft_shadow, with_alpha,
};

pub use vector::check_badge_vector;
use vector::{
    MiniButton, TapCallback, badge_node, child_key, col, dot_node, pill_button, row, txt,
};

/// Status of an individual [`VerificationCheck`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CheckStatus {
    #[default]
    Pending,
    Checking,
    Verified,
    Failed(String),
}

/// One verification line inside a [`VerificationSheet`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationCheck {
    pub id: String,
    pub text: String,
    pub status: CheckStatus,
}

impl VerificationCheck {
    /// Creates a verification check item.
    pub fn new(id: impl Into<String>, text: impl Into<String>, status: CheckStatus) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            status,
        }
    }
}

/// Returns `true` when there is at least one check and every check has finished.
pub fn is_all_settled(checks: &[VerificationCheck]) -> bool {
    !checks.is_empty()
        && checks
            .iter()
            .all(|c| matches!(c.status, CheckStatus::Verified | CheckStatus::Failed(_)))
}

/// Returns `true` when there is at least one check and all checks are [`CheckStatus::Verified`].
pub fn is_all_verified(checks: &[VerificationCheck]) -> bool {
    !checks.is_empty() && checks.iter().all(|c| c.status == CheckStatus::Verified)
}

/// Builds the header summary text: `"Checking k of N"`, `"Verified"`, or failure count.
pub fn progress_summary(checks: &[VerificationCheck]) -> String {
    let total = checks.len();
    if total == 0 {
        return "Checking 0 of 0".into();
    }
    let settled = checks
        .iter()
        .filter(|c| matches!(c.status, CheckStatus::Verified | CheckStatus::Failed(_)))
        .count();
    let failed = checks
        .iter()
        .filter(|c| matches!(c.status, CheckStatus::Failed(_)))
        .count();
    if settled == total {
        if failed == 0 {
            "Verified".into()
        } else {
            format!("{failed} failed of {total}")
        }
    } else {
        let current = checks
            .iter()
            .position(|c| c.status == CheckStatus::Checking)
            .map(|i| i + 1)
            .unwrap_or((settled + 1).min(total));
        format!("Checking {current} of {total}")
    }
}

/// Bottom sheet displaying progressive verification checks and auto-collapsing on completion.
pub struct VerificationSheet {
    title: String,
    checks: Vec<VerificationCheck>,
    expanded: Option<Signal<bool>>,
    on_close: Option<TapCallback>,
    background: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl VerificationSheet {
    /// Creates a verification sheet for `title` displaying `checks`.
    pub fn new(title: impl Into<String>, checks: Vec<VerificationCheck>) -> Self {
        Self {
            title: title.into(),
            checks,
            expanded: None,
            on_close: None,
            background: None,
            semantic_key: None,
        }
    }

    /// Controls whether the completed compact badge is expanded back to the full checklist.
    pub fn expanded(mut self, expanded: Signal<bool>) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Shows a close (`×`) button invoking `f`.
    pub fn on_close(mut self, f: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// Overrides the sheet background color.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Attaches a base semantic key to the sheet and its buttons.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn header(&self, summary: &str, settled: bool, expand_sig: &Signal<bool>) -> WidgetNode {
        let tokens = active_tokens();
        let (summary_color, summary_weight) = if is_all_verified(&self.checks) {
            (tokens.status_success, FontWeight::Medium)
        } else if settled {
            (tokens.status_danger, FontWeight::Medium)
        } else {
            (tokens.text_muted, FontWeight::Normal)
        };
        let mut children = vec![
            WidgetNode::container(vec![
                txt(
                    self.title.clone(),
                    15.0,
                    FontWeight::SemiBold,
                    tokens.text_title,
                ),
                txt(summary, 12.0, summary_weight, summary_color),
            ])
            .with_style(Style {
                layout: col(FlexAlign::Center, FlexAlign::Start, 2.0),
                flex_grow: Some(1.0),
                ..Style::empty()
            }),
        ];

        if settled && expand_sig.get() {
            let sig = expand_sig.clone();
            children.push(pill_button(
                "Collapse",
                tokens.text_muted,
                with_alpha(tokens.surface_control, 180),
                None,
                Rc::new(move || sig.set(false)),
                child_key(self.semantic_key.as_ref(), "collapse"),
            ));
        }

        if let Some(on_close) = self.on_close.clone() {
            let (bg, fg) = (with_alpha(tokens.text_primary, 24), tokens.text_muted);
            children.push(MiniButton::node(
                "Close",
                move || {
                    WidgetNode::container(vec![txt("×", 16.0, FontWeight::Normal, fg)]).with_style(
                        Style {
                            layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                            width: Some(30.0),
                            height: Some(30.0),
                            corner_radius: Some(Radius::PILL),
                            background_color: Some(bg),
                            cursor: Some(CursorShape::Pointer),
                            transition: Some(Motion::PRESS),
                            ..Style::empty()
                        },
                    )
                },
                on_close,
                child_key(self.semantic_key.as_ref(), "close"),
            ));
        }

        WidgetNode::container(children).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Center, Spacing::XS),
            ..Style::empty()
        })
    }

    fn compact_badge(&self, summary: &str, expand_sig: &Signal<bool>) -> WidgetNode {
        let tokens = active_tokens();
        let all_ok = is_all_verified(&self.checks);
        let accent = if all_ok {
            tokens.status_success
        } else {
            tokens.status_danger
        };
        let info = WidgetNode::container(vec![
            txt(summary, 14.0, FontWeight::SemiBold, accent),
            txt(
                self.title.clone(),
                12.0,
                FontWeight::Normal,
                tokens.text_muted,
            ),
        ])
        .with_style(Style {
            layout: col(FlexAlign::Center, FlexAlign::Start, 1.0),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        let sig = expand_sig.clone();
        let details = pill_button(
            "Details",
            tokens.text_primary,
            with_alpha(tokens.surface_control, 210),
            Some(hairline_border(tokens, 100)),
            Rc::new(move || sig.set(true)),
            child_key(self.semantic_key.as_ref(), "details"),
        );

        WidgetNode::container(vec![badge_node(all_ok, accent, 24.0), info, details]).with_style(
            Style {
                layout: row(FlexAlign::Start, FlexAlign::Center, Spacing::SM),
                padding: Some(pad_all(Spacing::SM)),
                corner_radius: Some(Radius::LG),
                background_color: Some(with_alpha(accent, 20)),
                border: Some(hairline_border(tokens, 90)),
                ..Style::empty()
            },
        )
    }

    fn check_row(&self, check: &VerificationCheck) -> WidgetNode {
        let tokens = active_tokens();
        let (indicator, text_color, opacity, weight, detail) = match &check.status {
            CheckStatus::Pending => (
                dot_node(with_alpha(tokens.text_muted, 90)),
                tokens.text_muted,
                0.36,
                FontWeight::Normal,
                None,
            ),
            CheckStatus::Checking => (
                dot_node(tokens.accent_primary),
                tokens.text_title,
                1.0,
                FontWeight::SemiBold,
                None,
            ),
            CheckStatus::Verified => (
                badge_node(true, tokens.status_success, 20.0),
                tokens.text_primary,
                1.0,
                FontWeight::Medium,
                None,
            ),
            CheckStatus::Failed(reason) => (
                badge_node(false, tokens.status_danger, 20.0),
                tokens.status_danger,
                1.0,
                FontWeight::SemiBold,
                Some(reason.clone()),
            ),
        };
        let mut lines = vec![txt(check.text.clone(), 14.0, weight, text_color)];
        if let Some(reason) = detail {
            lines.push(txt(reason, 12.0, FontWeight::Normal, tokens.status_danger));
        }
        let body = WidgetNode::container(lines).with_style(Style {
            layout: col(FlexAlign::Center, FlexAlign::Start, 2.0),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        WidgetNode::container(vec![indicator, body]).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Start, Spacing::SM),
            opacity: Some(opacity),
            ..Style::empty()
        })
    }
}

impl Component for VerificationSheet {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let expand_sig = self
            .expanded
            .clone()
            .unwrap_or_else(|| ctx.use_state("review_expanded", || Signal::new(false)));
        let settled = is_all_settled(&self.checks);
        let summary = progress_summary(&self.checks);
        let grabber = WidgetNode::container(Vec::new()).with_style(Style {
            width: Some(36.0),
            height: Some(4.0),
            corner_radius: Some(Radius::PILL),
            background_color: Some(with_alpha(tokens.text_muted, 90)),
            align_self: Some(FlexAlign::Center),
            ..Style::empty()
        });

        let mut children = vec![grabber];
        if settled && !expand_sig.get() {
            children.push(self.compact_badge(&summary, &expand_sig));
        } else {
            children.push(self.header(&summary, settled, &expand_sig));
            let rows: Vec<WidgetNode> = self.checks.iter().map(|c| self.check_row(c)).collect();
            children.push(WidgetNode::container(rows).with_style(Style {
                layout: col(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM),
                ..Style::empty()
            }));
        }

        let mut node = WidgetNode::container(children).with_style(Style {
            layout: col(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM + 2.0),
            padding: Some(Insets::new(
                Spacing::XS,
                Spacing::MD + 2.0,
                Spacing::LG,
                Spacing::MD + 2.0,
            )),
            background_color: Some(self.background.unwrap_or(tokens.surface_popup)),
            corner_radii: Some(CornerRadii {
                top_left: 28.0,
                top_right: 28.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            }),
            border: Some(hairline_border(tokens, 90)),
            box_shadow: Some(soft_shadow(-6.0, 24.0, 56)),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Status)
                    .with_label(self.title.clone())
                    .with_value(summary)
                    .with_state(SemanticState {
                        busy: !settled,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}
