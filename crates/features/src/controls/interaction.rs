use crate::theme::{ControlSize, EditorialPalette};
use ironside_core::component::{
    BuildContext, Event, EventPropagation, Key, PointerButton, PointerEventKind, WidgetNode,
    WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{Border, BorderStyle, Style};
use std::cell::Cell;
use std::rc::Rc;

/// Maximum logical pointer drift (in pt) allowed between pointer-down and pointer-up to still
/// count as a deliberate tap instead of a scroll/drag gesture.
const TAP_SLOP_PT: f32 = 10.0;

pub(super) fn attach_tap_handler(ctx: &mut BuildContext, on_tap: Rc<dyn Fn()>) {
    ctx.set_focusable(true);
    let down_pos: Rc<Cell<Option<(f32, f32)>>> = Rc::new(Cell::new(None));
    ctx.on_event(move |ev: &Event| {
        if let Event::Keyboard(key) = ev {
            if matches!(key.key, Key::Enter | Key::Space) && key.modifiers == Default::default() {
                on_tap();
                return EventPropagation::Stop;
            }
        }
        let Event::Pointer(p) = ev else {
            return EventPropagation::Continue;
        };
        match p.kind {
            PointerEventKind::Down if p.button == PointerButton::Left => {
                down_pos.set(Some(p.position));
                EventPropagation::Continue
            }
            PointerEventKind::Move => {
                if let Some((sx, sy)) = down_pos.get() {
                    let dx = p.position.0 - sx;
                    let dy = p.position.1 - sy;
                    if dx * dx + dy * dy > TAP_SLOP_PT * TAP_SLOP_PT {
                        down_pos.set(None);
                    }
                }
                EventPropagation::Continue
            }
            PointerEventKind::Cancel | PointerEventKind::Leave => {
                down_pos.set(None);
                EventPropagation::Continue
            }
            PointerEventKind::Up if p.button == PointerButton::Left => {
                if let Some((sx, sy)) = down_pos.take() {
                    let dx = p.position.0 - sx;
                    let dy = p.position.1 - sy;
                    if dx * dx + dy * dy <= TAP_SLOP_PT * TAP_SLOP_PT {
                        on_tap();
                        return EventPropagation::Stop;
                    }
                }
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    });
}

fn text_label(node: &WidgetNode, parts: &mut Vec<String>) {
    match node {
        WidgetNode::Text { text, .. } if !text.is_empty() => parts.push(text.clone()),
        WidgetNode::Container { children, .. } => {
            for child in children {
                text_label(child, parts)
            }
        }
        _ => {}
    }
}

pub(super) fn accessible_control(
    ctx: &BuildContext,
    child: WidgetNode,
    mut style: Style,
    label: Option<String>,
    checked: Option<bool>,
) -> WidgetNode {
    let prefs = ironside_widget::current_accessibility_preferences();
    let label = label.unwrap_or_else(|| {
        let mut parts = Vec::new();
        text_label(&child, &mut parts);
        parts.join(" ")
    });
    let role = if checked.is_some() {
        SemanticRole::Checkbox
    } else {
        SemanticRole::Button
    };
    let key =
        SemanticKey::new(format!("mise/control/{}", ctx.widget_id().0)).expect("numeric widget id");
    let semantics = WidgetSemantics::new(key, role)
        .with_label(label)
        .with_state(SemanticState {
            checked,
            focused: ctx.is_focused(),
            ..Default::default()
        });
    style.min_height = Some(
        style
            .min_height
            .unwrap_or_default()
            .max(ControlSize::TOUCH_MIN_HEIGHT),
    );
    style.min_width = Some(
        style
            .min_width
            .unwrap_or_default()
            .max(ControlSize::TOUCH_MIN_HEIGHT),
    );
    let states = style.states.get_or_insert_with(Default::default);
    states.focused.border = Some(Border {
        width: prefs.focus_ring_width(),
        color: EditorialPalette::from_current_theme().accent_terracotta,
        style: BorderStyle::Solid,
    });
    if prefs.reduced_motion {
        states.pressed.transform = None;
        states.hovered.transform = None;
        style.transition = None;
    }
    WidgetNode::container(vec![child])
        .with_style(style)
        .semantics(semantics)
}
