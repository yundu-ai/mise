use mise_core::{
    Collection, CookSession, CookStep, CookingTimer, IngredientLine, Recipe, RecipeDraft,
    RecipeOrigin,
};

use super::DemoTuple;

pub(super) fn build_fixtures() -> DemoTuple {
    let col_quick = Collection::new("Weeknight Fast", 1_000).expect("collection");
    let col_soup = Collection::new("Slow Simmers", 1_000).expect("collection");
    let col_seafood = Collection::new("Light Seafood", 1_000).expect("collection");

    let mut noodles = Recipe::new("Ginger Scallion Noodles", 2.0, 1_000).expect("recipe");
    noodles.subtitle =
        Some("Fragrant seared scallion oil tossed with springy wheat noodles".into());
    noodles.collection_ids = vec![col_quick.id];
    noodles.total_duration_secs = Some(720);
    let wheat = IngredientLine::new("Fresh wheat noodles", 1024.0)
        .unwrap()
        .with_group("Main")
        .with_amount(240.0, "g")
        .unwrap();
    let wheat_id = wheat.id;
    let scallion = IngredientLine::new("Scallions", 2048.0)
        .unwrap()
        .with_group("Oil")
        .with_amount(60.0, "g")
        .unwrap();
    let scallion_id = scallion.id;
    let sauce = IngredientLine::new("Soy sauce blend", 3072.0)
        .unwrap()
        .with_group("Sauce")
        .with_amount(30.0, "ml")
        .unwrap();
    let sauce_id = sauce.id;
    let ginger = IngredientLine::new("Ginger slivers", 4096.0)
        .unwrap()
        .with_group("Oil");
    let ginger_id = ginger.id;
    noodles.ingredients = vec![wheat, scallion, sauce, ginger];
    noodles.steps = vec![
        CookStep::new(
            "Slow-fry scallions and ginger over low heat for 5 min until golden.",
            1024.0,
        )
        .unwrap()
        .with_ingredients(vec![scallion_id, ginger_id])
        .with_duration_secs(300)
        .unwrap(),
        CookStep::new(
            "Swirl in soy sauce blend and simmer gently for 30 seconds.",
            2048.0,
        )
        .unwrap()
        .with_ingredients(vec![sauce_id])
        .with_duration_secs(30)
        .unwrap(),
        CookStep::new(
            "Boil noodles 3 min, drain well, and toss hot with scallion oil.",
            3072.0,
        )
        .unwrap()
        .with_ingredients(vec![wheat_id])
        .with_duration_secs(180)
        .unwrap(),
    ];

    let mut salmon = Recipe::new("Miso Roasted Salmon", 2.0, 1_100).expect("recipe");
    salmon.subtitle = Some("Caramelized white miso glaze, flaky center in 18 minutes".into());
    salmon.collection_ids = vec![col_quick.id, col_seafood.id];
    salmon.total_duration_secs = Some(1_080);
    salmon.ingredients = vec![
        IngredientLine::new("Salmon fillets", 1024.0)
            .unwrap()
            .with_group("Main")
            .with_amount(320.0, "g")
            .unwrap(),
        IngredientLine::new("White miso", 2048.0)
            .unwrap()
            .with_group("Glaze")
            .with_amount(30.0, "g")
            .unwrap(),
        IngredientLine::new("Mirin", 3072.0)
            .unwrap()
            .with_group("Glaze")
            .with_amount(20.0, "ml")
            .unwrap(),
    ];
    salmon.steps = vec![
        CookStep::new(
            "Brush miso-mirin glaze onto salmon and chill 15 min.",
            1024.0,
        )
        .unwrap()
        .with_duration_secs(900)
        .unwrap(),
        CookStep::new(
            "Roast at 200°C for 14 min until blistered and flaky.",
            2048.0,
        )
        .unwrap()
        .with_duration_secs(840)
        .unwrap(),
    ];

    let mut beef = Recipe::new("Braised Beef & Daikon", 4.0, 1_150).expect("recipe");
    beef.subtitle = Some("Tender brisket and sweet radish in a clear Sunday broth".into());
    beef.collection_ids = vec![col_soup.id];
    beef.total_duration_secs = Some(4_500);
    beef.ingredients = vec![
        IngredientLine::new("Beef brisket", 1024.0)
            .unwrap()
            .with_group("Main")
            .with_amount(600.0, "g")
            .unwrap(),
        IngredientLine::new("Daikon radish", 2048.0)
            .unwrap()
            .with_group("Pot")
            .with_amount(400.0, "g")
            .unwrap(),
        IngredientLine::new("Ginger & scallion", 3072.0)
            .unwrap()
            .with_group("Aromatics"),
    ];
    beef.steps = vec![
        CookStep::new(
            "Blanch brisket in cold water with ginger, then rinse cleanly.",
            1024.0,
        )
        .unwrap()
        .with_duration_secs(300)
        .unwrap(),
        CookStep::new(
            "Simmer gently 55 min, add daikon, and simmer 15 min more.",
            2048.0,
        )
        .unwrap()
        .with_duration_secs(4_200)
        .unwrap(),
    ];

    let mut egg = Recipe::new("Silky Steamed Egg", 2.0, 1_180).expect("recipe");
    egg.subtitle = Some("Mirror-smooth custard steamed gently over low heat".into());
    egg.collection_ids = vec![col_quick.id];
    egg.total_duration_secs = Some(600);
    egg.ingredients = vec![
        IngredientLine::new("Large eggs", 1024.0)
            .unwrap()
            .with_group("Custard")
            .with_amount(3.0, "pcs")
            .unwrap(),
        IngredientLine::new("Warm water", 2048.0)
            .unwrap()
            .with_group("Custard")
            .with_amount(220.0, "ml")
            .unwrap(),
        IngredientLine::new("Steamed fish soy", 3072.0)
            .unwrap()
            .with_group("Finish")
            .with_amount(10.0, "ml")
            .unwrap(),
    ];
    egg.steps = vec![
        CookStep::new(
            "Whisk eggs with warm water, strain, and cover tightly.",
            1024.0,
        )
        .unwrap(),
        CookStep::new(
            "Steam 9 min over medium-low heat, rest 2 min, drizzle soy.",
            2048.0,
        )
        .unwrap()
        .with_duration_secs(540)
        .unwrap(),
    ];

    let session = CookSession::start(&noodles, 2.0, 1_200).expect("session");
    let timer = CookingTimer::start(
        "Scallion oil",
        300,
        Some(session.id),
        Some(noodles.steps[0].id),
        1_200,
    )
    .expect("timer");

    let mut ai_recipe = Recipe::new("Miso Butter Salmon (AI Proposal)", 2.0, 1_300).expect("ai");
    ai_recipe.subtitle = Some("Created from leftover white miso and salmon".into());
    ai_recipe.origin = RecipeOrigin::AiGenerated {
        provider: "Apple FoundationModels".into(),
    };
    let draft = RecipeDraft::new(
        None,
        ai_recipe,
        "Mise AI Chef",
        "Waiting for review before saving to library",
        1_300,
    );

    (
        vec![col_quick, col_soup, col_seafood],
        vec![noodles, salmon, beef, egg],
        session,
        timer,
        draft,
        "Pat scallions dry before frying so the oil stays fragrant and clear.",
    )
}
