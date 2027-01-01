//! Device-only LAN acceptance runner. Compiled out of normal app builds.
use mise_runtime::{MiseRuntime, pairing};
use std::{
    ffi::{CStr, c_char},
    fs,
    path::Path,
};

fn run(dir: &Path, stage: &str) -> Result<(), String> {
    if !dir.join(".lan-rehearsal").is_file() {
        return Err("not an isolated run".into());
    }
    let open = || {
        MiseRuntime::open_persistent(dir, Default::default())
            .map(|v| v.0)
            .map_err(|_| "open")
    };
    match stage {
        "receive" => {
            let file = dir.join("pairing.txt");
            let uri = fs::read_to_string(&file).map_err(|_| "missing pairing")?;
            fs::remove_file(file).map_err(|_| "remove pairing")?;
            drop(open()?);
            pairing::join(dir, &uri).map_err(|err| {
                // Do not print the pairing URI or arbitrary provider error text.
                let message = err.to_string();
                let code = message
                    .split_once("os error ")
                    .and_then(|(_, tail)| tail.split(')').next()?.parse::<i32>().ok());
                if let Some(code) = code {
                    format!("transport-os-{code}")
                } else if message.contains("expired") {
                    "expired".to_owned()
                } else if message.contains("QR sync") {
                    "pairing-payload".to_owned()
                } else {
                    "transfer".to_owned()
                }
            })?;
        }
        "check" => {
            let rt = open()?;
            let snap = rt.snapshot();
            if snap.meal_plan.len() != 3 {
                return Err("expected three meals".into());
            }
            let first = snap
                .recipes
                .iter()
                .find(|r| r.id == snap.meal_plan[0].recipe_id)
                .ok_or("first recipe")?;
            let mut checked = 0;
            for item in snap
                .shopping_list
                .iter()
                .filter(|item| {
                    !item.amounts.is_empty()
                        && item
                            .amounts
                            .iter()
                            .all(|a| a.source_recipes == [first.title.clone()])
                })
                .take(2)
            {
                if !rt.toggle_shopping_item(item.id, true).applied {
                    return Err("check".into());
                }
                checked += 1;
            }
            if checked != 2 {
                return Err("need two independent items".into());
            }
        }
        "export" => {
            use mise_runtime::RecipeExport;
            let rt = open()?;
            let id = rt
                .snapshot()
                .meal_plan
                .first()
                .ok_or("missing dinner")?
                .recipe_id;
            rt.install_capabilities(Box::new(crate::MobilePlatformCapabilities::default()));
            for format in [
                RecipeExport::Bundle,
                RecipeExport::Markdown,
                RecipeExport::Contract,
            ] {
                if !rt.export_recipe(id, format) {
                    return Err("export failed".into());
                }
            }
        }
        "verify" => {}
        _ => return Err("unknown stage".into()),
    }
    let rt = open()?;
    let s = rt.snapshot();
    let report = serde_json::json!({"last":rt.last_qr_transfer_ms(),"meals":s.meal_plan,
        "items":s.shopping_list,"recipes":s.recipes.iter().map(|r| r.id).collect::<Vec<_>>()});
    fs::write(dir.join("report.json"), report.to_string()).map_err(|_| "report")?;
    Ok(())
}

/// # Safety
/// Both arguments must be live, NUL-terminated UTF-8 strings throughout this call.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_lan_rehearse(path: *const c_char, stage: *const c_char) -> bool {
    if path.is_null() || stage.is_null() {
        return false;
    }
    std::panic::catch_unwind(|| {
        // SAFETY: the Swift runner retains both C strings for the synchronous call.
        let (Ok(dir), Ok(action)) = (
            unsafe { CStr::from_ptr(path) }.to_str(),
            unsafe { CStr::from_ptr(stage) }.to_str(),
        ) else {
            return false;
        };
        if let Err(reason) = run(Path::new(dir), action) {
            eprintln!("MISE_LAN failure={reason}");
            return false;
        }
        true
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests;
