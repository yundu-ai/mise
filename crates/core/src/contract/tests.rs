use serde_json::json;

use crate::{
    BUNDLE_SCHEMA_VERSION, BundleMetadata, Collection, CookStep, IngredientLine, NutritionProfile,
    Recipe, RecipeBundleManifest, format_iso8601_duration_secs, parse_iso8601_duration_secs,
};

use super::{
    ContractKind, recipe_to_schema_org, schema_org_to_recipe, validate_bundle_manifest,
    validate_contract_document, validate_embedded_meta_schemas, validate_schema_org_recipe,
};

#[test]
fn embedded_schemas_pass_draft_2020_12_meta_schema() {
    validate_embedded_meta_schemas().expect("both embedded schemas must pass Draft 2020-12 meta");
}

#[test]
fn iso8601_duration_parse_and_format_round_trip() {
    assert_eq!(parse_iso8601_duration_secs("PT45S").unwrap(), 45);
    assert_eq!(parse_iso8601_duration_secs("PT15M").unwrap(), 900);
    assert_eq!(parse_iso8601_duration_secs("PT1H30M").unwrap(), 5_400);
    assert_eq!(parse_iso8601_duration_secs("P1DT2H5S").unwrap(), 93_605);

    assert_eq!(format_iso8601_duration_secs(45), "PT45S");
    assert_eq!(format_iso8601_duration_secs(900), "PT15M");
    assert_eq!(format_iso8601_duration_secs(5_400), "PT1H30M");
    assert_eq!(format_iso8601_duration_secs(93_605), "P1DT2H5S");

    for bad in ["", "P", "PT", "15M", "PT-5M", "PT0S", "PT1.5M", "P1Y"] {
        assert!(
            parse_iso8601_duration_secs(bad).is_err(),
            "duration `{bad}` must be rejected"
        );
    }
}

#[test]
fn schema_org_validation_rejects_invalid_documents() {
    // Missing required `name`.
    let missing_name = json!({
        "@context": "https://schema.org",
        "@type": "Recipe"
    });
    let report = validate_schema_org_recipe(&missing_name);
    assert!(!report.valid);
    assert!(!report.errors.is_empty());

    // Invalid ISO 8601 duration.
    let bad_duration = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "name": "Bad Timer Dish",
        "prepTime": "15 mins"
    });
    let report = validate_schema_org_recipe(&bad_duration);
    assert!(!report.valid);

    // Zero / negative boundary nutrition & yield.
    let bad_bounds = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "name": "Negative Nutrition",
        "recipeYield": 0,
        "nutrition": {
            "@type": "NutritionInformation",
            "calories": -100
        }
    });
    let report = validate_schema_org_recipe(&bad_bounds);
    assert!(!report.valid);
    assert!(report.errors.len() >= 2);
}

#[test]
fn schema_org_bidirectional_round_trip_preserves_nutrition_durations_and_scaling() {
    let mut recipe = Recipe::new("Braised Pork Belly", 4.0, 1_700_000_000_000).unwrap();
    recipe.subtitle = Some("Slow-braised classic".into());
    recipe.prep_duration_secs = Some(900);
    recipe.cook_duration_secs = Some(3_600);
    recipe.total_duration_secs = Some(4_500);
    recipe.nutrition = Some(NutritionProfile {
        serving_size: Some("1 bowl (250 g)".into()),
        calories_kcal: Some(480.0),
        protein_g: Some(26.5),
        fat_g: Some(32.0),
        carbohydrate_g: Some(18.0),
        sodium_mg: Some(740.0),
    });

    let col = Collection::new("Comfort Classics", 1_700_000_000_000).unwrap();
    recipe.collection_ids.push(col.id);

    recipe.ingredients = vec![
        IngredientLine::new("Pork belly", 100.0)
            .unwrap()
            .with_group("Main")
            .with_amount(600.0, "g")
            .unwrap()
            .with_note("cut into 3cm cubes"),
        IngredientLine::new("Scallion", 200.0)
            .unwrap()
            .with_group("Garnish")
            .with_note("a pinch"),
    ];
    recipe.steps = vec![
        CookStep::new("Blanch pork belly in boiling water.", 100.0)
            .unwrap()
            .with_duration_secs(300)
            .unwrap(),
        CookStep::new("Braise covered over low heat until glossy.", 200.0)
            .unwrap()
            .with_duration_secs(3_000)
            .unwrap(),
    ];

    let json_ld = recipe_to_schema_org(&recipe, &[col], &["https://example.com/pork.jpg".into()]);
    let report = validate_schema_org_recipe(&json_ld);
    assert!(
        report.valid,
        "exported JSON-LD must validate: {:?}",
        report.errors
    );
    assert_eq!(json_ld["prepTime"], "PT15M");
    assert_eq!(json_ld["cookTime"], "PT1H");
    assert_eq!(json_ld["totalTime"], "PT1H15M");

    let imported = schema_org_to_recipe(&json_ld, "schema_org_test", 1_700_000_000_100).unwrap();
    assert_eq!(imported.recipe.title, "Braised Pork Belly");
    assert_eq!(imported.recipe.base_servings, 4.0);
    assert_eq!(imported.recipe.prep_duration_secs, Some(900));
    assert_eq!(imported.recipe.cook_duration_secs, Some(3_600));
    assert_eq!(imported.recipe.total_duration_secs, Some(4_500));
    assert_eq!(imported.recipe.nutrition, recipe.nutrition);
    assert_eq!(imported.collection_names, vec!["Comfort Classics"]);
    assert_eq!(imported.image_refs, vec!["https://example.com/pork.jpg"]);

    // Verify dual-state IngredientLine scaling survives round-trip.
    let scaled = imported.recipe.scaled_ingredients(8.0).unwrap();
    assert_eq!(scaled[0].scaled_quantity, Some(1200.0));
    assert_eq!(scaled[0].note.as_deref(), Some("cut into 3cm cubes"));
    assert_eq!(scaled[1].scaled_quantity, None);
    assert_eq!(scaled[1].note.as_deref(), Some("a pinch"));
    assert_eq!(imported.recipe.steps[0].suggested_duration_secs, Some(300));
}

#[test]
fn schema_org_supports_how_to_section_and_plain_text_instructions() {
    let doc = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "name": "Tomato Egg Stir-Fry",
        "recipeYield": "2人份",
        "recipeCategory": "家常小炒, 快手菜",
        "recipeIngredient": [
            "300 g 番茄 (切块)",
            "鸡蛋 3 个",
            "葱花 适量"
        ],
        "recipeInstructions": [
            {
                "@type": "HowToSection",
                "name": "Prep",
                "itemListElement": [
                    { "@type": "HowToStep", "text": "Beat the eggs with salt.", "performTime": "PT2M" }
                ]
            },
            "Stir-fry eggs until set, then fold in tomatoes."
        ],
        "nutrition": {
            "@type": "NutritionInformation",
            "servingSize": "1 plate",
            "calories": "320 kcal",
            "proteinContent": "18 g",
            "sodiumContent": "520 mg"
        },
        "image": [{ "@type": "ImageObject", "url": "images/tomato-egg.jpg" }]
    });

    let imported = schema_org_to_recipe(&doc, "unit", 1_700_000_000_200).unwrap();
    assert_eq!(imported.recipe.base_servings, 2.0);
    assert_eq!(imported.collection_names, vec!["家常小炒", "快手菜"]);
    assert_eq!(imported.recipe.ingredients.len(), 3);
    assert_eq!(imported.recipe.ingredients[0].quantity, Some(300.0));
    assert_eq!(imported.recipe.ingredients[0].note.as_deref(), Some("切块"));
    assert_eq!(imported.recipe.ingredients[1].quantity, Some(3.0));
    assert_eq!(imported.recipe.ingredients[2].quantity, None);
    assert_eq!(imported.recipe.ingredients[2].note.as_deref(), Some("适量"));
    assert_eq!(imported.recipe.steps.len(), 2);
    assert!(imported.recipe.steps[0].instruction.starts_with("[Prep]"));
    assert_eq!(imported.recipe.steps[0].suggested_duration_secs, Some(120));
    assert_eq!(
        imported.recipe.nutrition.as_ref().unwrap().calories_kcal,
        Some(320.0)
    );
}

#[test]
fn bundle_manifest_v2_validates_against_schema() {
    let col = Collection::new("Starter", 1_700_000_000_000).unwrap();
    let mut recipe = Recipe::new("Garlic Greens", 2.0, 1_700_000_000_000).unwrap();
    recipe.collection_ids.push(col.id);
    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: 1_700_000_000_500,
        bundle_meta: Some(BundleMetadata {
            name: "Starter Pack".into(),
            version: Some("1.0.0".into()),
            author: Some("Mise".into()),
            license: Some("CC0-1.0".into()),
            description: None,
            source_url: None,
        }),
        collections: vec![col],
        recipes: vec![recipe],
        cook_logs: Vec::new(),
        media_assets: Vec::new(),
    };

    let val = serde_json::to_value(&manifest).unwrap();
    let report = validate_bundle_manifest(&val);
    assert!(
        report.valid,
        "manifest v2 must validate: {:?}",
        report.errors
    );
    assert_eq!(
        validate_contract_document(&val, None).kind,
        ContractKind::BundleManifestV2
    );
}
