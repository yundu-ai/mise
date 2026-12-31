//! Release performance baseline runner (4 / 340 / 3,000 fixed recipes, 30 runs each).
//! Covers persisted SQLite MiseRuntime + MiseUiState + Ironside WidgetTree mount/update;
//! excludes Metal GPU presentation/vsync and physical touch sampling.

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_engine::runtime::Runtime;
use ironside_reactivity::Signal;
use mise_core::{CookStep, IngredientLine, MealSlot, Recipe};
use mise_features::{
    EditorialPalette, MiseScreen, MiseUiState, ThemeAppearance, sync_mise_theme, views,
};
use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions};
use mise_store::MiseStore;
use serde_json::json;
use std::io::Write;
use std::time::Instant;

struct BenchHost {
    state: Signal<MiseUiState>,
}

impl Component for BenchHost {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let snap = self.state.get();
        sync_mise_theme(snap.appearance);
        let palette = EditorialPalette::from_current_theme();
        let layout = snap.layout_metrics();
        let body = views::render_screen_content(self.state, &snap, palette, layout, true);
        WidgetNode::container(vec![body])
    }
}

fn seed_db(path: &std::path::Path, size: i64) {
    let db = MiseStore::open(path.join("mise.db")).unwrap();
    db.atomic(|| {
        for idx in 0..size {
            let mut dish = Recipe::new(format!("菜谱 {idx:04}"), 2., idx)?;
            let ing = if idx + 1 == size {
                "藏红花"
            } else {
                "青菜"
            };
            dish.ingredients
                .push(IngredientLine::new(ing, 1.)?.with_amount(200., "g")?);
            dish.steps.push(CookStep::new("炒熟", 1.)?);
            db.upsert_recipe(&dish)?;
        }
        Ok(())
    })
    .unwrap();
}

fn open_state(path: &std::path::Path) -> MiseUiState {
    let (rt, _) = MiseRuntime::open_persistent(
        path,
        RuntimeBootstrapOptions {
            seed_starter_pack: false,
            register_builtin_plugins: true,
        },
    )
    .unwrap();
    MiseUiState::from_runtime(rt, 1040., ThemeAppearance::Light)
}

fn percentile_ms(samples: &[u128], rank_index: usize) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    sorted[rank_index.min(sorted.len() - 1)] as f64 / 1_000.0
}

fn current_rss_mb() -> f64 {
    let pid = std::process::id().to_string();
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default();
    let kb: f64 = out.trim().parse().unwrap_or(0.0);
    (kb / 1024.0 * 100.0).round() / 100.0
}

fn main() {
    const RUNS: usize = 30;
    let out_path = std::env::var("MISE_PERF_OUT").ok();
    let mut file = out_path.as_ref().map(|p| {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .expect("open MISE_PERF_OUT")
    });

    for size in [4_i64, 340, 3_000] {
        let dir = tempfile::tempdir().unwrap();
        seed_db(dir.path(), size);

        let mut prep = open_state(dir.path());
        prep.skip_onboarding();
        assert!(prep.add_meal_plan("2026-12-30", MealSlot::Dinner, prep.recipes[0].id, 2.));
        let item_id = prep.shopping_list[0].id;
        drop(prep);

        let mut cold_us = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let start = Instant::now();
            let st = open_state(dir.path());
            let sig = Signal::new(st);
            let mut rt = Runtime::new();
            rt.mount(BenchHost { state: sig });
            assert!(rt.widget_tree().is_some());
            cold_us.push(start.elapsed().as_micros());
        }

        let sig = Signal::new(open_state(dir.path()));
        let mut rt = Runtime::new();
        rt.mount(BenchHost { state: sig });

        let screens = [
            MiseScreen::Library,
            MiseScreen::MealPlan,
            MiseScreen::Shopping,
            MiseScreen::InboxSync,
        ];
        let mut tab_us = Vec::with_capacity(RUNS);
        for n in 0..RUNS {
            let next = screens[n % screens.len()];
            let start = Instant::now();
            sig.update(|s| s.screen = next);
            rt.update();
            tab_us.push(start.elapsed().as_micros());
        }

        sig.update(|s| s.screen = MiseScreen::Library);
        rt.update();
        let mut search_us = Vec::with_capacity(RUNS);
        for n in 0..RUNS {
            let q = if n % 2 == 0 { "藏红花" } else { "" };
            let start = Instant::now();
            sig.update(|s| s.set_search_query(q));
            rt.update();
            search_us.push(start.elapsed().as_micros());
        }

        sig.update(|s| s.screen = MiseScreen::Shopping);
        rt.update();
        let mut check_us = Vec::with_capacity(RUNS);
        for n in 0..RUNS {
            let checked = n % 2 == 0;
            let start = Instant::now();
            sig.update(|s| s.toggle_shopping_item(item_id, checked));
            rt.update();
            check_us.push(start.elapsed().as_micros());
        }

        sig.update(|s| {
            s.screen = MiseScreen::Library;
            s.set_search_query("");
        });
        rt.update();
        let mut scroll_us = Vec::with_capacity(RUNS);
        let mut hitch_ms_total = 0.0_f64;
        for n in 0..RUNS {
            let limit = 10 + ((n % 5) * 10);
            let start = Instant::now();
            sig.update(|s| s.library_limit = limit);
            rt.update();
            let elapsed_us = start.elapsed().as_micros();
            scroll_us.push(elapsed_us);
            let ms = elapsed_us as f64 / 1_000.0;
            if ms > 16.67 {
                hitch_ms_total += ms - 16.67;
            }
        }
        let scroll_total_secs = (scroll_us.iter().sum::<u128>() as f64 / 1_000_000.0).max(0.001);
        let scroll_hitch_ms_per_s = ((hitch_ms_total / scroll_total_secs) * 100.0).round() / 100.0;

        let mut reopen_us = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let start = Instant::now();
            let reopened = open_state(dir.path());
            assert_eq!(reopened.recipes.len(), size as usize);
            assert_eq!(reopened.meal_plan.len(), 1);
            reopen_us.push(start.elapsed().as_micros());
        }

        let peak_rss_mb = current_rss_mb();
        for (op, samples) in [
            ("cold_start_usable", &cold_us),
            ("tab_switch", &tab_us),
            ("search_input", &search_us),
            ("shopping_check", &check_us),
            ("scroll_paging", &scroll_us),
            ("reopen_recovery", &reopen_us),
        ] {
            let p50 = percentile_ms(samples, 14);
            let p95 = percentile_ms(samples, 28);
            let mut record = json!({
                "tier_recipes": size,
                "operation": op,
                "runs": RUNS,
                "p50_ms": (p50 * 1000.0).round() / 1000.0,
                "p95_ms": (p95 * 1000.0).round() / 1000.0,
                "peak_rss_mb": peak_rss_mb,
                "target_p95_ms": 100.0,
                "pass_p95": p95 < 100.0,
                "methodology": "macos-release-headless-runtime-plus-widget-tree",
                "samples_us": samples,
            });
            if op == "scroll_paging" {
                record["hitch_ms_per_s"] = json!(scroll_hitch_ms_per_s);
                record["target_hitch_ms_per_s"] = json!(10.0);
                record["pass_hitch"] = json!(scroll_hitch_ms_per_s <= 10.0);
            }
            let line = serde_json::to_string(&record).unwrap();
            println!("{line}");
            if let Some(f) = file.as_mut() {
                writeln!(f, "{line}").unwrap();
            }
        }
    }
}
