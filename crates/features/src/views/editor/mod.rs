//! Recipe edit form combining Ironside's unified `.native()` OS controls (natural-language
//! quick paste + metadata) with structured `IngredientLine` and `CookStep` row editors.

mod rows;

use crate::views::PlatformNative;
use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::native_control::{KeyboardKind, ReturnKeyKind};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_core::text::TextEditor;
use ironside_reactivity::Signal;
use ironside_widget::{
    FormRow, FormSection, NumberInput, Select, SelectOption, Switch, TextInput, TextInputMode,
};
use mise_core::Visibility;

use crate::controls::TapPill;
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Space, Typography};

macro_rules! editor_control {
    ($control:expr $(,)?) => {
        WidgetNode::component(($control).platform_native())
    };
}

struct NativeRecipeEditor {
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
    layout: LayoutMetrics,
}

impl Component for NativeRecipeEditor {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.sig.get();
        let i18n = &snap.i18n;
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
            Signal::new(snap.edit_form.servings.max(0.5))
        });
        let notes_ed = ctx.use_state("mise_edit_notes", || {
            let mut ed = TextEditor::new();
            ed.text = snap.edit_form.notes.clone();
            Signal::new(ed)
        });
        let vis_sig = ctx.use_state("mise_edit_visibility", || {
            Signal::new(snap.edit_form.visibility.as_str().to_string())
        });
        let awake_sig = ctx.use_state("mise_edit_keep_awake", || {
            Signal::new(snap.edit_form.keep_awake)
        });
        let ingredients = ctx.use_state("ingredient-lines", || {
            let mut ed = TextEditor::new();
            ed.text = snap.edit_form.ingredients.clone();
            Signal::new(ed)
        });
        let steps = ctx.use_state("step-lines", || {
            let mut ed = TextEditor::new();
            ed.text = snap.edit_form.steps.clone();
            Signal::new(ed)
        });

        let sig = self.sig;
        let lbl_title = i18n.t("editor-field-title");
        let ph_title = i18n.t("editor-field-title-ph");
        let lbl_servings = i18n.t("editor-field-servings");
        let lbl_notes = i18n.t("editor-field-notes");
        let ph_notes = i18n.t("editor-field-notes-ph");
        let lbl_vis = i18n.t("editor-field-visibility");
        let vis_private = i18n.t("editor-vis-private");
        let vis_unlisted = i18n.t("editor-vis-unlisted");
        let vis_public = i18n.t("editor-vis-public");
        let ph_select = i18n.t("widget-select-placeholder");
        let lbl_awake = i18n.t("editor-field-keep-awake");
        let sw_awake = i18n.t("editor-keep-awake-switch");

        let metadata_section = FormSection::new()
            .row(FormRow::new(lbl_title.clone(), move |_| {
                editor_control!(
                    TextInput::new(title_ed)
                        .placeholder(ph_title.clone())
                        .width(field_w)
                        .height(ControlSize::INPUT_HEIGHT)
                        .keyboard_kind(KeyboardKind::Default)
                        .return_key(ReturnKeyKind::Next)
                        .semantic_key(SemanticKey::new("mise/editor/title").expect("valid key"))
                        .label(lbl_title.clone())
                        .on_change(move |val| sig
                            .update(|s| s.update_editor(|form| form.title = val.to_string()))),
                )
            }))
            .row(FormRow::new(lbl_servings.clone(), move |_| {
                editor_control!(
                    NumberInput::new(servings_sig, 0.5, 48.0)
                        .step(0.5)
                        .precision(1)
                        .semantic_key(SemanticKey::new("mise/editor/servings").expect("valid key"))
                        .label(lbl_servings.clone())
                        .on_change(
                            move |val| sig.update(|s| s.update_editor(|form| form.servings = val))
                        ),
                )
            }))
            .row(FormRow::new(i18n.t("editor-ingredients"), move |_| {
                editor_control!(
                    TextInput::new(ingredients)
                        .mode(TextInputMode::MultiLine)
                        .width(field_w)
                        .height(ControlSize::TEXTAREA_HEIGHT)
                        .label(sig.get_untracked().i18n.t("editor-ingredients"))
                        .semantic_key(SemanticKey::new("mise/editor/ingredients").unwrap())
                        .on_change(move |v| {
                            sig.update(|s| {
                                s.update_editor(|form| form.set_ingredients_text(v.to_string()))
                            })
                        }),
                )
            }))
            .row(FormRow::new(i18n.t("editor-steps"), move |_| {
                editor_control!(
                    TextInput::new(steps)
                        .mode(TextInputMode::MultiLine)
                        .width(field_w)
                        .height(ControlSize::TEXTAREA_HEIGHT)
                        .label(sig.get_untracked().i18n.t("editor-steps"))
                        .semantic_key(SemanticKey::new("mise/editor/steps").unwrap())
                        .on_change(move |v| {
                            sig.update(|s| {
                                s.update_editor(|form| form.set_steps_text(v.to_string()))
                            })
                        }),
                )
            }))
            .row(FormRow::new(lbl_notes.clone(), move |_| {
                editor_control!(
                    TextInput::new(notes_ed)
                        .mode(TextInputMode::MultiLine)
                        .placeholder(ph_notes.clone())
                        .width(field_w)
                        .height(ControlSize::TEXTAREA_HEIGHT)
                        .semantic_key(SemanticKey::new("mise/editor/notes").expect("valid key"))
                        .label(lbl_notes.clone())
                        .on_change(move |val| sig
                            .update(|s| s.update_editor(|form| form.notes = val.to_string()))),
                )
            }));

        let prefs_section = FormSection::new()
            .header(i18n.t("editor-section-prefs"))
            .footer(i18n.t("editor-prefs-footer"))
            .row(FormRow::new(lbl_vis, move |_| {
                editor_control!(
                    Select::new(
                        vec![
                            SelectOption::new("private", vis_private.clone()),
                            SelectOption::new("unlisted", vis_unlisted.clone()),
                            SelectOption::new("public", vis_public.clone()),
                        ],
                        vis_sig,
                    )
                    .placeholder(ph_select.clone())
                    .semantic_key(SemanticKey::new("mise/editor/visibility").expect("valid key"))
                    .on_change(move |val| {
                        if let Ok(vis) = Visibility::parse(&val) {
                            sig.update(|s| s.update_editor(|form| form.visibility = vis));
                        }
                    }),
                )
            }))
            .row(FormRow::new(lbl_awake, move |_| {
                editor_control!(
                    Switch::new(sw_awake.clone(), awake_sig)
                        .semantic_key(
                            SemanticKey::new("mise/editor/keep_awake").expect("valid key"),
                        )
                        .on_change(move |checked| sig
                            .update(|s| s.update_editor(|form| form.keep_awake = checked))),
                )
            }));

        let header_row = WidgetNode::container(vec![
            WidgetNode::text(i18n.t("editor-section-meta"))
                .with_style(Typography::TITLE_MD.with_color(self.palette.ink_primary)),
            TapPill::node(
                i18n.t(if snap.edit_form.draft.is_some() {
                    "draft-accept"
                } else {
                    "editor-save"
                }),
                self.palette.accent_terracotta,
                self.palette.timer_tray_fg,
                move || {
                    sig.update(MiseUiState::save_edit_form);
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

        let mut children = vec![header_row];
        if let Some(id) = snap.edit_form.draft {
            children.push(TapPill::node(
                i18n.t("draft-pause"),
                self.palette.surface_muted,
                self.palette.ink_primary,
                move || sig.update(MiseUiState::pause_review),
            ));
            if let Some(raw) = snap.sources.get(&id) {
                children.push(
                    WidgetNode::text(format!("{}\n{}", i18n.t("draft-source"), raw))
                        .with_style(Typography::BODY.with_color(self.palette.ink_primary)),
                );
            }
            if let Some(preview) = snap
                .pending_drafts
                .iter()
                .find(|draft| draft.id == id)
                .and_then(|draft| snap.edit_form.preview(draft.proposed_recipe.clone()))
            {
                children.extend(super::drafts::review_notices(&preview, &snap, self.palette));
            }
            children.push(
                WidgetNode::text(i18n.t("draft-allergen-warning")).with_style(
                    Typography::CALLOUT_STRONG.with_color(self.palette.accent_terracotta),
                ),
            );
        }
        children.push(
            WidgetNode::text(i18n.t("editor-lines"))
                .with_style(Typography::CALLOUT.with_color(self.palette.ink_secondary)),
        );
        children.extend([
            WidgetNode::component(metadata_section),
            WidgetNode::component(prefs_section),
            rows::structured_rows_panel(sig, &snap, self.palette, ingredients, steps),
        ]);
        WidgetNode::container(children).with_style(Style {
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

pub fn recipe_editor_view(
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let key = sig
        .with_untracked(|s| format!("editor/{:?}/{:?}", s.selected_recipe_id, s.edit_form.draft));
    WidgetNode::keyed_component(
        key,
        NativeRecipeEditor {
            sig,
            palette,
            layout,
        },
    )
}
