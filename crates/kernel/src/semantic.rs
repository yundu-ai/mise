//! SemanticTree projection for `MiseKernelApp`.

use ironside_core::semantic::{
    SemanticKey, SemanticNodeDraft, SemanticRole, SemanticState, SemanticTree, SemanticTreeBuilder,
    SemanticTreeError,
};
use mise_core::DraftStatus;

use crate::MiseKernelApp;

fn semantic_node(key: &str, role: SemanticRole) -> Result<SemanticNodeDraft, SemanticTreeError> {
    let key = SemanticKey::new(key).map_err(SemanticTreeError::InvalidKey)?;
    Ok(SemanticNodeDraft::new(key, role))
}

pub(crate) fn build_tree(app: &MiseKernelApp) -> Result<SemanticTree, SemanticTreeError> {
    let mut b = SemanticTreeBuilder::new();
    let root = b.set_root(semantic_node("mise", SemanticRole::Document)?.with_label("Mise"))?;
    let profile = app.kitchen_profile();

    let profile_node = semantic_node("mise/profile", SemanticRole::Status)?
        .with_label("Kitchen Profile")
        .with_value(format!(
            "role:{} | household:{} | home:{} | onboarded:{} | dev_mode:{}",
            profile.role.as_str(),
            profile.household_size,
            profile.default_home_tab(),
            profile.onboarding_completed,
            profile.is_developer_mode_visible(),
        ));
    b.add_child(root, profile_node)?;

    if profile.is_developer_mode_visible() {
        b.add_child(
            root,
            semantic_node("mise/developer_tools", SemanticRole::Status)?
                .with_label("Developer & MCP Tools")
                .with_value("enabled"),
        )?;
    }

    let library = b.add_child(
        root,
        semantic_node("mise/library", SemanticRole::List)?.with_label("Recipe Library"),
    )?;
    let collections = b.add_child(
        root,
        semantic_node("mise/collections", SemanticRole::List)?.with_label("Collections"),
    )?;
    let sessions = b.add_child(
        root,
        semantic_node("mise/sessions", SemanticRole::List)?.with_label("Active Cook Sessions"),
    )?;
    let timer_tray = b.add_child(
        root,
        semantic_node("mise/timer_tray", SemanticRole::Status)?.with_label("Global Timer Tray"),
    )?;
    let drafts_node = b.add_child(
        root,
        semantic_node("mise/drafts", SemanticRole::List)?.with_label("Pending Recipe Drafts"),
    )?;
    let meal_plan_node = b.add_child(
        root,
        semantic_node("mise/meal_plan", SemanticRole::List)?.with_label("Weekly Meal Plan"),
    )?;
    let shopping_node = b.add_child(
        root,
        semantic_node("mise/shopping_list", SemanticRole::List)?.with_label("Shopping List"),
    )?;

    if let Ok(recipes) = app.store.search_recipes(&app.active_query()) {
        for recipe in recipes {
            let node_key = format!("mise/recipe/{}", recipe.id);
            let node = semantic_node(&node_key, SemanticRole::ListItem)?
                .with_label(recipe.title)
                .with_value(format!("{} servings", recipe.base_servings));
            b.add_child(library, node)?;
        }
    }

    if let Ok(cols) = app.store.list_collections() {
        for col in cols {
            let node_key = format!("mise/collection/{}", col.id);
            let node = semantic_node(&node_key, SemanticRole::ListItem)?.with_label(col.name);
            b.add_child(collections, node)?;
        }
    }

    for session in app.sessions.values() {
        let node_key = format!("mise/session/{}", session.id);
        let st = SemanticState {
            selected: app.active_session_id == Some(session.id),
            ..SemanticState::default()
        };
        let node = semantic_node(&node_key, SemanticRole::ListItem)?
            .with_label(session.recipe_title.clone())
            .with_state(st)
            .with_value(format!(
                "{} servings · {} steps done",
                session.target_servings,
                session.completed_steps.len()
            ));
        b.add_child(sessions, node)?;
    }

    for timer in app.timers.values().filter(|t| t.is_visible_in_tray()) {
        let node_key = format!("mise/timer/{}", timer.id);
        let secs = timer.remaining_ms / 1_000;
        let node = semantic_node(&node_key, SemanticRole::Status)?
            .with_label(timer.label.clone())
            .with_value(format!("{:?}:{secs}s", timer.status));
        b.add_child(timer_tray, node)?;
    }

    for proposal in app
        .drafts
        .values()
        .filter(|d| d.status == DraftStatus::Pending)
    {
        let node_key = format!("mise/draft/{}", proposal.id);
        let node = semantic_node(&node_key, SemanticRole::ListItem)?
            .with_label(proposal.proposed_recipe.title.clone())
            .with_value(proposal.proposed_by.clone());
        b.add_child(drafts_node, node)?;
    }

    if let Ok(entries) = app.store.list_meal_plan_range(None, None) {
        for entry in entries {
            let node_key = format!("mise/meal_plan/{}", entry.id);
            let node = semantic_node(&node_key, SemanticRole::ListItem)?
                .with_label(format!("{} {}", entry.date, entry.slot.as_str()))
                .with_value(format!("{} servings", entry.servings));
            b.add_child(meal_plan_node, node)?;
        }
    }

    if let Ok(items) = app.store.list_shopping_items() {
        for item in items {
            let node_key = format!("mise/shopping/{}", item.id);
            let node = semantic_node(&node_key, SemanticRole::ListItem)?
                .with_label(item.ingredient_name)
                .with_value(format!(
                    "{} | checked:{} | pantry:{}",
                    item.aisle.as_str(),
                    item.checked,
                    item.in_pantry
                ));
            b.add_child(shopping_node, node)?;
        }
    }

    b.build()
}
