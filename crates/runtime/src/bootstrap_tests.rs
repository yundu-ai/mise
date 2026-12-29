#[test]
fn resolve_data_dir_honors_priority_for_windows_apple_and_unix() {
    use std::path::{Path, PathBuf};

    use crate::bootstrap::{
        DataDirPlatform::{self, Apple, Unix, Windows},
        resolve_data_dir_for_platform, resolve_data_dir_with_env,
    };

    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |k: &str| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).into())
        }
    };
    let check =
        |p: DataDirPlatform, vars: &'static [(&'static str, &'static str)], segs: &[&str]| {
            let expected: PathBuf = segs.iter().collect();
            assert_eq!(resolve_data_dir_for_platform(None, p, env(vars)), expected);
        };

    let all: &[(&str, &str)] = &[
        ("MISE_DATA_DIR", " /override/mise "),
        ("LOCALAPPDATA", r"C:\Local"),
        ("APPDATA", r"C:\Roaming"),
        ("USERPROFILE", r"C:\Chef"),
        ("HOME", "/home/chef"),
    ];
    for p in [Windows, Apple, Unix] {
        assert_eq!(
            resolve_data_dir_for_platform(Some(Path::new("/exp")), p, env(all)),
            PathBuf::from("/exp")
        );
        check(p, all, &["/override/mise"]);
    }

    check(
        Windows,
        &[
            ("MISE_DATA_DIR", " "),
            ("LOCALAPPDATA", r"C:\L"),
            ("APPDATA", r"C:\R"),
        ],
        &[r"C:\L", "Mise"],
    );
    check(
        Windows,
        &[
            ("LOCALAPPDATA", ""),
            ("APPDATA", r"C:\R"),
            ("USERPROFILE", r"C:\U"),
        ],
        &[r"C:\R", "Mise"],
    );
    check(
        Windows,
        &[("USERPROFILE", r"C:\U"), ("HOME", r"C:\H")],
        &[r"C:\U", "AppData", "Local", "Mise"],
    );
    check(
        Windows,
        &[("HOME", "/u/c")],
        &["/u/c", "AppData", "Local", "Mise"],
    );
    check(Windows, &[], &[".mise-data"]);
    check(
        Apple,
        &[("HOME", "/U/a")],
        &["/U/a", "Library", "Application Support", "Mise"],
    );
    check(
        Unix,
        &[("HOME", "/h/a")],
        &["/h/a", ".local", "share", "mise"],
    );
    assert_eq!(
        resolve_data_dir_with_env(None, env(&[])),
        PathBuf::from(if cfg!(target_env = "ohos") {
            "/data/storage/el2/base/files/mise"
        } else {
            ".mise-data"
        })
    );
}
