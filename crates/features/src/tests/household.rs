use super::*;

#[test]
fn saved_link_and_partial_draft_show_missing_amounts_and_profile_matches() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    s.submit_inbox_capture("https://example.org/peanuts");
    let id = s.pending_drafts[0].id;
    s.i18n = mise_i18n::I18nContext::new(mise_i18n::AppLocale::ZhCn);
    let sig = Signal::new(s);
    let mut rt = Runtime::new();
    rt.mount(TestFeatureHost::new(sig, false));
    let tree = rt.widget_tree().unwrap();
    for expected in ["仅保存来源", "缺少食材", "缺少步骤"] {
        assert!(contains_text(tree, expected), "{expected}");
    }
    sig.update(|s| {
        s.review(id);
        s.edit_form.title = "花生沙拉".into();
        s.edit_form.ingredients = "花生 | 适量\n小葱".into();
        s.edit_form.steps = "拌匀".into();
        s.save_edit_form();
    });
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    s.i18n = mise_i18n::I18nContext::new(mise_i18n::AppLocale::ZhCn);
    s.kitchen_profile.dietary_tags = vec!["Peanut Allergy".into()];
    s.select_recipe(s.recipes.iter().find(|r| r.title == "花生沙拉").unwrap().id);
    s.screen = MiseScreen::RecipeDetail;
    let mut rt = Runtime::new();
    rt.mount(TestFeatureHost::new(Signal::new(s), false));
    let tree = rt.widget_tree().unwrap();
    for expected in [
        "https://example.org/peanuts",
        "忌口提醒：花生",
        "用量待补：小葱",
    ] {
        assert!(contains_text(tree, expected), "{expected}");
    }
    assert!(!contains_text(tree, "用量待补：花生"));
}

#[test]
fn u2_quantities_survive_detail_cooking_shopping_and_export() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    s.skip_onboarding();
    s.selected_recipe_id = None;
    s.edit_form = crate::EditRecipeForm {
        title: "酱汁".into(),
        servings: 2.,
        ingredients:
            "醋 | 0.25 勺\n蒜 | 0.5\n油 | 1.5 ml\n盐 | 适量\n姜\n糖 | 0.0001 g\n芥末 | 1 g".into(),
        steps: "拌入醋".into(),
        ..Default::default()
    };
    s.save_edit_form();
    let id = s.selected_recipe_id.unwrap();
    assert!(s.add_meal_plan(
        &mise_runtime::local_day(0),
        mise_core::MealSlot::Dinner,
        id,
        2.
    ));
    drop(s);
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    s.select_recipe(id);
    s.start_cooking(id, 2.);
    for (locale, unknown) in [
        (mise_i18n::AppLocale::ZhCn, "用量待补"),
        (mise_i18n::AppLocale::EnUs, "Quantity unspecified"),
    ] {
        s.i18n = mise_i18n::I18nContext::new(locale);
        let export = mise_runtime::format_shopping_list_text_l10n(&s.shopping_list, &s.i18n);
        for screen in [
            MiseScreen::RecipeDetail,
            MiseScreen::Cooking,
            MiseScreen::Shopping,
        ] {
            s.screen = screen;
            let mut rt = Runtime::new();
            rt.mount(TestFeatureHost::new(Signal::new(s.clone()), false));
            let tree = rt.widget_tree().unwrap();
            for expected in ["0.25勺", "0.5", "1.5ml", "适量", unknown, "0.0001g", "芥末"] {
                assert!(export.contains(expected), "{expected} missing in {export}");
                assert!(
                    contains_text(tree, expected),
                    "{expected} missing in {screen:?}"
                );
            }
        }
    }
}

#[test]
fn u1_cancelled_reviews_can_be_resumed_without_crossing_sources() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    s.submit_inbox_capture("https://example.org/soup");
    s.submit_inbox_capture("https://example.org/salad");
    let a = s.pending_drafts[0].id;
    let b = s.pending_drafts[1].id;
    let initial = s.recipes.len();
    s.review(a);
    s.edit_form.title = "拌面".into();
    s.edit_form.ingredients = "花生 | 0.5 勺".into();
    s.save_edit_form();
    assert_eq!(s.screen, MiseScreen::EditRecipe);
    s.pause_review();
    s.kitchen_profile.dietary_tags = vec!["花生过敏".into()];
    s.i18n = mise_i18n::I18nContext::new(mise_i18n::AppLocale::ZhCn);
    let mut rt = Runtime::new();
    rt.mount(TestFeatureHost::new(Signal::new(s.clone()), false));
    let tree = rt.widget_tree().unwrap();
    assert!(contains_text(tree, "忌口提醒：花生"));
    assert!(contains_text(tree, "待补全"));
    s.review(b);
    s.edit_form.title = "蛋羹".into();
    s.review(a);
    assert_eq!(s.edit_form.title, "拌面");
    assert_eq!(s.edit_form.ingredients, "花生 | 0.5 勺");
    s.edit_form.steps = "拌匀".into();
    s.save_edit_form();
    assert_eq!(s.recipes.len(), initial + 1);
    s.review(b);
    assert_eq!(s.edit_form.title, "蛋羹");
    assert_eq!(s.edit_form.ingredients, "");
}

#[test]
fn u1_retry_keeps_original_url_and_structured_payload_together() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    let url = "https://example.org/broth";
    let html = r#"<script type="application/ld+json">{"@context":"https://schema.org","@type":"Recipe","name":"清汤","recipeIngredient":["1 g salt"],"recipeInstructions":["Boil"]}</script>"#;
    let raw = format!("{url}\n{html}");
    s.inbox_draft_input = raw.clone();
    s.submit_inbox_capture(" ");
    assert_eq!(s.inbox_draft_input, raw);
    s.submit_inbox_capture(&raw);
    let receipt = s.runtime.as_ref().unwrap().submit_inbox_item(
        mise_core::InboxSourceKind::ShareSheet,
        "花生汤",
        Some("https://example.org/nut"),
    );
    assert!(receipt.applied);
    drop(s);
    let s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    assert_eq!(s.pending_drafts.len(), 2);
    for (title, link) in [("清汤", url), ("花生汤", "https://example.org/nut")] {
        let draft = s
            .pending_drafts
            .iter()
            .find(|d| d.proposed_recipe.title == title)
            .unwrap();
        let source = &s.sources[&draft.id];
        assert!(source.contains(title));
        assert_eq!(source.matches(link).count(), 1);
    }
}

#[test]
fn explicit_ingredient_links_override_incidental_words_in_a_step() {
    let mut recipe = Recipe::new("双味汁", 2., 0).unwrap();
    let salt = IngredientLine::new("盐", 1.)
        .unwrap()
        .with_amount(0.25, "勺")
        .unwrap();
    let sugar = IngredientLine::new("糖", 2.)
        .unwrap()
        .with_amount(1.5, "勺")
        .unwrap();
    recipe.steps.push(
        mise_core::CookStep::new("用第一份调料，糖留到最后", 1.)
            .unwrap()
            .with_ingredients(vec![salt.id]),
    );
    recipe.ingredients = vec![salt, sugar];
    let mut s = MiseUiState::with_sample_recipe(recipe);
    s.screen = MiseScreen::Cooking;
    s.viewport_width = 390.0;
    let mut rt = Runtime::new();
    rt.mount(TestFeatureHost::new(Signal::new(s.clone()), false));
    let tree = rt.widget_tree().unwrap();
    assert!(contains_text(tree, "盐 · 0.25勺"));
    assert!(!contains_text(tree, "糖 · 1.5勺"));

    s.viewport_width = 1040.0;
    let mut wide_rt = Runtime::new();
    wide_rt.mount(TestFeatureHost::new(Signal::new(s), false));
    let wide_tree = wide_rt.widget_tree().unwrap();
    assert!(contains_text(wide_tree, "0.25勺"));
    assert!(!contains_text(wide_tree, "1.5勺"));
}
