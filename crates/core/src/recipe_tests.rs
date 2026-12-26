use crate::{CookStep, IngredientLine, Recipe, RecipeOrigin, position_between};

#[test]
fn dual_state_ingredient_scaling_preserves_notes_and_rejects_invalid_servings() {
    let mut recipe = Recipe::new("Braised Pork Belly", 2.0, 1_000).expect("recipe");
    let pork = IngredientLine::new("Pork Belly", 1024.0)
        .expect("line")
        .with_group("Main")
        .with_amount(500.0, "g")
        .expect("amount")
        .with_note("cut into 3cm cubes");
    let salt = IngredientLine::new("Sea Salt", 2048.0)
        .expect("line")
        .with_group("Seasoning")
        .with_note("适量");
    recipe.ingredients = vec![pork, salt];

    let scaled = recipe.scaled_ingredients(3.0).expect("scale to 3");
    assert_eq!(scaled[0].scaled_quantity, Some(750.0));
    assert_eq!(scaled[0].unit.as_deref(), Some("g"));
    assert_eq!(scaled[0].note.as_deref(), Some("cut into 3cm cubes"));
    assert_eq!(scaled[1].scaled_quantity, None);
    assert_eq!(scaled[1].note.as_deref(), Some("适量"));

    // Canonical base recipe must remain untouched.
    assert_eq!(recipe.base_servings, 2.0);
    assert_eq!(recipe.ingredients[0].quantity, Some(500.0));

    assert!(recipe.scaled_ingredients(0.0).is_err());
    assert!(recipe.scaled_ingredients(-2.0).is_err());
    assert!(recipe.scaled_ingredients(f64::NAN).is_err());
}

#[test]
fn cow_fork_creates_independent_recipe_with_origin_and_remapped_step_links() {
    let mut original = Recipe::new("Sourdough Boule", 1.0, 1_000).expect("recipe");
    let flour = IngredientLine::new("Bread Flour", position_between(None, None))
        .expect("flour")
        .with_amount(500.0, "g")
        .expect("amt");
    let flour_id = flour.id;
    original.ingredients.push(flour);
    original.steps.push(
        CookStep::new("Autolyse flour and water", position_between(None, None))
            .expect("step")
            .with_ingredients(vec![flour_id])
            .with_duration_secs(1800)
            .expect("duration"),
    );

    let mut forked = original.fork(Some("Chef Lin".into()), 2_000);
    assert_ne!(forked.id, original.id);
    assert_ne!(forked.ingredients[0].id, original.ingredients[0].id);
    assert_ne!(forked.steps[0].id, original.steps[0].id);
    assert_eq!(
        forked.steps[0].ingredient_ids,
        vec![forked.ingredients[0].id]
    );
    assert_eq!(
        forked.origin,
        RecipeOrigin::Forked {
            source_recipe_id: original.id.to_string(),
            source_author: Some("Chef Lin".into()),
        }
    );

    // Mutating fork must never affect original.
    forked.title = "My Country Sourdough".into();
    assert_eq!(original.title, "Sourdough Boule");
}
