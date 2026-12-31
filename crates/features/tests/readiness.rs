//! Persisted UI readiness tests covering U2 (10-dish Chinese benchmark + bilingual precision),
//! U3 (free-launch zero-ad/zero-purchase + offline loop + honest native receipts), and
//! U4 (340-recipe pagination/search/filter/cover-state quick-plan + local shopping refresh).

use mise_core::{
    Collection, CookStep, IngredientLine, MealSlot, MediaId, NativeAdPlacement, NoopPlatformBridge,
    Recipe,
};
use mise_features::{EditRecipeForm, MiseScreen, MiseUiState, ThemeAppearance};
use mise_i18n::{AppLocale, I18nContext};
use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions, format_shopping_list_text_l10n};
use mise_store::MiseStore;
use serde_json::json;
use std::collections::HashSet;

fn open_empty(dir: &tempfile::TempDir) -> MiseUiState {
    let (rt, _) = MiseRuntime::open_persistent(
        dir.path(),
        RuntimeBootstrapOptions {
            seed_starter_pack: false,
            register_builtin_plugins: true,
        },
    )
    .unwrap();
    MiseUiState::from_runtime(rt, 390.0, ThemeAppearance::Light)
}

#[test]
fn u2_ten_chinese_dishes_match_manual_checklist_with_alias_undo_and_bilingual_export() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = open_empty(&dir);
    state.skip_onboarding();

    let dishes = [
        ("番茄炒蛋", "番茄 | 250 g | 切块\n鸡蛋 | 2 个"),
        ("番茄牛腩", "番茄 | 0.5 kg | 去皮\n牛腩 | 400 g"),
        ("番茄蛋汤", "番茄 | 1 个\n盐 | 0.25 勺"),
        ("番茄炒饭", "番茄 | 适量\n米饭 | 1.5 碗"),
        ("葱油拌面", "小葱 | 20 g\n面条 | 200 g"),
        ("洋葱炒肉", "洋葱 | 1 个\n猪肉 | 150 g"),
        ("清蒸鱼", "葱姜丝\n鲈鱼 | 1 条"),
        ("葱花饼", "葱花 | 30 g\n面粉 | 200 g"),
        ("酱油炒饭", "生抽 | 0.01 L\n鸡蛋 | 0.5 个"),
        ("凉拌黄瓜", "生抽 | 5 毫升\n黄瓜 | 1 根"),
    ];

    for (idx, (title, ingredients)) in dishes.iter().enumerate() {
        state.selected_recipe_id = None;
        state.edit_form = EditRecipeForm {
            title: (*title).into(),
            servings: 2.0,
            ingredients: (*ingredients).into(),
            steps: "备菜\n烹制".into(),
            ..Default::default()
        };
        state.save_edit_form();
        let recipe_id = state
            .recipes
            .iter()
            .find(|r| r.title == *title)
            .expect("saved dish")
            .id;
        let date = format!("2026-12-{:02}", 20 + (idx % 7));
        assert!(state.add_meal_plan(&date, MealSlot::Dinner, recipe_id, 2.0));
    }

    drop(state);
    let mut state = open_empty(&dir);
    assert_eq!(state.recipes.len(), 10);
    assert_eq!(state.meal_plan.len(), 10);

    // Every expected ingredient must be present with zero silent omissions.
    let expected_names: HashSet<&str> = [
        "番茄",
        "鸡蛋",
        "牛腩",
        "盐",
        "米饭",
        "小葱",
        "面条",
        "洋葱",
        "猪肉",
        "葱姜丝",
        "鲈鱼",
        "葱花",
        "面粉",
        "生抽",
        "黄瓜",
    ]
    .into_iter()
    .collect();
    let actual_names: HashSet<&str> = state
        .shopping_list
        .iter()
        .map(|i| i.ingredient_name.as_str())
        .collect();
    assert_eq!(actual_names, expected_names);

    // Compatible units merge accurately while incompatible units and "适量" stay separate.
    let tomato = state
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "番茄")
        .unwrap();
    assert_eq!(tomato.amounts.len(), 3);
    assert_eq!(tomato.amounts[0].quantity, Some(750.0));
    assert_eq!(tomato.amounts[0].unit.as_deref(), Some("g"));
    assert_eq!(
        tomato.amounts[0].source_recipes,
        vec!["番茄炒蛋", "番茄牛腩"]
    );
    assert_eq!(tomato.amounts[1].quantity, Some(1.0));
    assert_eq!(tomato.amounts[1].unit.as_deref(), Some("个"));
    assert_eq!(tomato.amounts[2].note.as_deref(), Some("适量"));

    let soy = state
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "生抽")
        .unwrap();
    assert_eq!(soy.amounts[0].quantity, Some(15.0));
    assert_eq!(soy.amounts[0].unit.as_deref(), Some("ml"));

    let eggs = state
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "鸡蛋")
        .unwrap();
    assert_eq!(eggs.amounts[0].quantity, Some(2.5));

    let aromatics = state
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "葱姜丝")
        .unwrap();
    assert_eq!(aromatics.amounts[0].quantity, None);

    // Confirming ambiguous alias merges 葱花 -> 小葱 (50 g) without touching 洋葱, and undo restores.
    state.set_shopping_alias("葱花", true);
    let scallion = state
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "小葱")
        .unwrap();
    assert_eq!(scallion.amounts[0].quantity, Some(50.0));
    assert!(
        state
            .shopping_list
            .iter()
            .any(|i| i.ingredient_name == "洋葱" && i.amounts[0].quantity == Some(1.0))
    );
    state.set_shopping_alias("葱花", false);
    assert_eq!(
        state
            .shopping_list
            .iter()
            .find(|i| i.ingredient_name == "葱花")
            .unwrap()
            .amounts[0]
            .quantity,
        Some(30.0)
    );
    assert_eq!(
        state
            .shopping_list
            .iter()
            .find(|i| i.ingredient_name == "小葱")
            .unwrap()
            .amounts[0]
            .quantity,
        Some(20.0)
    );

    // Bilingual export preserves fractional quantities, notes, and sources.
    for locale in [AppLocale::ZhCn, AppLocale::EnUs] {
        let i18n = I18nContext::new(locale);
        let exported = format_shopping_list_text_l10n(&state.shopping_list, &i18n);
        for token in [
            "750g", "0.25勺", "1.5碗", "2.5个", "15ml", "适量", "切块", "去皮",
        ] {
            assert!(
                exported.contains(token),
                "missing `{token}` in {locale:?} export:\n{exported}"
            );
        }
    }
}

#[test]
fn u3_free_launch_offline_loop_and_honest_native_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let mut state =
        MiseUiState::open_persistent(dir.path(), 390.0, ThemeAppearance::Light).unwrap();
    state.skip_onboarding();

    // 1. Free-launch configuration exposes zero ads/promos and blocks Paywall navigation.
    let mut bridge = NoopPlatformBridge {
        enable_sample_ads: true,
        ..Default::default()
    };
    for screen in MiseScreen::ALL
        .into_iter()
        .filter(|s| *s != MiseScreen::Paywall)
    {
        state.navigate(screen, &mut bridge);
        for placement in [
            NativeAdPlacement::RecipeFeed,
            NativeAdPlacement::ShoppingListFooter,
            NativeAdPlacement::CookLogTimeline,
            NativeAdPlacement::AiQuotaExhausted,
        ] {
            assert!(state.visible_native_ad(placement, &bridge).is_none());
        }
        state.navigate(MiseScreen::Paywall, &mut bridge);
        assert_eq!(state.screen, screen);
    }

    // 2. Complete offline loop: local bundle import, edit, plan, rescale, check, timer, export.
    let bundle_path = dir.path().join("offline.mise");
    std::fs::write(
        &bundle_path,
        mise_store::build_starter_pack_bundle_bytes().unwrap(),
    )
    .unwrap();
    state.import_bundle(Some(bundle_path.to_str().unwrap()));
    assert!(!state.recipes.is_empty());

    let dish_id = state.recipes[0].id;
    assert!(state.add_meal_plan("2026-12-30", MealSlot::Dinner, dish_id, 4.0));
    let original_list = state.shopping_list.clone();
    assert!(!original_list.is_empty());
    state.toggle_shopping_item(original_list[0].id, true);
    state.start_cooking(dish_id, 4.0);
    state.start_step_timer("炖煮", 90);
    assert_eq!(state.tray_timers.len(), 1);

    // 3. Delayed, cancelled, permission-denied, and failed native receipts never fabricate success.
    state.export_reminders();
    assert!(state.export_pending);
    assert_ne!(state.status_banner, Some(state.i18n.t("export-success")));

    state.platform_event(&json!({"event": "reminders", "ok": false}));
    assert!(!state.export_pending);
    assert_eq!(state.status_banner, Some(state.i18n.t("export-failed")));

    for event in ["share-cancelled", "share-error", "share-handed-off"] {
        state.platform_event(&json!({"event": event}));
        assert_eq!(state.status_banner, Some(state.i18n.t(event)));
    }

    // Offline text copy export remains available and original list persists across reopen.
    let text_copy = format_shopping_list_text_l10n(&state.shopping_list, &state.i18n);
    assert!(!text_copy.trim().is_empty());

    drop(state);
    let reopened = MiseUiState::open_persistent(dir.path(), 390.0, ThemeAppearance::Light).unwrap();
    assert_eq!(reopened.meal_plan.len(), 1);
    assert_eq!(reopened.meal_plan[0].servings, 4.0);
    assert!(reopened.shopping_list.iter().any(|i| i.checked));
}

#[test]
fn u4_large_library_pagination_search_cover_states_and_local_shopping_refresh() {
    let dir = tempfile::tempdir().unwrap();
    let db = MiseStore::open(dir.path().join("mise.db")).unwrap();

    let mut weeknight = Collection::new("快手晚餐", 1).unwrap();
    let mut soup_col = Collection::new("暖胃汤品", 2).unwrap();
    db.upsert_collection(&weeknight).unwrap();
    db.upsert_collection(&soup_col).unwrap();

    let decode_fail_media = MediaId::parse("f".repeat(64)).unwrap();
    let unloaded_media = MediaId::parse("a".repeat(64)).unwrap();
    let sharp_media = MediaId::parse("b".repeat(64)).unwrap();

    let mut special_ids = Vec::new();
    db.atomic(|| {
        for idx in 0..340_i64 {
            let title = match idx {
                0 => "有图经典菜".to_string(),
                1 => "无图私房菜".to_string(),
                2 => "加载中封面菜".to_string(),
                3 => "解码失败封面菜".to_string(),
                4 => "这是一道标题特别特别长用于测试卡片排版与快捷排餐按钮不被遮挡的家常菜谱名称"
                    .to_string(),
                _ => format!("家常菜谱 {idx:03}"),
            };
            let mut recipe = Recipe::new(title, 2.0, idx + 1).unwrap();
            let ing_name = if idx == 339 { "藏红花" } else { "青菜" };
            recipe
                .ingredients
                .push(IngredientLine::new(ing_name, 1.0)?.with_amount(200.0, "g")?);
            recipe.steps.push(CookStep::new("下锅翻炒", 1.0)?);

            match idx {
                0 => recipe.cover_media_id = Some(sharp_media.clone()),
                1 => recipe.cover_media_id = None,
                2 => recipe.cover_media_id = Some(unloaded_media.clone()),
                3 => recipe.cover_media_id = Some(decode_fail_media.clone()),
                _ => {}
            }
            if idx % 2 == 0 {
                recipe.collection_ids.push(weeknight.id);
            } else {
                recipe.collection_ids.push(soup_col.id);
            }
            if idx < 5 {
                special_ids.push(recipe.id);
            }
            db.upsert_recipe(&recipe)?;
        }
        Ok(())
    })
    .unwrap();
    weeknight.updated_at_ms += 1;
    soup_col.updated_at_ms += 1;
    drop(db);

    let mut state = open_empty(&dir);
    assert_eq!(state.recipes.len(), 340);

    // Summary-only initialization: non-selected recipes must not preload full step lists.
    let selected = state.selected_recipe_id.unwrap();
    assert!(
        state
            .recipes
            .iter()
            .filter(|r| r.id != selected)
            .all(|r| r.steps.is_empty())
    );

    // Pagination slice consistency (no duplicates, complete coverage).
    let full_filtered = state.library_recipes();
    assert_eq!(full_filtered.len(), 340);
    let page1_ids: HashSet<_> = full_filtered.iter().take(10).map(|r| r.id).collect();
    let page2_ids: HashSet<_> = full_filtered
        .iter()
        .skip(10)
        .take(10)
        .map(|r| r.id)
        .collect();
    assert_eq!(page1_ids.len(), 10);
    assert_eq!(page2_ids.len(), 10);
    assert!(page1_ids.is_disjoint(&page2_ids));

    // Ingredient search finds the 340th recipe without loading all step lists.
    state.set_search_query("藏红花");
    let matched = state.library_recipes();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].title, "家常菜谱 339");

    // Empty-match recovery & collection filtering.
    state.set_search_query("绝对不存在的食材xyz");
    assert!(state.library_recipes().is_empty());
    state.set_search_query("");
    state.selected_collection_id = Some(soup_col.id);
    assert_eq!(state.library_recipes().len(), 170);
    state.selected_collection_id = None;

    // Quick-plan works across all 5 cover/title states and persists exact recipe IDs.
    state.cover_widths.insert(sharp_media, 1200);
    for (idx, rid) in special_ids.iter().enumerate() {
        let date = format!("2026-12-{:02}", 25 + idx);
        assert!(state.add_meal_plan(&date, MealSlot::Dinner, *rid, 2.0));
    }

    // Shopping check refreshes locally without loading unrelated recipe details.
    let item_id = state.shopping_list[0].id;
    state.toggle_shopping_item(item_id, true);
    assert!(state.shopping_list[0].checked);
    let still_selected = state.selected_recipe_id.unwrap();
    assert!(
        state
            .recipes
            .iter()
            .filter(|r| r.id != still_selected)
            .all(|r| r.steps.is_empty()),
        "shopping check must refresh locally without reloading all 340 recipe details"
    );

    drop(state);
    let reopened = open_empty(&dir);
    let planned_ids: HashSet<_> = reopened.meal_plan.iter().map(|m| m.recipe_id).collect();
    for rid in &special_ids {
        assert!(planned_ids.contains(rid));
    }
    assert!(
        reopened
            .shopping_list
            .iter()
            .any(|i| i.id == item_id && i.checked)
    );
}
