use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use tempfile::tempdir;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("resolve Mise repo root")
}

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_mise-cli")
}

fn resolve_skill_link_doc(link_dir: &Path) -> Option<PathBuf> {
    let direct = link_dir.join("SKILL.md");
    if direct.is_file() {
        return Some(direct);
    }
    // On Windows checkouts without `core.symlinks = true`, Git materializes directory symlinks
    // as plain text files containing the relative symlink target path.
    if link_dir.is_file() {
        let target = fs::read_to_string(link_dir).ok()?;
        let target = target.trim();
        if !target.is_empty() {
            let resolved = link_dir.parent()?.join(target).join("SKILL.md");
            if resolved.is_file() {
                return Some(resolved);
            }
        }
    }
    None
}

#[test]
fn public_spec_doc_and_mise_skill_have_zero_drift_with_schemas_cli_and_examples() {
    let root = repo_root();
    let spec_path = root.join("docs/specs/recipe-bundle-public-spec.md");
    let skill_path = root.join("skills/mise-recipes/SKILL.md");
    let agents_link = root.join(".agents/skills/mise-recipes");
    let claude_link = root.join(".claude/skills/mise-recipes");

    let spec_text = fs::read_to_string(&spec_path).expect("public spec doc must exist");
    let skill_text = fs::read_to_string(&skill_path).expect("public Mise Skill must exist");
    let canonical_skill = skill_path.canonicalize().expect("canonical skill path");
    let resolved_agents = resolve_skill_link_doc(&agents_link)
        .expect(".agents/skills/mise-recipes symlink must resolve");
    let resolved_claude = resolve_skill_link_doc(&claude_link)
        .expect(".claude/skills/mise-recipes symlink must resolve");
    assert_eq!(
        resolved_agents.canonicalize().unwrap(),
        canonical_skill,
        ".agents/skills/mise-recipes must point to skills/mise-recipes/SKILL.md"
    );
    assert_eq!(
        resolved_claude.canonicalize().unwrap(),
        canonical_skill,
        ".claude/skills/mise-recipes must point to skills/mise-recipes/SKILL.md"
    );

    // 1. Every referenced schema path exists, is referenced in both docs, and passes Draft 2020-12 meta-schema.
    let schema_paths = [
        "docs/schemas/recipe.schema.json",
        "docs/schemas/bundle-manifest.v2.schema.json",
    ];
    for rel in schema_paths {
        assert!(spec_text.contains(rel), "public spec missing `{rel}`");
        assert!(
            skill_text.contains(rel),
            "mise-recipes skill missing `{rel}`"
        );
        let raw = fs::read_to_string(root.join(rel)).expect("schema file readable");
        let val: Value = serde_json::from_str(&raw).expect("schema file valid JSON");
        jsonschema::draft202012::meta::validate(&val)
            .unwrap_or_else(|e| panic!("schema `{rel}` failed Draft 2020-12 meta-schema: {e}"));
    }

    // 2. Every documented mise-cli subcommand is present in both docs and accepted by `--help`.
    let subcommands = [
        "doctor", "schema", "validate", "pack", "import", "export", "plugins", "mcp",
    ];
    let help_out = Command::new(cli_bin()).arg("--help").output().unwrap();
    assert!(help_out.status.success());
    let help_str = String::from_utf8_lossy(&help_out.stdout);
    for cmd in subcommands {
        assert!(help_str.contains(cmd), "mise-cli --help missing `{cmd}`");
        assert!(
            skill_text.contains(cmd),
            "skills/mise-recipes/SKILL.md missing command `{cmd}`"
        );
    }
    assert!(
        skill_text.contains("2026-07-28"),
        "skill must document MCP 2026-07-28"
    );

    // 3. Every referenced VALID sample passes `mise-cli --json validate` with exit 0 & ok=true.
    let valid_samples = [
        "docs/examples/contracts/valid-recipe.json",
        "docs/examples/contracts/valid-manifest.v2.json",
    ];
    for rel in valid_samples {
        assert!(
            spec_text.contains(rel),
            "public spec missing valid sample `{rel}`"
        );
        assert!(
            skill_text.contains(rel),
            "skill missing valid sample `{rel}`"
        );
        let out = Command::new(cli_bin())
            .args(["--json", "validate"])
            .arg(root.join(rel))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "valid sample `{rel}` failed validation: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        let body: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(body["ok"], true, "valid sample `{rel}` must report ok=true");
    }

    // 4. Every referenced INVALID sample fails `mise-cli --json validate` with exit 5 & structured diagnostics.
    let invalid_samples = [
        "docs/examples/contracts/invalid-missing-name.json",
        "docs/examples/contracts/invalid-bad-duration.json",
        "docs/examples/contracts/invalid-manifest-version.json",
    ];
    for rel in invalid_samples {
        assert!(
            spec_text.contains(rel),
            "public spec missing invalid sample `{rel}`"
        );
        assert!(
            skill_text.contains(rel),
            "skill missing invalid sample `{rel}`"
        );
        let out = Command::new(cli_bin())
            .args(["--json", "validate"])
            .arg(root.join(rel))
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(5),
            "invalid sample `{rel}` must exit 5"
        );
        let body: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(body["ok"], false);
        assert!(
            body["error"].as_str().is_some_and(|s| !s.is_empty()),
            "invalid sample `{rel}` must emit structured error diagnostic"
        );
    }

    // 5. Packing the documented valid Schema.org example into a .mise v2 archive and validating it succeeds.
    let tmp = tempdir().unwrap();
    let packed = tmp.path().join("documented-sample.mise");
    let pack_out = Command::new(cli_bin())
        .args(["--json", "pack"])
        .arg(root.join("docs/examples/contracts/valid-recipe.json"))
        .arg("--out")
        .arg(&packed)
        .args(["--name", "Documented Pack", "--license", "CC0-1.0"])
        .output()
        .unwrap();
    assert!(
        pack_out.status.success(),
        "packing documented valid-recipe.json failed: {}",
        String::from_utf8_lossy(&pack_out.stdout)
    );
    let val_packed = Command::new(cli_bin())
        .args(["--json", "validate"])
        .arg(&packed)
        .output()
        .unwrap();
    assert!(val_packed.status.success());
}
