use ironside_core::widget::{WidgetKind, WidgetTree};
use ironside_engine::runtime::Runtime;
use mise_features::{MiseScreen, ThemeAppearance};

use crate::MobileApp;

fn contains_text(tree: &WidgetTree, needle: &str) -> bool {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, needle: &str) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if let WidgetKind::Text(ref t) = *w.kind() {
            if t.contains(needle) {
                return true;
            }
        }
        w.children().iter().any(|&c| walk(tree, c, needle))
    }
    walk(tree, tree.root_id(), needle)
}

fn contains_semantic_key(tree: &WidgetTree, key: &str) -> bool {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, key: &str) -> bool {
        let Some(w) = tree.get(id) else {
            return false;
        };
        if w.semantic_key().is_some_and(|k| k.as_str() == key)
            || w.semantics().is_some_and(|s| s.key.as_str() == key)
        {
            return true;
        }
        w.children().iter().any(|&c| walk(tree, c, key))
    }
    walk(tree, tree.root_id(), key)
}

#[test]
fn phone_viewport_uses_bottom_tab_bar_and_ipad_landscape_activates_master_detail() {
    // 1. iPhone portrait (390pt) -> bottom 4-tab bar, no tablet top bar.
    let phone = MobileApp::with_demo_viewport(390.0, MiseScreen::MealPlan, ThemeAppearance::Light);
    let mut rt_phone = Runtime::new();
    rt_phone.mount(phone);
    let phone_tree = rt_phone.widget_tree().expect("phone tree");
    assert!(contains_semantic_key(
        phone_tree,
        "mise/mobile/bottom_tab_bar"
    ));
    assert!(!contains_semantic_key(phone_tree, "mise/mobile/tablet_nav"));
    assert!(contains_text(phone_tree, "今晚吃什么"));

    // 2. iPad landscape (1024pt) -> top tablet segmented nav + desktop-like two-pane Master-Detail!
    let ipad =
        MobileApp::with_demo_viewport(1024.0, MiseScreen::RecipeDetail, ThemeAppearance::Light);
    let mut rt_ipad = Runtime::new();
    rt_ipad.mount(ipad);
    let ipad_tree = rt_ipad.widget_tree().expect("ipad tree");
    assert!(!contains_semantic_key(
        ipad_tree,
        "mise/mobile/bottom_tab_bar"
    ));
    assert!(contains_semantic_key(ipad_tree, "mise/mobile/tablet_nav"));
    // Both master list items AND active recipe detail render together side-by-side.
    assert!(contains_text(ipad_tree, "清炖白萝卜牛腩"));
    assert!(contains_text(ipad_tree, "食材清单"));
    assert!(contains_text(ipad_tree, "烹饪步骤"));

    // 3. CookSession hides bottom bar & guarantees zero ads.
    let cook = MobileApp::with_demo_viewport(390.0, MiseScreen::Cooking, ThemeAppearance::Light);
    let mut rt_cook = Runtime::new();
    rt_cook.mount(cook);
    let cook_tree = rt_cook.widget_tree().expect("cook tree");
    assert!(!contains_semantic_key(
        cook_tree,
        "mise/mobile/bottom_tab_bar"
    ));
    assert!(!contains_text(cook_tree, "推广"));
}

#[test]
fn mobile_english_locale_renders_zero_leaked_chinese_copy() {
    for width in [390.0, 1024.0] {
        for screen in MiseScreen::ALL {
            let app = MobileApp::with_demo_viewport_locale(
                width,
                screen,
                ThemeAppearance::Light,
                mise_i18n::AppLocale::EnUs,
            );
            let mut rt = Runtime::new();
            rt.mount(app);
            let tree = rt.widget_tree().expect("mobile en tree");
            let leaked = collect_cjk_texts(tree);
            assert!(
                leaked.is_empty(),
                "leaked CJK text on mobile width={width} screen={screen:?} (en-US): {leaked:?}"
            );
        }
    }
}

fn collect_cjk_texts(tree: &WidgetTree) -> Vec<String> {
    fn walk(tree: &WidgetTree, id: ironside_core::types::WidgetId, out: &mut Vec<String>) {
        let Some(w) = tree.get(id) else {
            return;
        };
        if let WidgetKind::Text(ref t) = *w.kind() {
            if t != "简体中文" && t.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)) {
                out.push(t.clone());
            }
        }
        for &c in w.children() {
            walk(tree, c, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, tree.root_id(), &mut out);
    out
}

#[test]
fn phone_library_keeps_large_imports_browsable_before_onboarding() {
    let phone = MobileApp::with_demo_viewport(390.0, MiseScreen::Library, ThemeAppearance::Light);
    phone.state_signal().update(|state| {
        state.kitchen_profile.onboarding_completed = false;
        state.collections = (0..15)
            .map(|i| mise_core::Collection::new(format!("Category {i}"), 0).unwrap())
            .collect();
        let sample = state.recipes[0].clone();
        state.recipes = (1..=13)
            .map(|i| {
                let mut recipe = sample.clone();
                recipe.id = mise_core::RecipeId::new();
                recipe.title = format!("Dish {i}");
                recipe.cover_media_id =
                    Some(mise_core::MediaId::parse(format!("{i:064x}")).unwrap());
                recipe
            })
            .collect();
    });
    phone.state_signal().with_untracked(|state| {
        let first = state.missing_covers(state.library_limit);
        assert_eq!(first.len(), 10);
        assert_eq!(first.last(), state.cover_key(&state.recipes[9]).as_ref());
        assert_eq!(state.missing_covers(20).len(), 13);
    });
    let mut runtime = Runtime::new();
    runtime.mount(phone);
    let tree = runtime.widget_tree().unwrap();
    assert!(contains_text(tree, "更多 ▾"));
    assert!(!contains_text(tree, "Category 14"));
    assert!(contains_text(tree, "Dish 10"));
    assert!(!contains_text(tree, "Dish 11"));
    assert!(contains_semantic_key(tree, "mise/library/more/10"));
    assert!(contains_text(tree, "查看更多菜谱"));
}

#[test]
fn phone_library_prioritizes_sharp_covers_before_decoding() {
    let phone = MobileApp::with_demo_viewport(402.0, MiseScreen::Library, ThemeAppearance::Light);
    phone.state_signal().update(|state| {
        let sample = state.recipes[0].clone();
        state.recipes.clear();
        for width in [180, 1136, 228] {
            let mut recipe = sample.clone();
            recipe.id = mise_core::RecipeId::new();
            let id = mise_core::MediaId::parse(format!("{width:064x}")).unwrap();
            state.cover_widths.insert(id.clone(), width);
            recipe.cover_media_id = Some(id);
            state.recipes.push(recipe);
        }
        let ordered = state.library_recipes();
        assert_eq!(ordered[0].id, state.recipes[1].id);
        assert!(!state.thumbnail_only(ordered[0]));
        assert!(state.thumbnail_only(ordered[1]));
        assert_eq!(ordered[1].id, state.recipes[0].id);
        assert_eq!(
            state.missing_covers(1)[0],
            state.cover_key(ordered[0]).unwrap()
        );
    });
}

#[test]
fn switching_category_resets_only_the_library_scroll_position() {
    let phone = MobileApp::with_demo_viewport(402.0, MiseScreen::Library, ThemeAppearance::Light);
    let state = phone.state_signal();
    let mut rt = Runtime::new();
    rt.mount(phone);
    fn scroll_id(
        tree: &WidgetTree,
        id: ironside_core::types::WidgetId,
    ) -> Option<ironside_core::types::WidgetId> {
        let node = tree.get(id)?;
        if node
            .semantic_key()
            .is_some_and(|key| key.as_str() == "mise/tab/library/scroll")
        {
            return Some(id);
        }
        node.children().iter().find_map(|&id| scroll_id(tree, id))
    }
    let viewport = |rt: &Runtime| {
        let tree = rt.widget_tree().unwrap();
        scroll_id(tree, tree.root_id()).unwrap()
    };
    let first = viewport(&rt);
    state.update(|s| s.library_limit += 10);
    rt.update();
    assert_eq!(first, viewport(&rt));
    state.update(|s| s.selected_collection_id = Some(s.collections[0].id));
    rt.update();
    assert_ne!(first, viewport(&rt));
}

#[test]
fn generated_cover_requires_matching_import_and_preserves_hd_source() {
    let phone = MobileApp::with_demo_viewport(402.0, MiseScreen::Library, ThemeAppearance::Light);
    phone.state_signal().update(|state| {
        let mut recipe = state.recipes[0].clone();
        recipe.title = "三色虾仁".into();
        let id = mise_core::MediaId::parse("a".repeat(64)).unwrap();
        recipe.cover_media_id = Some(id.clone());
        state.cover_widths.insert(id.clone(), 180);
        assert!(!state.illustrated(&recipe));
        recipe.origin = mise_core::RecipeOrigin::Imported {
            source_label: "cooklikehoc".into(),
            source_recipe_id: Some("蒸菜/三色虾仁.md".into()),
            source_content_hash: None,
        };
        assert!(state.illustrated(&recipe));
        state.cover_widths.insert(id, 1200);
        assert!(!state.illustrated(&recipe));
    });
}

#[test]
fn rapid_tab_changes_mount_only_the_current_text_control() {
    let phone = MobileApp::with_demo_viewport(390., MiseScreen::Library, ThemeAppearance::Light);
    let state = phone.state_signal();
    state.update(|s| {
        s.search_query = "鸡蛋".into();
        s.inbox_draft_input = "葱油面\n面条200克".into();
    });
    let mut runtime = Runtime::new();
    runtime.mount(phone);
    for i in 0..32 {
        let inbox = i % 2 == 0;
        state.update(|s| {
            s.screen = if inbox {
                MiseScreen::InboxSync
            } else {
                MiseScreen::Library
            }
        });
        runtime.update();
        let tree = runtime.widget_tree().unwrap();
        assert_eq!(contains_semantic_key(tree, "mise/library/search"), !inbox);
        assert_eq!(
            contains_semantic_key(tree, "mise/inbox/capture_input"),
            inbox
        );
        state.with_untracked(|s| {
            assert_eq!(s.search_query, "鸡蛋");
            assert_eq!(s.inbox_draft_input, "葱油面\n面条200克");
        });
    }
}

#[test]
fn unloaded_cover_still_offers_tonight_on_phone_and_tablet() {
    for width in [390., 1024.] {
        let app = MobileApp::with_demo_viewport(width, MiseScreen::Library, ThemeAppearance::Light);
        app.state_signal().update(|s| {
            s.recipes.truncate(1);
            s.recipes[0].cover_media_id = Some(mise_core::MediaId::parse("a".repeat(64)).unwrap());
            s.selected_collection_id = None;
        });
        let mut runtime = Runtime::new();
        runtime.mount(app);
        assert!(contains_text(runtime.widget_tree().unwrap(), "＋ 今晚"));
    }
}

#[test]
fn keyboard_and_reader_can_change_servings_and_keep_selection_across_split() {
    use ironside_core::{
        component::{Key, Modifiers},
        semantic::SemanticRole,
        types::WidgetId,
    };
    fn find(tree: &WidgetTree, id: WidgetId) -> Option<WidgetId> {
        let w = tree.get(id)?;
        if w.semantics().is_some_and(|s| {
            s.role == SemanticRole::Button && s.label.as_deref() == Some("增加用餐人数")
        }) {
            return Some(id);
        }
        w.children().iter().find_map(|&child| find(tree, child))
    }
    let app = MobileApp::with_demo_viewport(599., MiseScreen::RecipeDetail, ThemeAppearance::Light);
    let sig = app.state_signal();
    sig.update(|s| {
        s.search_query = "三文鱼".into();
        s.selected_collection_id = s.collections.first().map(|c| c.id);
        s.edit_form.title = "未保存草稿标题".into();
        s.edit_form.ingredients = "番茄 | 250 g".into();
    });
    let initial = sig.get_untracked();
    let mut rt = Runtime::new();
    rt.mount(app);
    for width in [599., 600., 601., 599.] {
        sig.update(|s| s.viewport_width = width);
        rt.update();
        let tree = rt.widget_tree().unwrap();
        let id = find(tree, tree.root_id()).expect("named servings control");
        let target = rt.nearest_focusable(id).expect("keyboard focus");
        rt.set_focus(Some(target)).unwrap();
        rt.dispatch_keyboard(Key::Enter, Modifiers::default())
            .unwrap();
        rt.update();
    }
    let after = sig.get_untracked();
    assert_eq!(after.selected_recipe_id, initial.selected_recipe_id);
    assert_eq!(after.detail_servings, initial.detail_servings + 4.);
    assert_eq!(after.active_cook_step, initial.active_cook_step);
    assert_eq!(after.tray_timers, initial.tray_timers);
    assert_eq!(after.search_query, "三文鱼");
    assert_eq!(after.selected_collection_id, initial.selected_collection_id);
    assert_eq!(after.edit_form.title, "未保存草稿标题");
    assert_eq!(after.edit_form.ingredients, "番茄 | 250 g");
}

#[test]
#[ignore = "Release timing for the compact category feed, no GPU presentation"]
fn large_library_search_shows_only_the_visible_page() {
    let phone = MobileApp::with_demo_viewport(390.0, MiseScreen::Library, ThemeAppearance::Light);
    let signal = phone.state_signal();
    signal.update(|state| {
        state.collections = vec![mise_core::Collection::new("Dinner", 0).unwrap()];
        let sample = state.recipes[0].clone();
        state.recipes = (0..3000)
            .map(|i| {
                let mut recipe = sample.clone();
                recipe.id = mise_core::RecipeId::new();
                recipe.title = format!("Dinner {i:04}");
                recipe
            })
            .collect();
    });
    let mut runtime = Runtime::new();
    runtime.mount(phone);
    let mut samples = Vec::new();
    for i in 0..32 {
        let query = if i % 2 == 0 { "2999" } else { "" };
        let start = std::time::Instant::now();
        signal.update(|state| state.set_search_query(query));
        runtime.update();
        if i >= 2 {
            samples.push(start.elapsed());
        }
        let tree = runtime.widget_tree().unwrap();
        assert_eq!(contains_text(tree, "Dinner 2999"), !query.is_empty());
        assert_eq!(contains_text(tree, "Dinner 0000"), query.is_empty());
        assert!(!contains_text(tree, "Dinner 0020"));
    }
    samples.sort_unstable();
    eprintln!(
        "3000 recipes, search + rebuild p50 {:?}, p95 {:?}",
        samples[14], samples[28]
    );
}

#[test]
fn cooking_step_and_running_timer_survive_window_changes() {
    let app = MobileApp::with_demo_viewport(599., MiseScreen::RecipeDetail, ThemeAppearance::Light);
    let sig = app.state_signal();
    sig.update(|s| {
        let id = s.recipes.iter().find(|r| r.steps.len() >= 2).unwrap().id;
        s.start_cooking(id, 2.);
        s.active_cook_step = 1;
        s.start_step_timer("分栏测试", 120);
    });
    let before = sig.get_untracked();
    assert!(before.cooking_id.is_some());
    assert!(before.tray_timers.iter().any(|t| t.label == "分栏测试"));
    let step = &before.selected_recipe().unwrap().steps[1].instruction;
    let mut rt = Runtime::new();
    rt.mount(app);
    for width in [599., 600., 601., 599.] {
        sig.update(|s| s.viewport_width = width);
        rt.update();
        let current = sig.get_untracked();
        assert_eq!(current.selected_recipe_id, before.selected_recipe_id);
        assert_eq!(current.cooking_id, before.cooking_id);
        assert_eq!(current.active_cook_step, 1);
        assert_eq!(current.tray_timers, before.tray_timers);
        assert!(contains_text(rt.widget_tree().unwrap(), step));
    }
}

#[test]
fn editor_keeps_native_title_and_focus_across_split() {
    use ironside_core::{
        component::Event,
        native_control::{NativeControlEvent, NativeControlKind},
        types::WidgetId,
    };
    fn title(tree: &WidgetTree, id: WidgetId) -> Option<WidgetId> {
        let w = tree.get(id)?;
        if w.semantics()
            .is_some_and(|s| s.key.as_str() == "mise/editor/title")
        {
            return Some(id);
        }
        w.children().iter().find_map(|&c| title(tree, c))
    }
    let app = MobileApp::with_demo_viewport(599., MiseScreen::EditRecipe, ThemeAppearance::Light);
    let sig = app.state_signal();
    let mut rt = Runtime::new();
    rt.mount(app);
    let tree = rt.widget_tree().unwrap();
    let target = title(tree, tree.root_id()).unwrap();
    rt.set_focus(Some(target)).unwrap();
    let draft = "鱼丸豆腐汤";
    rt.dispatch_event(Event::NativeControl(NativeControlEvent::TextChanged {
        widget_id: target,
        value: draft.into(),
        revision: 1,
    }))
    .unwrap();
    rt.update();
    for width in [599., 600., 601., 599.] {
        sig.update(|s| s.viewport_width = width);
        rt.update();
        let tree = rt.widget_tree().unwrap();
        assert_eq!(title(tree, tree.root_id()), Some(target), "width {width}");
        assert_eq!(rt.focused_widget(), Some(target));
        assert_eq!(sig.get_untracked().edit_form.title, draft);
        let descriptor = tree
            .get(target)
            .unwrap()
            .semantics()
            .unwrap()
            .native_control
            .as_ref()
            .unwrap();
        assert!(
            matches!(&descriptor.kind, NativeControlKind::TextInput {value,..} if value == draft)
        );
    }
}

#[test]
#[cfg(any(target_os = "ios", target_os = "macos"))]
fn saved_recipe_offers_all_file_formats_on_phone_and_split_detail() {
    let dir = tempfile::tempdir().unwrap();
    let app = MobileApp::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    let state = app.state_signal();
    state.update(|s| {
        s.skip_onboarding();
        let id = s.runtime.as_ref().unwrap().snapshot().recipes[0].id;
        s.select_recipe(id);
        s.screen = MiseScreen::RecipeDetail;
    });
    let mut rt = Runtime::new();
    rt.mount(app);
    for width in [390., 1024.] {
        state.update(|s| s.viewport_width = width);
        rt.update();
        for label in [".mise", ".md", ".jsonld"] {
            assert!(
                contains_text(rt.widget_tree().unwrap(), label),
                "{width} {label}"
            );
        }
    }
}
