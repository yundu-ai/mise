use super::{AppController, IronsideAppHandle, MiseScreen, MiseUiState, UI_HANDLES};
use ironside_core::{types::WidgetId, widget::WidgetTree};
use mise_core::{CollectionId, RecipeId};
use mise_features::media::CoverKey;
use mise_features::media::{DecodedDishTexture, decode_covers};
use std::thread::JoinHandle;

type Batch = Vec<(CoverKey, DecodedDishTexture)>;

#[derive(PartialEq)]
struct Request {
    screen: MiseScreen,
    category: Option<CollectionId>,
    recipe: Option<RecipeId>,
    query: String,
    limit: usize,
}

#[derive(Default)]
pub(super) struct Loader {
    job: Option<JoinHandle<Batch>>,
    requested: Option<Request>,
}

fn find(tree: &WidgetTree, id: WidgetId, key: &str) -> Option<WidgetId> {
    let widget = tree.get(id)?;
    if widget.semantic_key().is_some_and(|k| k.as_str() == key)
        || widget.semantics().is_some_and(|s| s.key.as_str() == key)
    {
        return Some(id);
    }
    widget
        .children()
        .iter()
        .find_map(|&child| find(tree, child, key))
}

fn reached_marker(controller: &AppController, limit: usize) -> Option<bool> {
    let app = controller.app()?;
    let tree = app.runtime().widget_tree()?;
    let viewport = find(tree, tree.root_id(), "mise/tab/library/scroll")?;
    let offset = app.runtime().scroll_offset(viewport).y;
    if offset <= 0.0 {
        return Some(false);
    }
    let marker = find(tree, viewport, &format!("mise/library/more/{limit}"))?;
    let bounds = app.layout().geometry(viewport)?.rect;
    let top = app.layout().geometry(marker)?.rect.y;
    Some(top <= bounds.y + bounds.height + offset)
}

/// # Safety
/// The iOS main thread must supply its live, exclusively borrowed Ironside handle.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_load_covers(handle: *mut IronsideAppHandle) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // SAFETY: The caller owns the live handle for this synchronous callback.
        let Some(handle) = (unsafe { handle.as_mut() }) else {
            return;
        };
        let controller = handle.controller_mut();
        UI_HANDLES.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(ui) = guard.as_mut() else { return };
            let loader = &mut ui.covers;
            if loader.job.as_ref().is_some_and(|job| !job.is_finished()) {
                return;
            }
            if let Some(job) = loader.job.take() {
                let batch = job.join().unwrap_or_default();
                ui.state.update(|state| {
                    for (id, tex) in batch {
                        controller.preload_rgba_texture(tex.id, tex.width, tex.height, tex.rgba);
                        state.loaded_covers.insert(id, tex.id);
                    }
                });
                return;
            }
            let Some((screen, category, recipe, limit)) = ui.state.with_untracked(|s| {
                matches!(
                    s.screen,
                    MiseScreen::Library | MiseScreen::MealPlan | MiseScreen::RecipeDetail
                )
                .then_some((
                    s.screen,
                    s.selected_collection_id,
                    s.selected_recipe_id,
                    s.library_limit,
                ))
            }) else {
                return;
            };
            let next = if screen == MiseScreen::Library
                && reached_marker(controller, limit) == Some(true)
            {
                limit + MiseUiState::LIBRARY_BATCH
            } else {
                limit
            };
            let unchanged = ui.state.with_untracked(|s| {
                loader.requested.as_ref().is_some_and(|last| {
                    last.screen == screen
                        && last.category == category
                        && last.recipe == recipe
                        && last.limit == next
                        && last.query == s.search_query
                })
            });
            if unchanged {
                return;
            }
            loader.requested = Some(Request {
                screen,
                category,
                recipe,
                limit: next,
                query: ui.state.with_untracked(|s| s.search_query.clone()),
            });
            if next != limit {
                ui.state.update(|s| s.library_limit = next);
            }
            ui.state.with_untracked(|s| {
                let Some(runtime) = s.runtime.clone() else {
                    return;
                };
                let ids = s.missing_covers(next);
                if ids.is_empty() {
                    return;
                }
                let start = s.loaded_covers.len();
                loader.job = Some(std::thread::spawn(move || {
                    decode_covers(&runtime, ids, start)
                }));
            });
        });
    }));
}
