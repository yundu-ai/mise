//! English (`en-US`) copyright-original built-in `StarterPack` contents.

use mise_core::{
    Collection, CollectionId, CookStep, IngredientLine, MiseError, NutritionProfile, Recipe,
};

use super::{
    COL_BRAISE_ID, COL_BREAKFAST_ID, COL_WEEKNIGHT_ID, attach_starter_origin, fixed_collection,
};

pub(super) fn build_pack_contents(
    ts: i64,
) -> Result<(&'static str, Vec<Collection>, Vec<Recipe>), MiseError> {
    let col_weeknight = fixed_collection(COL_WEEKNIGHT_ID, "Weeknight Fast", ts);
    let col_braise = fixed_collection(COL_BRAISE_ID, "Weekend Simmer", ts);
    let col_breakfast = fixed_collection(COL_BREAKFAST_ID, "Morning Ritual", ts);

    let r1 = ginger_scallion_noodles(col_weeknight.id, ts)?;
    let r2 = miso_roasted_salmon(col_weeknight.id, ts)?;
    let r3 = braised_radish_beef(col_braise.id, ts)?;
    let r4 = silky_steamed_egg(col_breakfast.id, ts)?;

    Ok((
        "Copyright-original starter recipes demonstrating scaling, timers, nutrition, and collections.",
        vec![col_weeknight, col_braise, col_breakfast],
        vec![r1, r2, r3, r4],
    ))
}

fn ginger_scallion_noodles(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Ginger Scallion Noodles", 2.0, ts)?;
    r.subtitle = Some("15-min weeknight dinner · fragrant seared scallion oil".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(480);
    r.cook_duration_secs = Some(720);
    r.total_duration_secs = Some(1_200);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 bowl".into()),
        calories_kcal: Some(460.0),
        protein_g: Some(12.5),
        fat_g: Some(16.0),
        carbohydrate_g: Some(66.0),
        sodium_mg: Some(780.0),
    });
    let noodles = IngredientLine::new("Fresh wheat noodles", 100.0)?
        .with_group("Main")
        .with_amount(240.0, "g")?;
    let scallions = IngredientLine::new("Scallions", 200.0)?
        .with_group("Aromatic Oil")
        .with_amount(60.0, "g")?
        .with_note("sliced into 4cm batons");
    let ginger = IngredientLine::new("Young ginger", 250.0)?
        .with_group("Aromatic Oil")
        .with_amount(20.0, "g")?
        .with_note("cut into fine slivers");
    let soy = IngredientLine::new("Light soy sauce", 300.0)?
        .with_group("Sauce")
        .with_amount(2.0, "tbsp")?;
    let sesame = IngredientLine::new("Toasted sesame seeds", 400.0)?
        .with_group("Garnish")
        .with_note("a pinch");
    let step1_ings = vec![scallions.id, ginger.id];
    let step2_ings = vec![noodles.id, soy.id, sesame.id];
    r.ingredients = vec![noodles, scallions, ginger, soy, sesame];
    r.steps = vec![
        CookStep::new(
            "Slow-fry scallions and ginger slivers in neutral oil over low heat until deeply golden.",
            100.0,
        )?
        .with_duration_secs(480)?
        .with_ingredients(step1_ings),
        CookStep::new(
            "Boil wheat noodles until springy, drain well, toss with soy sauce and scallion oil, and garnish with sesame seeds.",
            200.0,
        )?
        .with_duration_secs(240)?
        .with_ingredients(step2_ings),
    ];
    attach_starter_origin(&mut r, "starter/ginger-scallion-noodles");
    Ok(r)
}

fn miso_roasted_salmon(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Miso Roasted Salmon", 2.0, ts)?;
    r.subtitle = Some("Hands-off oven or air-fryer main · glossy and flaky".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(600);
    r.cook_duration_secs = Some(720);
    r.total_duration_secs = Some(1_320);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 fillet".into()),
        calories_kcal: Some(410.0),
        protein_g: Some(36.0),
        fat_g: Some(23.0),
        carbohydrate_g: Some(12.0),
        sodium_mg: Some(690.0),
    });
    let salmon = IngredientLine::new("Salmon fillets", 100.0)?
        .with_group("Fish")
        .with_amount(320.0, "g")?
        .with_note("skin-on, patted dry");
    let miso = IngredientLine::new("White miso paste", 200.0)?
        .with_group("Glaze")
        .with_amount(30.0, "g")?;
    let mirin = IngredientLine::new("Mirin", 300.0)?
        .with_group("Glaze")
        .with_amount(15.0, "ml")?;
    let zest = IngredientLine::new("Citrus zest", 400.0)?
        .with_group("Finish")
        .with_note("grated to taste");
    let step1_ings = vec![salmon.id, miso.id, mirin.id];
    let step2_ings = vec![salmon.id, zest.id];
    r.ingredients = vec![salmon, miso, mirin, zest];
    r.steps = vec![
        CookStep::new(
            "Whisk white miso and mirin into a smooth lacquer and brush evenly over the salmon.",
            100.0,
        )?
        .with_ingredients(step1_ings),
        CookStep::new(
            "Roast at 210C until the miso blisters and the center flakes gently, then finish with citrus zest.",
            200.0,
        )?
        .with_duration_secs(720)?
        .with_ingredients(step2_ings),
    ];
    attach_starter_origin(&mut r, "starter/miso-citrus-salmon");
    Ok(r)
}

fn braised_radish_beef(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Braised Beef & Daikon", 4.0, ts)?;
    r.subtitle = Some("One-pot family simmer · clear broth and sweet radish".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(900);
    r.cook_duration_secs = Some(4_500);
    r.total_duration_secs = Some(5_400);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 bowl".into()),
        calories_kcal: Some(390.0),
        protein_g: Some(34.0),
        fat_g: Some(18.0),
        carbohydrate_g: Some(21.0),
        sodium_mg: Some(640.0),
    });
    let beef = IngredientLine::new("Beef brisket", 100.0)?
        .with_group("Pot")
        .with_amount(700.0, "g")?
        .with_note("cut into 4cm chunks");
    let daikon = IngredientLine::new("Daikon radish", 200.0)?
        .with_group("Pot")
        .with_amount(450.0, "g")?
        .with_note("peeled and rolled");
    let ginger = IngredientLine::new("Ginger slices", 300.0)?
        .with_group("Aromatics")
        .with_amount(25.0, "g")?;
    let pepper = IngredientLine::new("White pepper", 400.0)?
        .with_group("Seasoning")
        .with_note("freshly ground, to taste");
    let step1_ings = vec![beef.id];
    let step2_ings = vec![beef.id, ginger.id];
    let step3_ings = vec![daikon.id, pepper.id];
    r.ingredients = vec![beef, daikon, ginger, pepper];
    r.steps = vec![
        CookStep::new(
            "Start beef brisket in cold water, bring to a rolling boil, and skim cleanly.",
            100.0,
        )?
        .with_duration_secs(600)?
        .with_ingredients(step1_ings),
        CookStep::new(
            "Simmer beef with ginger and aromatics on the lowest flame until fork-tender.",
            200.0,
        )?
        .with_duration_secs(2_700)?
        .with_ingredients(step2_ings),
        CookStep::new(
            "Add daikon chunks, simmer until translucent and saturated with broth, and finish with white pepper.",
            300.0,
        )?
        .with_duration_secs(1_200)?
        .with_ingredients(step3_ings),
    ];
    attach_starter_origin(&mut r, "starter/braised-beef-daikon");
    Ok(r)
}

fn silky_steamed_egg(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Silky Steamed Egg", 2.0, ts)?;
    r.subtitle = Some("Mirror-smooth custard · gentle family breakfast".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(300);
    r.cook_duration_secs = Some(600);
    r.total_duration_secs = Some(900);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 ramekin".into()),
        calories_kcal: Some(155.0),
        protein_g: Some(11.0),
        fat_g: Some(11.5),
        carbohydrate_g: Some(2.0),
        sodium_mg: Some(420.0),
    });
    let eggs = IngredientLine::new("Large eggs", 100.0)?
        .with_group("Custard")
        .with_amount(3.0, "pcs")?;
    let water = IngredientLine::new("Warm water", 200.0)?
        .with_group("Custard")
        .with_amount(240.0, "ml")?
        .with_note("approx. 1.5x egg volume");
    let salt = IngredientLine::new("Fine salt", 250.0)?
        .with_group("Custard")
        .with_note("a pinch");
    let sesame_oil = IngredientLine::new("Sesame oil", 300.0)?
        .with_group("Finish")
        .with_note("a few drops");
    let step1_ings = vec![eggs.id, water.id, salt.id];
    let step2_ings = vec![sesame_oil.id];
    r.ingredients = vec![eggs, water, salt, sesame_oil];
    r.steps = vec![
        CookStep::new(
            "Whisk eggs with warm water and fine salt, strain through a sieve, and cover with a plate.",
            100.0,
        )?
        .with_ingredients(step1_ings),
        CookStep::new(
            "Steam gently over medium-low heat until just set with a slight wobble, then drizzle with sesame oil.",
            200.0,
        )?
        .with_duration_secs(600)?
        .with_ingredients(step2_ings),
    ];
    attach_starter_origin(&mut r, "starter/silky-steamed-egg");
    Ok(r)
}
