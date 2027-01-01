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

#[test]
fn starter_pack_steps_bind_exact_ingredient_ids_in_both_locales() {
    for (locale, noodle_title, noodle_ing, scallion_ing, ginger_ing, soy_ing, sesame_ing) in [
        (
            AppLocale::ZhCn,
            "姜葱捞面",
            "鲜碱面",
            "香葱",
            "嫩姜",
            "生抽",
            "熟白芝麻",
        ),
        (
            AppLocale::EnUs,
            "Ginger Scallion Noodles",
            "Fresh wheat noodles",
            "Scallions",
            "Young ginger",
            "Light soy sauce",
            "Toasted sesame seeds",
        ),
    ] {
        let dir = tempdir().unwrap();
        let store = MiseStore::open(dir.path().join("mise.db")).unwrap();
        let media = MediaStore::open(dir.path().join("media")).unwrap();
        let seed = seed_starter_pack_if_needed_for(&store, &media, locale, 1_000).unwrap();
        assert!(seed.seeded);

        let recipes = store.search_recipes(&Default::default()).unwrap();
        assert_eq!(recipes.len(), 4);
        for recipe in &recipes {
            assert!(
                !recipe.steps.is_empty(),
                "recipe `{}` has no steps",
                recipe.title
            );
            for (idx, step) in recipe.steps.iter().enumerate() {
                assert!(
                    !step.ingredient_ids.is_empty(),
                    "{} step {} missing ingredient_ids",
                    recipe.title,
                    idx + 1
                );
                for ing_id in &step.ingredient_ids {
                    assert!(
                        recipe.ingredients.iter().any(|i| i.id == *ing_id),
                        "{} step {} references unknown ingredient id {ing_id}",
                        recipe.title,
                        idx + 1
                    );
                }
            }
        }

        let noodles_recipe = recipes
            .iter()
            .find(|r| r.title == noodle_title)
            .expect("noodles starter recipe");
        let id_of = |name: &str| {
            noodles_recipe
                .ingredients
                .iter()
                .find(|i| i.name == name)
                .unwrap_or_else(|| panic!("missing ingredient `{name}` in `{noodle_title}`"))
                .id
        };
        let step1 = &noodles_recipe.steps[0].ingredient_ids;
        assert!(step1.contains(&id_of(scallion_ing)));
        assert!(step1.contains(&id_of(ginger_ing)));
        assert!(
            !step1.contains(&id_of(noodle_ing)),
            "frying scallion oil step must NOT bind noodles"
        );

        let step2 = &noodles_recipe.steps[1].ingredient_ids;
        assert!(step2.contains(&id_of(noodle_ing)));
        assert!(step2.contains(&id_of(soy_ing)));
        assert!(step2.contains(&id_of(sesame_ing)));
    }
}

#[test]
fn starter_identity_and_step_bindings_match_across_locales_only_for_builtin_seeds() {
    let identities = |locale, external| {
        let dir = tempdir().unwrap();
        let store = MiseStore::open(dir.path().join("mise.db")).unwrap();
        let media = MediaStore::open(dir.path().join("media")).unwrap();
        if external {
            let bytes = build_starter_pack_bundle_bytes_for(locale).unwrap();
            crate::import_mise_bundle(&store, &media, &bytes, super::STARTER_PACK_SOURCE_LABEL, 1)
                .unwrap();
        } else {
            seed_starter_pack_if_needed_for(&store, &media, locale, 1).unwrap();
        }
        store
            .search_recipes(&Default::default())
            .unwrap()
            .into_iter()
            .map(|r| {
                let slug = r.origin.external_source().unwrap().1.to_owned();
                let ingredients = r.ingredients.iter().map(|i| i.id).collect::<Vec<_>>();
                let steps = r
                    .steps
                    .into_iter()
                    .map(|s| (s.id, s.ingredient_ids))
                    .collect::<Vec<_>>();
                (slug, (r.id, ingredients, steps))
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let built_in = identities(AppLocale::ZhCn, false);
    assert_eq!(built_in.len(), 4);
    assert_eq!(built_in, identities(AppLocale::EnUs, false));
    for (slug, (id, _, _)) in identities(AppLocale::ZhCn, true) {
        assert_ne!(built_in[&slug].0, id);
    }
}
