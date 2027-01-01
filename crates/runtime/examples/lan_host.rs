//! Dedicated Mac host for a two-device rehearsal. Never open an existing kitchen.
use mise_core::MealSlot;
use mise_runtime::{MiseRuntime, local_day, pairing};
use std::{env, fs, net::Ipv4Addr, path::PathBuf};

fn main() {
    let mut args = env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("fresh run directory"));
    let ip: Ipv4Addr = args.next().expect("LAN address").parse().unwrap();
    let stage = args.next().expect("prepare, send, revise, or verify");
    let open = || {
        MiseRuntime::open_persistent(&dir, Default::default())
            .unwrap()
            .0
    };
    if stage == "prepare" {
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(".lan-rehearsal"), []).unwrap();
        let rt = open();
        for (index, recipe) in rt.snapshot().recipes.iter().take(3).enumerate() {
            assert!(
                rt.add_meal_plan_entry(&local_day(index as i32), MealSlot::Dinner, recipe.id, 2.)
                    .applied
            );
        }
        let meal = rt.snapshot().meal_plan[1].clone();
        assert!(
            rt.revise_meal(meal.id, &meal.date, meal.recipe_id, 3.)
                .applied
        );
        return;
    }
    assert!(dir.join(".lan-rehearsal").is_file());
    match stage.as_str() {
        "send" => {
            let file = dir.join("pairing.txt");
            let result = pairing::host(&dir, ip, |uri| {
                use std::io::Write;
                let mut options = fs::OpenOptions::new();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut out = options.create_new(true).write(true).open(&file).unwrap();
                out.write_all(uri.as_bytes()).unwrap();
                println!("ready");
                Ok(())
            });
            fs::remove_file(file).unwrap();
            assert!(result.is_ok(), "transfer failed");
        }
        "revise" => {
            let rt = open();
            let meal = rt.snapshot().meal_plan[2].clone();
            assert!(
                rt.revise_meal(meal.id, &meal.date, meal.recipe_id, 5.)
                    .applied
            );
        }
        "verify" => {
            let rt = open();
            let s = rt.snapshot();
            println!(
                "{}",
                serde_json::json!({"last":rt.last_qr_transfer_ms(),"meals":s.meal_plan,
                "items":s.shopping_list,"recipes":s.recipes.iter().map(|r| r.id).collect::<Vec<_>>()})
            );
        }
        _ => panic!("unknown stage"),
    }
}
