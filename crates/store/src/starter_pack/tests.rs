use mise_i18n::AppLocale;
use tempfile::tempdir;

use super::{
    build_starter_pack_bundle_bytes_for, reload_starter_pack_for, seed_starter_pack_if_needed_for,
};
use crate::{MediaStore, MiseStore, validate_mise_bundle_bytes};

#[test]
fn bilingual_starter_packs_validate_and_reload_in_other_locale_emits_drafts() {
    let zh_bytes = build_starter_pack_bundle_bytes_for(AppLocale::ZhCn).unwrap();
    let en_bytes = build_starter_pack_bundle_bytes_for(AppLocale::EnUs).unwrap();

    let zh_check = validate_mise_bundle_bytes(&zh_bytes);
    let en_check = validate_mise_bundle_bytes(&en_bytes);
    assert!(
        zh_check.valid,
        "zh StarterPack invalid: {:?}",
        zh_check.errors
    );
    assert!(
        en_check.valid,
        "en StarterPack invalid: {:?}",
        en_check.errors
    );
    assert_eq!(zh_check.recipe_count, en_check.recipe_count);
    assert_eq!(zh_check.collection_count, en_check.collection_count);

    let dir = tempdir().unwrap();
    let store = MiseStore::open(dir.path().join("mise.db")).unwrap();
    let media = MediaStore::open(dir.path().join("media")).unwrap();
    let seed = seed_starter_pack_if_needed_for(&store, &media, AppLocale::ZhCn, 1_000).unwrap();
    assert!(seed.seeded);
    let zh_titles: Vec<String> = store
        .search_recipes(&Default::default())
        .unwrap()
        .into_iter()
        .map(|r| r.title)
        .collect();
    assert!(zh_titles.iter().any(|t| t == "姜葱捞面"));

    // Reloading in en-US emits pending RecipeDraft conflicts without overwriting live zh-CN recipes.
    let reload = reload_starter_pack_for(&store, &media, AppLocale::EnUs, 2_000).unwrap();
    assert!(reload.imported_recipe_ids.is_empty());
    assert!(reload.updated_recipe_ids.is_empty());
    assert_eq!(reload.conflict_drafts.len(), en_check.recipe_count);
    assert!(
        reload
            .conflict_drafts
            .iter()
            .any(|d| d.proposed_recipe.title == "Ginger Scallion Noodles")
    );
    let still_zh: Vec<String> = store
        .search_recipes(&Default::default())
        .unwrap()
        .into_iter()
        .map(|r| r.title)
        .collect();
    assert!(still_zh.iter().any(|t| t == "姜葱捞面"));
}
