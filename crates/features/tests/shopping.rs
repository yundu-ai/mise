//! Host-only interaction trace. Does not include presentation time or replace D4.
use mise_core::{IngredientLine, MealSlot, Recipe};
use mise_features::{MiseUiState, ThemeAppearance};
use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions};
use mise_store::MiseStore;
use std::time::Instant;

#[test]
#[ignore = "local performance trace: run explicitly with --ignored --nocapture"]
fn shopping_check_trace() {
    for size in [340, 3_000] {
        let dir = tempfile::tempdir().unwrap();
        let db = MiseStore::open(dir.path().join("mise.db")).unwrap();
        db.atomic(|| {
            for idx in 0..size {
                let mut dish = Recipe::new(format!("菜谱 {idx}"), 2., idx)?;
                dish.ingredients
                    .push(IngredientLine::new("青菜", 1.)?.with_amount(200., "g")?);
                dish.steps.push(mise_core::CookStep::new("炒熟", 1.)?);
                db.upsert_recipe(&dish)?;
            }
            Ok(())
        })
        .unwrap();
        drop(db);
        let open = || {
            let (rt, _) = MiseRuntime::open_persistent(
                dir.path(),
                RuntimeBootstrapOptions {
                    seed_starter_pack: false,
                    register_builtin_plugins: true,
                },
            )
            .unwrap();
            MiseUiState::from_runtime(rt, 390., ThemeAppearance::Light)
        };
        let mut s = open();
        assert_eq!(s.recipes.len(), size as usize);
        assert!(s.add_meal_plan("2026-12-30", MealSlot::Dinner, s.recipes[0].id, 2.));
        let item = s.shopping_list[0].id;
        let mut times = Vec::new();
        println!("begin {size}");
        for n in 0..30 {
            let start = Instant::now();
            s.toggle_shopping_item(item, n % 2 == 0);
            times.push(start.elapsed().as_micros());
            assert_eq!(s.shopping_list[0].checked, n % 2 == 0);
            assert!(s.status_banner.is_none());
        }
        println!("end {size}: us={times:?}");
        times.sort_unstable();
        println!("{size}: p50={}us p95={}us", times[14], times[28]);
        drop(s);
        assert!(!open().shopping_list[0].checked);
    }
}
