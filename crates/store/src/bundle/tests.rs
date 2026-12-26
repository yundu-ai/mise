use mise_core::{CookLog, CookStep, IngredientLine, Recipe, RecipeOrigin};
use tempfile::tempdir;

use super::zip_io::write_zip;
use super::{
    export_mise_bundle, export_recipe_markdown, import_mise_bundle, import_recipe_markdown,
};
use crate::{MediaStore, MiseStore};

fn sample_png() -> Vec<u8> {
    let img = image::RgbImage::from_pixel(40, 40, image::Rgb([220, 140, 60]));
    let mut cur = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut cur, image::ImageFormat::Png)
        .unwrap();
    cur.into_inner()
}

#[test]
fn mise_bundle_exports_imports_deduplicates_media_and_rejects_path_traversal() {
    let dir_src = tempdir().unwrap();
    let dir_dst = tempdir().unwrap();
    let src_store = MiseStore::open(dir_src.path().join("src.db")).unwrap();
    let src_media = MediaStore::open(dir_src.path().join("media")).unwrap();
    let dst_store = MiseStore::open(dir_dst.path().join("dst.db")).unwrap();
    let dst_media = MediaStore::open(dir_dst.path().join("media")).unwrap();

    let asset = src_media
        .ingest_image(&src_store, &sample_png(), 1_000)
        .unwrap();
    let mut recipe = Recipe::new("Matcha Basque Cheesecake", 6.0, 1_000).unwrap();
    recipe.cover_media_id = Some(asset.id.clone());
    recipe.ingredients = vec![
        IngredientLine::new("Cream Cheese", 1024.0)
            .unwrap()
            .with_group("Batter")
            .with_amount(450.0, "g")
            .unwrap(),
        IngredientLine::new("Vanilla", 2048.0)
            .unwrap()
            .with_group("Batter")
            .with_note("少许"),
    ];
    recipe.steps = vec![
        CookStep::new("Bake at 220C until deeply caramelized", 1024.0)
            .unwrap()
            .with_duration_secs(1500)
            .unwrap(),
    ];
    src_store.upsert_recipe(&recipe).unwrap();

    let log = CookLog::new(
        recipe.id,
        1_500,
        Some(5),
        "Custard center set overnight",
        vec![asset.id.clone()],
    )
    .unwrap();
    src_store.upsert_cook_log(&log).unwrap();

    let bundle_bytes =
        export_mise_bundle(&src_store, &src_media, &[recipe.id], true, 2_000).unwrap();

    let report =
        import_mise_bundle(&dst_store, &dst_media, &bundle_bytes, "friend.mise", 3_000).unwrap();
    assert_eq!(report.imported_recipe_ids.len(), 1);
    assert_eq!(report.imported_cook_logs, 1);
    assert_eq!(report.imported_media_assets, 1);

    let imported_id = report.imported_recipe_ids[0];
    assert_ne!(imported_id, recipe.id);
    let imported = dst_store.get_recipe(imported_id).unwrap().unwrap();
    assert_eq!(imported.title, "Matcha Basque Cheesecake");
    assert_eq!(
        imported.origin,
        RecipeOrigin::Imported {
            source_label: "friend.mise".into()
        }
    );
    assert!(dst_media.read_blob(&asset.id).unwrap().is_some());

    // Malicious path traversal archive must be rejected before mutating dst_store.
    let mut bad_zip = write_zip(&[("manifest.json", b"{}")]).unwrap();
    // Corrupt the entry name in-place to simulate `../evil.txt`
    let evil_zip = {
        let needle = b"manifest.json";
        let replacement = b"../evil.jsonl";
        for i in 0..=bad_zip.len() - needle.len() {
            if &bad_zip[i..i + needle.len()] == needle {
                bad_zip[i..i + needle.len()].copy_from_slice(replacement);
            }
        }
        bad_zip
    };
    assert!(import_mise_bundle(&dst_store, &dst_media, &evil_zip, "evil.mise", 4_000).is_err());
    assert_eq!(
        dst_store.search_recipes(&Default::default()).unwrap().len(),
        1
    );
}

#[test]
fn markdown_round_trip_preserves_dual_state_ingredients_and_step_durations() {
    let mut recipe = Recipe::new("Scallion Oil Noodles", 2.0, 1_000).unwrap();
    recipe.subtitle = Some("Shanghai midnight classic".into());
    recipe.ingredients = vec![
        IngredientLine::new("Wheat Noodles", 1024.0)
            .unwrap()
            .with_group("Main")
            .with_amount(200.0, "g")
            .unwrap(),
        IngredientLine::new("Scallions", 2048.0)
            .unwrap()
            .with_group("Oil")
            .with_note("1 bunch, julienned"),
    ];
    recipe.steps = vec![
        CookStep::new("Slow-fry scallions until dark amber", 1024.0)
            .unwrap()
            .with_duration_secs(600)
            .unwrap(),
        CookStep::new("Toss hot noodles with soy sauce and oil", 2048.0).unwrap(),
    ];

    let md = export_recipe_markdown(&recipe);
    let parsed = import_recipe_markdown(&md, "notes.md", 2_000).unwrap();

    assert_eq!(parsed.title, "Scallion Oil Noodles");
    assert_eq!(
        parsed.subtitle.as_deref(),
        Some("Shanghai midnight classic")
    );
    assert_eq!(parsed.base_servings, 2.0);
    assert_eq!(parsed.ingredients.len(), 2);
    assert_eq!(parsed.ingredients[0].group.as_deref(), Some("Main"));
    assert_eq!(parsed.ingredients[0].quantity, Some(200.0));
    assert_eq!(parsed.ingredients[0].unit.as_deref(), Some("g"));
    assert_eq!(parsed.ingredients[1].quantity, None);
    assert_eq!(
        parsed.ingredients[1].note.as_deref(),
        Some("1 bunch, julienned")
    );
    assert_eq!(parsed.steps[0].suggested_duration_secs, Some(600));
    assert_eq!(parsed.steps[1].suggested_duration_secs, None);
}
