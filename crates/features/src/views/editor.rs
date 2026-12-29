//! Recipe edit form using Ironside's `FormSection` + `FormRow` grouped layout and
//! 6 unified OS controls:
//! `TextInput`, `NumberInput`, `TextArea` (`TextInputMode::MultiLine`), `DatePicker`, `Select`, and `Switch`.
//!
//! On Android the Ironside shell has no Native View Island embedder for `.native()` controls yet:
//! the engine only emits placeholder nodes for them, so the form would render blank and stay
//! inert. Android therefore falls back to Ironside's engine-drawn controls (which also go through
//! the shell's IME bridge); other platforms keep opting into OS-native controls.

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
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Space, Typography};

#[cfg(not(target_os = "android"))]
trait PlatformNative: Sized {
    fn platform_native(self) -> Self;
}

#[cfg(not(target_os = "android"))]
macro_rules! impl_platform_native {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl PlatformNative for $ty {
                fn platform_native(self) -> Self {
                    self.native()
                }
            }
        )+
    };
}

#[cfg(not(target_os = "android"))]
impl_platform_native!(TextInput, NumberInput, DatePicker, Select, Switch);

#[cfg(target_os = "android")]
trait PlatformNative: Sized {
    fn platform_native(self) -> Self {
        self
    }
}

#[cfg(target_os = "android")]
impl<T> PlatformNative for T {}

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
            Signal::new(snap.edit_form.servings.max(1.0))
        });
        let notes_ed = ctx.use_state("mise_edit_notes", || {
            let mut ed = TextEditor::new();
            ed.text = snap.edit_form.notes.clone();
            Signal::new(ed)
        });
        let date_sig = ctx.use_state("mise_edit_date", || {
            Signal::new(SimpleDate::new(2026, 12, 28))
        });
        let vis_sig = ctx.use_state("mise_edit_visibility", || {
            Signal::new(snap.edit_form.visibility.as_str().to_string())
        });
        let awake_sig = ctx.use_state("mise_edit_keep_awake", || {
            Signal::new(snap.edit_form.keep_awake)
        });

        let sig = self.sig;

        let lbl_title = i18n.t("editor-field-title");
        let ph_title = i18n.t("editor-field-title-ph");
        let lbl_servings = i18n.t("editor-field-servings");
        let lbl_notes = i18n.t("editor-field-notes");
        let ph_notes = i18n.t("editor-field-notes-ph");
        let lbl_date = i18n.t("editor-field-date");
        let lbl_vis = i18n.t("editor-field-visibility");
        let vis_private = i18n.t("editor-vis-private");
        let vis_unlisted = i18n.t("editor-vis-unlisted");
        let vis_public = i18n.t("editor-vis-public");
        let ph_select = i18n.t("widget-select-placeholder");
        let lbl_awake = i18n.t("editor-field-keep-awake");
        let sw_awake = i18n.t("editor-keep-awake-switch");

        let metadata_section = FormSection::new()
            .header(i18n.t("editor-section-meta"))
            .row(FormRow::new(lbl_title.clone(), move |_| {
                WidgetNode::component(
                    TextInput::new(title_ed)
                        .placeholder(ph_title.clone())
                        .width(field_w)
                        .height(ControlSize::INPUT_HEIGHT)
                        .keyboard_kind(KeyboardKind::Default)
                        .return_key(ReturnKeyKind::Next)
                        .semantic_key(SemanticKey::new("mise/editor/title").expect("valid key"))
                        .label(lbl_title.clone())
                        .on_change(move |val| sig.update(|s| s.edit_form.title = val.to_string()))
                        .platform_native(),
                )
            }))
            .row(FormRow::new(lbl_servings.clone(), move |_| {
                WidgetNode::component(
                    NumberInput::new(servings_sig, 0.5, 48.0)
                        .step(0.5)
                        .precision(1)
                        .semantic_key(SemanticKey::new("mise/editor/servings").expect("valid key"))
                        .label(lbl_servings.clone())
                        .on_change(move |val| sig.update(|s| s.edit_form.servings = val))
                        .platform_native(),
                )
            }))
            .row(FormRow::new(lbl_notes.clone(), move |_| {
                WidgetNode::component(
                    TextInput::new(notes_ed)
                        .mode(TextInputMode::MultiLine)
                        .placeholder(ph_notes.clone())
                        .width(field_w)
                        .height(ControlSize::TEXTAREA_HEIGHT)
                        .semantic_key(SemanticKey::new("mise/editor/notes").expect("valid key"))
                        .label(lbl_notes.clone())
                        .on_change(move |val| sig.update(|s| s.edit_form.notes = val.to_string()))
                        .platform_native(),
                )
            }));

        let prefs_section = FormSection::new()
            .header(i18n.t("editor-section-prefs"))
            .footer(i18n.t("editor-prefs-footer"))
            .row(FormRow::new(lbl_date.clone(), move |_| {
                WidgetNode::component(
                    DatePicker::new(date_sig)
                        .width(ControlSize::DATE_PICKER_WIDTH)
                        .semantic_key(SemanticKey::new("mise/editor/date").expect("valid key"))
                        .label(lbl_date.clone())
                        .platform_native(),
                )
            }))
            .row(FormRow::new(lbl_vis, move |_| {
                WidgetNode::component(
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
                            sig.update(|s| s.edit_form.visibility = vis);
                        }
                    })
                    .platform_native(),
                )
            }))
            .row(FormRow::new(lbl_awake, move |_| {
                WidgetNode::component(
                    Switch::new(sw_awake.clone(), awake_sig)
                        .semantic_key(
                            SemanticKey::new("mise/editor/keep_awake").expect("valid key"),
                        )
                        .on_change(move |checked| sig.update(|s| s.edit_form.keep_awake = checked))
                        .platform_native(),
                )
            }));

        let header_row = WidgetNode::container(vec![
            WidgetNode::text(i18n.t("editor-heading"))
                .with_style(Typography::TITLE_MD.with_color(self.palette.ink_primary)),
            TapPill::node(
                i18n.t("editor-save"),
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

pub fn recipe_editor_view(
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
