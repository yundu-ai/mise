use crate::views::PlatformNative;
use crate::{EditorialPalette, MiseScreen, MiseUiState, Space, TapPill, Typography};
use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::{DatePicker, Select, SelectOption, SimpleDate};
use mise_core::MealSlot;

pub(super) struct Schedule {
    pub sig: Signal<MiseUiState>,
    pub palette: EditorialPalette,
}
impl Component for Schedule {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let sig = self.sig;
        let s = sig.get();
        let Some(recipe) = s.selected_recipe_id else {
            return WidgetNode::container(vec![]);
        };
        let entry = s.meal_plan.iter().find(|m| Some(m.id) == s.editing_meal);
        let date = entry
            .map(|m| m.date.clone())
            .unwrap_or_else(|| mise_runtime::local_day(0));
        let id = entry.map(|m| m.id);
        let selected = ctx.use_state(&format!("date-{id:?}-{recipe}"), || {
            let mut parts = date.split('-');
            Signal::new(SimpleDate::new(
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            ))
        });
        let choice = ctx.use_state(&format!("dish-{id:?}-{recipe}"), || {
            Signal::new(recipe.to_string())
        });
        let p = self.palette;
        let mut children = vec![
            WidgetNode::text(s.i18n.t("editor-field-date"))
                .with_style(Typography::CALLOUT.with_color(p.ink_secondary)),
            WidgetNode::component(
                DatePicker::new(selected)
                    .label(s.i18n.t("editor-field-date"))
                    .semantic_key(SemanticKey::new("mise/plan/date").unwrap())
                    .platform_native(),
            ),
        ];
        if id.is_some() {
            children.push(WidgetNode::component(
                Select::new(
                    s.recipes
                        .iter()
                        .map(|r| SelectOption::new(r.id.to_string(), r.title.clone()))
                        .collect(),
                    choice,
                )
                .placeholder(s.i18n.t("meal-swap"))
                .semantic_key(SemanticKey::new("mise/plan/recipe").unwrap())
                .platform_native(),
            ));
        }
        children.push(TapPill::node(
            s.i18n.t("meal-save"),
            p.accent_terracotta,
            p.timer_tray_fg,
            move || {
                let date = selected.get_untracked().format_iso();
                let Ok(rid) = mise_core::RecipeId::parse(&choice.get_untracked()) else {
                    return;
                };
                sig.update(|st| {
                    let success = if let Some(id) = id {
                        let Some(rt) = st.runtime.clone() else { return };
                        st.apply(rt.revise_meal(id, &date, rid, st.detail_servings))
                    } else {
                        st.add_meal_plan(&date, MealSlot::Dinner, rid, st.detail_servings)
                    };
                    if success {
                        st.plan_open = false;
                        st.editing_meal = None;
                        st.screen = MiseScreen::MealPlan;
                    }
                });
            },
        ));
        if let Some(id) = id {
            children.push(TapPill::node(
                s.i18n.t("meal-remove"),
                p.surface_muted,
                p.ink_primary,
                move || {
                    sig.update(|st| {
                        if let Some(rt) = st.runtime.clone() {
                            if st.apply(rt.remove_meal(id)) {
                                st.plan_open = false;
                                st.editing_meal = None;
                                st.screen = MiseScreen::MealPlan;
                            }
                        }
                    })
                },
            ));
        }
        WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                gap: Space::SM,
                ..Default::default()
            })),
            ..Style::empty()
        })
    }
}
