//! Recipe edit form using Ironside's `FormSection` + `FormRow` grouped layout and
//! 6 unified `.native()` OS controls (ADR-0041):
//! `TextInput`, `NumberInput`, `TextArea` (`TextInputMode::MultiLine`), `DatePicker`, `Select`, and `Switch`.

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::native_control::{KeyboardKind, ReturnKeyKind};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_core::text::TextEditor;
use ironside_reactivity::Signal;
use ironside_widget::{
    DatePicker, FormRow, FormSection, NumberInput, Select, SelectOption, SimpleDate, Switch,
    TextInput, TextInputMode,
};
use mise_core::Visibility;

use crate::controls::TapPill;
use crate::persistence::save_edit_form_in_state;
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Space, Typography};

struct NativeRecipeEditor {
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
    layout: LayoutMetrics,
}

impl Component for NativeRecipeEditor {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.sig.get();
        // Reserve leading label column inside `FormRow` so labels never wrap mid-word.
        let field_w = (self.layout.form_field_width - ControlSize::DATE_PICKER_WIDTH).clamp(
            ControlSize::DATE_PICKER_WIDTH,
            ControlSize::FORM_ROW_CONTROL_MAX_WIDTH,
        );

        let title_ed = ctx.use_state("mise_edit_title", || {
            let mut ed = TextEditor::new();
            ed.text = snap.edit_form.title.clone();
            ed.cursor_position = ed.text.len();
            Signal::new(ed)
        });
        let servings_sig = ctx.use_state("mise_edit_servings", || {
            Signal::new(snap.edit_form.servings.max(1.0))
        });
        let notes_ed = ctx.use_state("mise_edit_notes", || {
            let mut ed = TextEditor::new();
            ed.text = snap.edit_form.notes.clone();
            Signal::new(ed)
        });
        let date_sig = ctx.use_state("mise_edit_date", || {
            Signal::new(SimpleDate::new(2026, 12, 25))
        });
        let vis_sig = ctx.use_state("mise_edit_visibility", || {
            Signal::new(snap.edit_form.visibility.as_str().to_string())
        });
        let awake_sig = ctx.use_state("mise_edit_keep_awake", || {
            Signal::new(snap.edit_form.keep_awake)
        });

        let sig_title = self.sig.clone();
        let sig_servings = self.sig.clone();
        let sig_notes = self.sig.clone();
        let sig_vis = self.sig.clone();
        let sig_awake = self.sig.clone();

        let metadata_section = FormSection::new()
            .header("Recipe Metadata")
            .row(FormRow::new("Title", move |_| {
                let sig = sig_title.clone();
                WidgetNode::component(
                    TextInput::new(title_ed.clone())
                        .placeholder("Recipe title...")
                        .width(field_w)
                        .height(ControlSize::INPUT_HEIGHT)
                        .keyboard_kind(KeyboardKind::Default)
                        .return_key(ReturnKeyKind::Next)
                        .semantic_key(SemanticKey::new("mise/editor/title").expect("valid key"))
                        .label("Title")
                        .on_change(move |val| sig.update(|s| s.edit_form.title = val.to_string()))
                        .native(),
                )
            }))
            .row(FormRow::new("Base Servings", move |_| {
                let sig = sig_servings.clone();
                WidgetNode::component(
                    NumberInput::new(servings_sig.clone(), 0.5, 48.0)
                        .step(0.5)
                        .precision(1)
                        .semantic_key(SemanticKey::new("mise/editor/servings").expect("valid key"))
                        .label("Base Servings")
                        .on_change(move |val| sig.update(|s| s.edit_form.servings = val))
                        .native(),
                )
            }))
            .row(FormRow::new("Editorial Notes", move |_| {
                let sig = sig_notes.clone();
                WidgetNode::component(
                    TextInput::new(notes_ed.clone())
                        .mode(TextInputMode::MultiLine)
                        .placeholder("Prep notes, flavor balance, or storage tips...")
                        .width(field_w)
                        .height(ControlSize::TEXTAREA_HEIGHT)
                        .semantic_key(SemanticKey::new("mise/editor/notes").expect("valid key"))
                        .label("Editorial Notes")
                        .on_change(move |val| sig.update(|s| s.edit_form.notes = val.to_string()))
                        .native(),
                )
            }));

        let prefs_section = FormSection::new()
            .header("Schedule & Kitchen Preferences")
            .footer("All fields bind directly to native OS controls and sync offline via SQLite.")
            .row(FormRow::new("Cook Date", move |_| {
                WidgetNode::component(
                    DatePicker::new(date_sig.clone())
                        .width(ControlSize::DATE_PICKER_WIDTH)
                        .semantic_key(SemanticKey::new("mise/editor/date").expect("valid key"))
                        .label("Cook Date")
                        .native(),
                )
            }))
            .row(FormRow::new("Visibility", move |_| {
                let sig = sig_vis.clone();
                WidgetNode::component(
                    Select::new(
                        vec![
                            SelectOption::new("private", "Private (Personal Library)"),
                            SelectOption::new("unlisted", "Unlisted (Link Only)"),
                            SelectOption::new("public", "Public (Community)"),
                        ],
                        vis_sig.clone(),
                    )
                    .semantic_key(SemanticKey::new("mise/editor/visibility").expect("valid key"))
                    .on_change(move |val| {
                        if let Ok(vis) = Visibility::parse(&val) {
                            sig.update(|s| s.edit_form.visibility = vis);
                        }
                    })
                    .native(),
                )
            }))
            .row(FormRow::new("Keep Screen Awake", move |_| {
                let sig = sig_awake.clone();
                WidgetNode::component(
                    Switch::new("Keep screen awake while cooking", awake_sig.clone())
                        .semantic_key(
                            SemanticKey::new("mise/editor/keep_awake").expect("valid key"),
                        )
                        .on_change(move |checked| sig.update(|s| s.edit_form.keep_awake = checked))
                        .native(),
                )
            }));

        let sig_save = self.sig.clone();
        let header_row = WidgetNode::container(vec![
            WidgetNode::text("Edit Recipe")
                .with_style(Typography::TITLE_MD.with_color(self.palette.ink_primary)),
            TapPill::node(
                "Save Recipe",
                self.palette.accent_terracotta,
                self.palette.timer_tray_fg,
                move || {
                    sig_save.update(save_edit_form_in_state);
                },
            ),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::SpaceBetween,
                cross_align: FlexAlign::Center,
                gap: Space::SM,
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        });

        WidgetNode::container(vec![
            header_row,
            WidgetNode::component(metadata_section),
            WidgetNode::component(prefs_section),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::MD,
                ..FlexLayout::default()
            })),
            max_width: Some(ControlSize::READING_MAX_WIDTH),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    }
}

pub(crate) fn recipe_editor_view(
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    WidgetNode::component(NativeRecipeEditor {
        sig,
        palette,
        layout,
    })
}
