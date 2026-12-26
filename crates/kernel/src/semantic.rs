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

    b.build()
}
