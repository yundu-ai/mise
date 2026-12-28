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
    r.ingredients = vec![
        IngredientLine::new("Fresh wheat noodles", 100.0)?
            .with_group("Main")
            .with_amount(240.0, "g")?,
        IngredientLine::new("Scallions", 200.0)?
            .with_group("Aromatic Oil")
            .with_amount(60.0, "g")?
            .with_note("sliced into 4cm batons"),
        IngredientLine::new("Light soy sauce", 300.0)?
            .with_group("Sauce")
            .with_amount(2.0, "tbsp")?,
        IngredientLine::new("Toasted sesame seeds", 400.0)?
            .with_group("Garnish")
            .with_note("a pinch"),
    ];
    r.steps = vec![
        CookStep::new(
            "Slow-fry scallions and ginger slivers in neutral oil over low heat until deeply golden.",
            100.0,
        )?
        .with_duration_secs(480)?,
        CookStep::new(
            "Boil wheat noodles until springy, drain well, and toss immediately with soy sauce and scallion oil.",
            200.0,
        )?
        .with_duration_secs(240)?,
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
    r.ingredients = vec![
        IngredientLine::new("Salmon fillets", 100.0)?
            .with_group("Fish")
            .with_amount(320.0, "g")?
            .with_note("skin-on, patted dry"),
        IngredientLine::new("White miso paste", 200.0)?
            .with_group("Glaze")
            .with_amount(30.0, "g")?,
        IngredientLine::new("Mirin", 300.0)?
            .with_group("Glaze")
            .with_amount(15.0, "ml")?,
        IngredientLine::new("Citrus zest", 400.0)?
            .with_group("Finish")
            .with_note("grated to taste"),
    ];
    r.steps = vec![
        CookStep::new(
            "Whisk white miso and mirin into a smooth lacquer and brush evenly over the salmon.",
            100.0,
        )?,
        CookStep::new(
            "Roast at 210C until the miso blisters and the center flakes gently.",
            200.0,
        )?
        .with_duration_secs(720)?,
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
    r.ingredients = vec![
        IngredientLine::new("Beef brisket", 100.0)?
            .with_group("Pot")
            .with_amount(700.0, "g")?
            .with_note("cut into 4cm chunks"),
        IngredientLine::new("Daikon radish", 200.0)?
            .with_group("Pot")
            .with_amount(450.0, "g")?
            .with_note("peeled and rolled"),
        IngredientLine::new("Ginger slices", 300.0)?
            .with_group("Aromatics")
            .with_amount(25.0, "g")?,
        IngredientLine::new("White pepper", 400.0)?
            .with_group("Seasoning")
            .with_note("freshly ground, to taste"),
    ];
    r.steps = vec![
        CookStep::new(
            "Start beef brisket in cold water, bring to a rolling boil, and skim cleanly.",
            100.0,
        )?
        .with_duration_secs(600)?,
        CookStep::new(
            "Simmer beef with ginger and aromatics on the lowest flame until fork-tender.",
            200.0,
        )?
        .with_duration_secs(2_700)?,
        CookStep::new(
            "Add daikon chunks and simmer until translucent and saturated with broth.",
            300.0,
        )?
        .with_duration_secs(1_200)?,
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
    r.ingredients = vec![
        IngredientLine::new("Large eggs", 100.0)?
            .with_group("Custard")
            .with_amount(3.0, "pcs")?,
        IngredientLine::new("Warm water", 200.0)?
            .with_group("Custard")
            .with_amount(240.0, "ml")?
            .with_note("approx. 1.5x egg volume"),
        IngredientLine::new("Sesame oil", 300.0)?
            .with_group("Finish")
            .with_note("a few drops"),
    ];
    r.steps = vec![
        CookStep::new(
            "Whisk eggs with warm water and fine salt, strain through a sieve, and cover with a plate.",
            100.0,
        )?,
        CookStep::new(
            "Steam gently over medium-low heat until just set with a slight wobble.",
            200.0,
        )?
        .with_duration_secs(600)?,
    ];
    attach_starter_origin(&mut r, "starter/silky-steamed-egg");
    Ok(r)
}
