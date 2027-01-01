use mise_core::{Recipe, RecipeOrigin};

use super::contains_case_insensitive;
use crate::demo::build_demo_state;

#[test]
fn case_insensitive_match_handles_cjk_ascii_and_empty_queries() {
    assert!(contains_case_insensitive("番茄炒蛋面", ""));
    assert!(contains_case_insensitive("番茄炒蛋面", "面"));
    assert!(!contains_case_insensitive("番茄炒蛋", "面"));
    assert!(contains_case_insensitive("Mapo Tofu Bowl", "tofu"));
    assert!(contains_case_insensitive("MAPO TOFU", "mapo"));
    assert!(!contains_case_insensitive("Mapo Tofu", "noodle"));
}

#[test]
fn compact_library_bucket_sort_matches_reference_order_and_preserves_stability() {
    let mut state = build_demo_state();
    state.viewport_width = 390.0;
    for i in 0..40 {
        let mut r = Recipe::new(format!("测试菜 {i:03}"), 2.0, i).expect("valid recipe");
        if i % 3 == 0 {
            r.origin = RecipeOrigin::Imported {
                source_label: "mise.test".to_owned(),
                source_recipe_id: Some(format!("ext-{i}")),
                source_content_hash: None,
            };
        }
        state.recipes.push(r);
    }

    let ordered: Vec<_> = state.library_recipes().into_iter().map(|r| r.id).collect();

    let mut reference: Vec<_> = state.recipes.iter().collect();
    reference.sort_by_key(|r| {
        (
            state.cover_key(r).is_none(),
            state.thumbnail_only(r),
            r.origin.external_source().is_none(),
        )
    });
    let expected: Vec<_> = reference.into_iter().map(|r| r.id).collect();
    assert_eq!(ordered, expected);
}
