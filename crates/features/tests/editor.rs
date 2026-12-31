//! Integration tests for natural-language ingredient parsing, structured ingredient/step row
//! editing, and preserving step durations + ingredient links when editing step instructions.

use mise_core::MealSlot;
use mise_features::{EditRecipeForm, MiseScreen, MiseUiState, ThemeAppearance};

#[test]
fn natural_ingredient_editor_round_trips_without_pipes_across_reopen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("natural-editor");
    let rid = {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
        st.selected_recipe_id = None;
        st.edit_form = EditRecipeForm {
            title: "家常萝卜炖牛腩".into(),
            servings: 2.0,
            ingredients: "200g 面粉\n白萝卜 400g 滚刀切块\n生抽 1.5 勺\n盐 少许".into(),
            steps: "焯水后小火慢炖 40 分钟\n加入白萝卜再炖 15 分钟".into(),
            ..Default::default()
        };
        st.save_edit_form();
        assert_eq!(st.screen, MiseScreen::RecipeDetail);
        assert!(
            !st.edit_form.ingredients.contains('|'),
            "natural editor formatting must not emit pipe syntax"
        );
        st.selected_recipe_id.expect("saved recipe id")
    };

    let mut reopened =
        MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
    reopened.select_recipe(rid);
    let recipe = reopened.selected_recipe().expect("reopened recipe").clone();
    assert_eq!(recipe.ingredients.len(), 4);
    assert_eq!(recipe.ingredients[0].name, "面粉");
    assert_eq!(recipe.ingredients[0].quantity, Some(200.0));
    assert_eq!(recipe.ingredients[0].unit.as_deref(), Some("g"));
    assert_eq!(recipe.ingredients[1].name, "白萝卜");
    assert_eq!(recipe.ingredients[1].quantity, Some(400.0));
    assert_eq!(recipe.ingredients[1].note.as_deref(), Some("滚刀切块"));
    assert_eq!(recipe.ingredients[2].quantity, Some(1.5));
    assert_eq!(recipe.ingredients[3].quantity, None);
    assert_eq!(recipe.ingredients[3].note.as_deref(), Some("少许"));

    assert!(reopened.add_meal_plan(&mise_runtime::local_day(0), MealSlot::Dinner, rid, 4.0));
    let radish = reopened
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "白萝卜")
        .expect("scaled radish in shopping list");
    assert_eq!(radish.amounts[0].quantity, Some(800.0));
}

#[test]
fn editing_cook_step_instruction_preserves_duration_and_ingredient_links_across_reopen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("step-preserve");
    let (rid, expected_duration, expected_links) = {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
        let rid = st.recipes[0].id;
        st.select_recipe(rid);
        let original = st.selected_recipe().expect("starter recipe").clone();
        let step0 = &original.steps[0];
        assert!(step0.suggested_duration_secs.is_some());
        assert!(!step0.ingredient_ids.is_empty());
        let expected_duration = step0.suggested_duration_secs;
        let expected_links = step0.ingredient_ids.clone();

        let mut new_lines: Vec<String> = st.edit_form.steps.lines().map(str::to_owned).collect();
        new_lines[0] = "冷锅小火慢熬香葱与嫩姜至金黄酥香".into();
        st.edit_form.set_steps_text(new_lines.join("\n"));
        st.save_edit_form();
        assert_eq!(st.screen, MiseScreen::RecipeDetail);
        (rid, expected_duration, expected_links)
    };

    let mut reopened =
        MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
    reopened.select_recipe(rid);
    let saved = reopened.selected_recipe().expect("reopened recipe");
    assert_eq!(
        saved.steps[0].instruction,
        "冷锅小火慢熬香葱与嫩姜至金黄酥香"
    );
    assert_eq!(saved.steps[0].suggested_duration_secs, expected_duration);
    assert_eq!(saved.steps[0].ingredient_ids, expected_links);
}

#[test]
fn structured_editor_rows_add_remove_adjust_and_link_across_reopen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("structured-rows");
    let (rid, added_ing_id) = {
        let mut st =
            MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
        let rid = st.recipes[0].id;
        st.select_recipe(rid);
        let initial_ing_count = st.edit_form.ingredient_rows.len();
        let initial_step_count = st.edit_form.step_rows.len();

        st.edit_form
            .add_ingredient_row("花生油", Some(30.0), Some("ml"), Some("冷锅下"));
        assert_eq!(st.edit_form.ingredient_rows.len(), initial_ing_count + 1);
        st.edit_form
            .adjust_ingredient_quantity(initial_ing_count, 10.0);
        let added_ing_id = st.edit_form.ingredient_rows[initial_ing_count].id;

        st.edit_form.add_step_row("出锅前淋热油激香", Some(60));
        assert_eq!(st.edit_form.step_rows.len(), initial_step_count + 1);
        st.edit_form.adjust_step_duration(initial_step_count, 120);
        st.edit_form
            .toggle_step_ingredient(initial_step_count, added_ing_id);

        st.edit_form
            .add_ingredient_row("临时测试料", Some(5.0), Some("g"), None);
        st.edit_form.remove_ingredient_row(initial_ing_count + 1);

        st.save_edit_form();
        assert_eq!(st.screen, MiseScreen::RecipeDetail);
        (rid, added_ing_id)
    };

    let mut reopened =
        MiseUiState::open_persistent(&data_dir, 1040.0, ThemeAppearance::Light).unwrap();
    reopened.select_recipe(rid);
    let saved = reopened.selected_recipe().expect("reopened recipe");
    let oil = saved
        .ingredients
        .iter()
        .find(|i| i.name == "花生油")
        .expect("saved structured ingredient");
    assert_eq!(oil.quantity, Some(40.0));
    assert_eq!(oil.unit.as_deref(), Some("ml"));
    assert_eq!(oil.note.as_deref(), Some("冷锅下"));
    assert!(!saved.ingredients.iter().any(|i| i.name == "临时测试料"));

    let last_step = saved.steps.last().expect("saved structured step");
    assert_eq!(last_step.instruction, "出锅前淋热油激香");
    assert_eq!(last_step.suggested_duration_secs, Some(180));
    assert!(last_step.ingredient_ids.contains(&added_ing_id));
}
