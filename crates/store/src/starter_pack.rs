//! Copyright-original built-in `StarterPack` packaged as a valid `.mise` v2 `RecipeBundle`.

use std::collections::BTreeMap;

use mise_core::{
    BUNDLE_SCHEMA_VERSION, BundleMetadata, Collection, CollectionId, CookStep, IngredientLine,
    MiseError, NutritionProfile, Recipe, RecipeBundleManifest, RecipeOrigin,
};
use serde::{Deserialize, Serialize};

use crate::{BundleImportReport, MediaStore, MiseStore, import_mise_bundle, pack_manifest_to_zip};

pub const META_STARTER_PACK_SEEDED: &str = "starter_pack_seeded";
pub const STARTER_PACK_SOURCE_LABEL: &str = "mise.starter_pack";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarterPackSeedReport {
    pub seeded: bool,
    pub already_initialized: bool,
    pub import_report: Option<BundleImportReport>,
}

/// Builds the copyright-original built-in `StarterPack` as a deterministic `.mise` v2 ZIP archive.
pub fn build_starter_pack_bundle_bytes() -> Result<Vec<u8>, MiseError> {
    let ts = 1_735_000_000_000_i64;
    let col_weeknight = fixed_collection(
        "10000000-0000-4000-8000-000000000001",
        "Weeknight Staples",
        ts,
    );
    let col_braise = fixed_collection(
        "10000000-0000-4000-8000-000000000002",
        "Slow Weekend Braises",
        ts,
    );
    let col_breakfast = fixed_collection(
        "10000000-0000-4000-8000-000000000003",
        "Morning Comfort",
        ts,
    );

    let r1 = starter_ginger_scallion_noodles(col_weeknight.id, ts)?;
    let r2 = starter_miso_roasted_salmon(col_weeknight.id, ts)?;
    let r3 = starter_braised_radish_beef(col_braise.id, ts)?;
    let r4 = starter_silky_steamed_egg(col_breakfast.id, ts)?;

    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: ts,
        bundle_meta: Some(BundleMetadata {
            name: "Mise Starter Pack".into(),
            version: Some("2.0.0".into()),
            author: Some("Mise Original Kitchen".into()),
            license: Some("CC0-1.0".into()),
            description: Some(
                "Copyright-original starter recipes demonstrating scaling, timers, nutrition, and collections."
                    .into(),
            ),
            source_url: None,
        }),
        collections: vec![col_weeknight, col_braise, col_breakfast],
        recipes: vec![r1, r2, r3, r4],
        cook_logs: Vec::new(),
        media_assets: Vec::new(),
    };

    pack_manifest_to_zip(&manifest, &BTreeMap::new())
}

/// Seeds the built-in `StarterPack` exactly once per store using persisted `app_meta`.
///
/// If the user later deletes all starter recipes, subsequent launches observe
/// `starter_pack_seeded = "1"` and never re-insert them automatically.
pub fn seed_starter_pack_if_needed(
    store: &MiseStore,
    media: &MediaStore,
    now_ms: i64,
) -> Result<StarterPackSeedReport, MiseError> {
    if store.get_app_meta(META_STARTER_PACK_SEEDED)?.as_deref() == Some("1") {
        return Ok(StarterPackSeedReport {
            seeded: false,
            already_initialized: true,
            import_report: None,
        });
    }

    let bytes = build_starter_pack_bundle_bytes()?;
    let report = import_mise_bundle(store, media, &bytes, STARTER_PACK_SOURCE_LABEL, now_ms)?;
    store.set_app_meta(META_STARTER_PACK_SEEDED, "1")?;

    Ok(StarterPackSeedReport {
        seeded: true,
        already_initialized: false,
        import_report: Some(report),
    })
}

/// Explicitly reloads the built-in `StarterPack` on user demand (idempotent & conflict-safe).
pub fn reload_starter_pack(
    store: &MiseStore,
    media: &MediaStore,
    now_ms: i64,
) -> Result<BundleImportReport, MiseError> {
    let bytes = build_starter_pack_bundle_bytes()?;
    let report = import_mise_bundle(store, media, &bytes, STARTER_PACK_SOURCE_LABEL, now_ms)?;
    store.set_app_meta(META_STARTER_PACK_SEEDED, "1")?;
    Ok(report)
}

fn fixed_collection(uuid_str: &str, name: &str, ts: i64) -> Collection {
    Collection {
        id: CollectionId::parse(uuid_str).expect("valid static UUID"),
        name: name.to_string(),
        created_at_ms: ts,
        updated_at_ms: ts,
    }
}

fn attach_starter_origin(recipe: &mut Recipe, slug: &str) {
    let hash = recipe.content_fingerprint();
    recipe.origin = RecipeOrigin::Imported {
        source_label: STARTER_PACK_SOURCE_LABEL.into(),
        source_recipe_id: Some(slug.into()),
        source_content_hash: Some(hash),
    };
}

fn starter_ginger_scallion_noodles(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Ginger Scallion Oil Noodles", 2.0, ts)?;
    r.subtitle = Some("Crisp shallot-scallion oil folded through chewy wheat noodles".into());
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

fn starter_miso_roasted_salmon(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("White Miso Citrus Salmon", 2.0, ts)?;
    r.subtitle = Some("Caramelized sweet miso glaze with yuzu zest".into());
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

fn starter_braised_radish_beef(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Clear-Broth Braised Beef & Daikon", 4.0, ts)?;
    r.subtitle = Some("Warm winter claypot with star anise and sweet winter radish".into());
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

fn starter_silky_steamed_egg(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("Silky Savory Steamed Egg Custard", 2.0, ts)?;
    r.subtitle = Some("Mirror-smooth warm custard finished with sesame oil".into());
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
