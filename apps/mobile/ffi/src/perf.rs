//! Controlled isolated-database performance harness helpers for physical iOS benchmarking.
//!
//! Only invoked when the iOS host is launched with `--mise-perf-bench`. Refuses to operate
//! unless the target directory contains a `.performance` sentinel file, guaranteeing user
//! kitchen data in Application Support is never touched.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use mise_core::{CookStep, IngredientLine, MealSlot, Recipe};
use mise_features::{MiseScreen, MiseUiState, ThemeAppearance};

use crate::{MOBILE_PLACEHOLDER_WIDTH, MobilePlatformCapabilities, UI_HANDLES, runtime_slot};

static PERF_DATA_DIR_OVERRIDE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn override_slot() -> &'static Mutex<Option<PathBuf>> {
    PERF_DATA_DIR_OVERRIDE.get_or_init(|| Mutex::new(None))
}

pub(crate) fn active_data_dir() -> PathBuf {
    if let Ok(guard) = override_slot().lock()
        && let Some(dir) = guard.as_ref()
    {
        return dir.clone();
    }
    mise_runtime::default_data_dir()
}

#[allow(unsafe_code)]
fn validated_perf_dir(dir_utf8: *const c_char) -> Option<PathBuf> {
    if dir_utf8.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees a valid NUL-terminated UTF-8 C string.
    let raw = unsafe { CStr::from_ptr(dir_utf8) }.to_str().ok()?;
    let path = PathBuf::from(raw);
    if !path.is_dir() || !path.join(".performance").is_file() {
        return None;
    }
    Some(path)
}

pub(crate) fn seed_base_dir(dir: &Path) -> bool {
    seed_tier(dir, 4)
}

pub(crate) fn seed_tier(dir: &Path, count: u32) -> bool {
    if !matches!(count, 4 | 340 | 3000) {
        return false;
    }
    if !dir.join(".performance").is_file() || dir.join("mise.db").symlink_metadata().is_ok() {
        return false;
    }
    let Ok(mut state) = MiseUiState::open_persistent_with_capabilities(
        dir,
        MOBILE_PLACEHOLDER_WIDTH,
        ThemeAppearance::Light,
        Box::new(MobilePlatformCapabilities::default()),
    ) else {
        return false;
    };
    if state.recipes.len() != 4 {
        return false;
    }
    state.skip_onboarding();
    let first_id = state.recipes[0].id;
    if !state.add_meal_plan("2026-12-30", MealSlot::Dinner, first_id, 2.0) {
        return false;
    }
    let Some(runtime) = state.runtime.as_ref() else {
        return false;
    };
    for i in 4..count {
        let Ok(mut recipe) = Recipe::new(format!("测试菜 {i:04}"), 2., i64::from(i)) else {
            return false;
        };
        let Ok(line) = IngredientLine::new("青菜", 1.).and_then(|line| line.with_amount(200., "g"))
        else {
            return false;
        };
        let Ok(step) = CookStep::new("煮熟", 1.) else {
            return false;
        };
        recipe.ingredients.push(line);
        recipe.steps.push(step);
        if !runtime.save_editor(&recipe, true, None).applied {
            return false;
        }
    }
    let snapshot = runtime.library_snapshot();
    snapshot.recipes.len() == count as usize && !snapshot.shopping_list.is_empty()
}

/// Seeds a fresh isolated `.performance` directory with the 4 StarterPack recipes,
/// skipped onboarding, and 1 planned dinner generating a non-empty ShoppingList.
///
/// # Safety
/// `dir_utf8` must be a valid NUL-terminated UTF-8 C string pointing to a directory
/// containing a `.performance` sentinel file.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_perf_seed_base(dir_utf8: *const c_char) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(dir) = validated_perf_dir(dir_utf8) else {
            return false;
        };
        seed_base_dir(&dir)
    }))
    .unwrap_or(false)
}

/// Creates a verified benchmark tier using the same actions as the recipe editor.
///
/// # Safety
/// `dir_utf8` must be a valid NUL-terminated UTF-8 string naming an isolated directory.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_perf_seed_tier(dir_utf8: *const c_char, count: u32) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        validated_perf_dir(dir_utf8).is_some_and(|dir| seed_tier(&dir, count))
    }))
    .unwrap_or(false)
}

/// Points the shared runtime at an isolated `.performance` directory and drops any
/// cached `MiseRuntime` so the next `IronsideViewController` cold-opens the SQLite copy.
///
/// # Safety
/// `dir_utf8` must be NULL (to clear override) or a valid NUL-terminated UTF-8 C string
/// pointing to a directory containing a `.performance` sentinel file.
/// Call on the UI thread after unmounting the previous benchmark controller.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_perf_reset_data_dir(dir_utf8: *const c_char) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        let next = if dir_utf8.is_null() {
            None
        } else {
            let Some(dir) = validated_perf_dir(dir_utf8) else {
                return false;
            };
            Some(dir)
        };
        let Ok(mut runtime) = runtime_slot().lock() else {
            return false;
        };
        let Ok(mut directory) = override_slot().lock() else {
            return false;
        };
        // Never reclassify a mounted production UI as a benchmark session.
        if directory.is_none()
            && (runtime.is_some() || UI_HANDLES.with(|slot| slot.borrow().is_some()))
        {
            return false;
        }
        let previous = std::mem::replace(&mut *directory, next);
        let cached = runtime.take();
        drop(directory);
        drop(runtime);
        // The host unmounts the old controller before resetting its isolated database.
        // Its root Signal was allocated outside a scope and is only a Copy handle.
        if previous.is_some()
            && let Some(handles) = UI_HANDLES.with(|slot| slot.take())
        {
            handles.state.dispose();
        }
        drop(cached);
        true
    }))
    .unwrap_or(false)
}

/// Executes one controlled benchmark action (`shop` / `check` / `restore` / `input`)
/// against the live mounted `MobileApp` state and asserts the domain postcondition.
///
/// # Safety
/// `action_utf8` must be a valid NUL-terminated UTF-8 C string.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_perf_action(action_utf8: *const c_char) -> bool {
    if action_utf8.is_null() {
        return false;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(directory) = override_slot().lock() else {
            return false;
        };
        if !directory
            .as_ref()
            .is_some_and(|path| path.join(".performance").is_file())
        {
            return false;
        }
        drop(directory);
        // SAFETY: Caller guarantees a valid NUL-terminated UTF-8 C string.
        let Ok(action) = unsafe { CStr::from_ptr(action_utf8) }.to_str() else {
            return false;
        };
        UI_HANDLES.with(|slot| {
            let borrow = slot.borrow();
            let Some(handles) = borrow.as_ref() else {
                return false;
            };
            match action {
                "shop" => {
                    handles.state.update(|st| st.screen = MiseScreen::Shopping);
                    handles.state.with_untracked(|st| {
                        st.screen == MiseScreen::Shopping && !st.shopping_list.is_empty()
                    })
                }
                "check" => {
                    let Some(first_id) = handles
                        .state
                        .with_untracked(|st| st.shopping_list.first().map(|item| item.id))
                    else {
                        return false;
                    };
                    handles.state.update(|st| {
                        st.toggle_shopping_item(first_id, true);
                    });
                    handles
                        .state
                        .with_untracked(|st| st.shopping_list.first().is_some_and(|i| i.checked))
                }
                "restore" => {
                    let dir = active_data_dir();
                    let width = handles.state.with_untracked(|st| st.viewport_width);
                    let safe_top = handles.state.with_untracked(|st| st.safe_area_top);
                    let safe_bottom = handles.state.with_untracked(|st| st.safe_area_bottom);
                    let Ok(mut reopened) = MiseUiState::open_persistent_with_capabilities(
                        &dir,
                        width,
                        ThemeAppearance::Light,
                        Box::new(MobilePlatformCapabilities::default()),
                    ) else {
                        return false;
                    };
                    if !reopened.shopping_list.first().is_some_and(|i| i.checked) {
                        return false;
                    }
                    reopened.safe_area_top = safe_top;
                    reopened.safe_area_bottom = safe_bottom;
                    reopened.screen = MiseScreen::Library;
                    reopened.index_cover_widths();
                    if let Some(rt) = reopened.runtime.clone()
                        && let Ok(mut rt_guard) = runtime_slot().lock()
                    {
                        *rt_guard = Some(rt);
                    }
                    handles.state.set(reopened);
                    true
                }
                "input" => {
                    handles
                        .state
                        .update(|st| st.set_search_query("面".to_owned()));
                    handles
                        .state
                        .with_untracked(|st| st.search_query.contains('面'))
                }
                _ => false,
            }
        })
    }))
    .unwrap_or(false)
}
