use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use mise_cli::commands::mcp::build_mcp_http_router;
use serde_json::{Value, json};
use tempfile::tempdir;
use tower::ServiceExt;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_mise-cli")
}

fn build_cooklikehoc_fixture(root: &Path) {
    fs::create_dir_all(root.join("炒菜")).unwrap();
    fs::create_dir_all(root.join("配料")).unwrap();
    fs::create_dir_all(root.join("images")).unwrap();

    let img = image::RgbImage::from_pixel(160, 120, image::Rgb([196, 98, 56]));
    let mut cur = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut cur, image::ImageFormat::Png)
        .unwrap();
    fs::write(root.join("images/dish.png"), cur.into_inner()).unwrap();

    fs::write(
        root.join("炒菜/小炒黄牛肉.md"),
        r#"# 小炒黄牛肉

![小炒黄牛肉](../images/dish.png)

## 配料

- 黄牛肉 300g（中央厨房逆纹切片）
- 泡椒 30g（剁碎）
- 蒜苗 适量（切段）

## 步骤

1. 大火热锅滑炒牛肉 45秒 变色盛出。
2. 爆香泡椒后回锅翻炒 2分钟 出锅。

## 营养成分

| 项目 | 每份(280g) |
| --- | --- |
| 热量 | 420 kcal |
| 蛋白质 | 34.0 g |
| 脂肪 | 24.5 g |
| 碳水化合物 | 10.0 g |
| 钠 | 860 mg |
"#,
    )
    .unwrap();

    fs::write(
        root.join("配料/秘制炒菜料汁.md"),
        "# 秘制炒菜料汁\n\n## 配料\n- 生抽 100ml（海天）\n- 蚝油 50g\n\n## 步骤\n1. 混合搅匀静置 5分钟 备用。\n",
    )
    .unwrap();
}

#[test]
fn mise_cli_full_contract_plugin_pack_idempotent_import_and_export_pipeline() {
    let tmp = tempdir().unwrap();
    let data_dir = tmp.path().join("store");
    let schemas_dir = tmp.path().join("schemas");
    let hoc_dir = tmp.path().join("hoc-fixture");
    let bundle_path = tmp.path().join("hoc-out.mise");
    let exported_bundle = tmp.path().join("exported.mise");
    let exported_schema_org = tmp.path().join("exported.json");

    build_cooklikehoc_fixture(&hoc_dir);

    // 1. doctor --json
    let out = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .arg("doctor")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["ok"], true);
    assert_eq!(doc["data"]["mcp_protocol_version"], "2026-07-28");
    assert_eq!(doc["data"]["embedded_meta_schemas_valid"], true);

    // 2. schema export --out
    let out = Command::new(cli_bin())
        .args(["--json", "schema", "export", "--out"])
        .arg(&schemas_dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(schemas_dir.join("recipe.schema.json").is_file());
    assert!(schemas_dir.join("bundle-manifest.v2.schema.json").is_file());

    // 3. validate valid & invalid Schema.org JSON-LD fixtures
    let valid_json = tmp.path().join("valid-recipe.json");
    fs::write(
        &valid_json,
        serde_json::to_string_pretty(&json!({
            "@context": "https://schema.org",
            "@type": "Recipe",
            "name": "CLI Validated Soup",
            "recipeYield": "2 servings",
            "prepTime": "PT10M",
            "cookTime": "PT20M",
            "recipeCategory": ["Soup"],
            "recipeIngredient": ["500 ml Stock", "Salt"],
            "recipeInstructions": [{ "@type": "HowToStep", "text": "Simmer gently." }]
        }))
        .unwrap(),
    )
    .unwrap();
    let out = Command::new(cli_bin())
        .args(["--json", "validate"])
        .arg(&valid_json)
        .output()
        .unwrap();
    assert!(out.status.success());
    let val_ok: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val_ok["ok"], true);

    let invalid_json = tmp.path().join("invalid-recipe.json");
    fs::write(
        &invalid_json,
        serde_json::to_string_pretty(&json!({
            "@context": "https://schema.org",
            "@type": "Recipe",
            "prepTime": "not-iso-duration"
        }))
        .unwrap(),
    )
    .unwrap();
    let out = Command::new(cli_bin())
        .args(["--json", "validate"])
        .arg(&invalid_json)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(5));
    let val_bad: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val_bad["ok"], false);

    // 4. plugins list --json
    let out = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .args(["plugins", "list"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let plist: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(plist["data"]["count"].as_u64().unwrap() >= 4);

    // 5. plugins run cooklikehoc -> packs validated .mise v2 bundle
    let out = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .args(["plugins", "run", "cooklikehoc", "--source"])
        .arg(&hoc_dir)
        .arg("--out")
        .arg(&bundle_path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let prun: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(prun["data"]["recipe_count"], 2);
    assert_eq!(prun["data"]["collection_count"], 2);
    assert_eq!(prun["data"]["media_asset_count"], 1);

    // 6. validate .mise bundle
    let out = Command::new(cli_bin())
        .args(["--json", "validate"])
        .arg(&bundle_path)
        .output()
        .unwrap();
    assert!(out.status.success());

    // 7. import twice -> first imports 2, second skips 2 (idempotent!)
    let out1 = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .arg("import")
        .arg(&bundle_path)
        .output()
        .unwrap();
    assert!(out1.status.success());
    let imp1: Value = serde_json::from_slice(&out1.stdout).unwrap();
    assert_eq!(imp1["data"]["imported_count"], 2);
    assert_eq!(imp1["data"]["skipped_count"], 0);

    let out2 = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .arg("import")
        .arg(&bundle_path)
        .output()
        .unwrap();
    assert!(out2.status.success());
    let imp2: Value = serde_json::from_slice(&out2.stdout).unwrap();
    assert_eq!(imp2["data"]["imported_count"], 0);
    assert_eq!(imp2["data"]["skipped_count"], 2);

    // 8. export as .mise and as Schema.org JSON-LD
    let exp1 = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .args(["export", "--format", "bundle", "--out"])
        .arg(&exported_bundle)
        .output()
        .unwrap();
    assert!(exp1.status.success());
    let val_exp = Command::new(cli_bin())
        .args(["--json", "validate"])
        .arg(&exported_bundle)
        .output()
        .unwrap();
    assert!(val_exp.status.success());

    let exp2 = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .args(["export", "--format", "schema-org", "--out"])
        .arg(&exported_schema_org)
        .output()
        .unwrap();
    assert!(exp2.status.success());
    let exported_arr: Value =
        serde_json::from_str(&fs::read_to_string(&exported_schema_org).unwrap()).unwrap();
    assert_eq!(exported_arr.as_array().unwrap().len(), 2);

    let cookbook = data_dir.join("cookbook.md");
    let markdown = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .args(["export", "--format", "markdown", "--out"])
        .arg(&cookbook)
        .output()
        .unwrap();
    assert!(markdown.status.success());
    let report: Value = serde_json::from_slice(&markdown.stdout).unwrap();
    assert_eq!(report["data"]["format"], "markdown");
    let text = fs::read_to_string(&cookbook).unwrap();
    let typo = Command::new(cli_bin())
        .args(["--json", "--data-dir"])
        .arg(&data_dir)
        .args(["export", "--format", "markdwon", "--out"])
        .arg(&cookbook)
        .output()
        .unwrap();
    assert!(!typo.status.success());
    assert_eq!(fs::read_to_string(&cookbook).unwrap(), text);
    assert_eq!(text.matches("## Ingredients").count(), 2);
    assert_eq!(text.matches("## Steps").count(), 2);
    assert!(text.contains("# 小炒黄牛肉"));
}

#[test]
fn mise_cli_mcp_stdio_2026_07_28_enforces_guardrails_and_exposes_draft_2020_12_tools() {
    let tmp = tempdir().unwrap();
    let data_dir = tmp.path().join("mcp-stdio-store");

    let mut child = Command::new(cli_bin())
        .args([
            "--data-dir",
            data_dir.to_str().unwrap(),
            "mcp",
            "--transport",
            "stdio",
            "--seed-starter",
            "--actor-id",
            "claude-chef",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mise-cli mcp stdio");

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);

    let send = |stdin: &mut std::process::ChildStdin,
                reader: &mut BufReader<std::process::ChildStdout>,
                req: Value|
     -> Value {
        writeln!(stdin, "{}", serde_json::to_string(&req).unwrap()).unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("invalid JSON-RPC `{line}`: {e}"))
    };

    // 1. initialize -> protocolVersion 2026-07-28
    let init = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2026-07-28" }
        }),
    );
    assert_eq!(init["result"]["protocolVersion"], "2026-07-28");

    // 2. server/discover -> supportedVersions starts with 2026-07-28
    let disc = send(
        &mut stdin,
        &mut reader,
        json!({ "jsonrpc": "2.0", "id": 2, "method": "server/discover", "params": {} }),
    );
    assert_eq!(disc["result"]["supportedVersions"][0], "2026-07-28");

    // 3. tools/list -> validate every exposed tool inputSchema against Draft 2020-12 meta-schema
    let tools = send(
        &mut stdin,
        &mut reader,
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list", "params": {} }),
    );
    let tool_arr = tools["result"]["tools"].as_array().unwrap();
    for expected in [
        "mise.search_recipes",
        "mise.validate_recipe_contract",
        "mise.export_schema_org",
        "mise.export_recipe_markdown",
        "mise.export_recipe_bundle",
        "mise.list_plugins",
        "mise.propose_draft",
        "mise.accept_draft",
    ] {
        assert!(
            tool_arr.iter().any(|t| t["name"] == expected),
            "expected policy-permitted MCP tool `{expected}` in tools/list"
        );
    }
    assert!(
        !tool_arr.iter().any(|t| t["name"] == "mise.delete_recipe"),
        "unauthorized destructive tool must not be advertised to Agent"
    );
    for t in tool_arr {
        jsonschema::draft202012::meta::validate(&t["inputSchema"])
            .unwrap_or_else(|e| panic!("tool `{}` inputSchema invalid: {e}", t["name"]));
    }

    // 4. resources/read -> SemanticTree summary
    let res = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "resources/read",
            "params": { "uri": "ironside://semantic/summary" }
        }),
    );
    assert!(res.get("error").is_none(), "unexpected error: {res}");

    // 5. tools/call mise.search_recipes -> returns seeded StarterPack recipes
    let search = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": { "name": "mise.search_recipes", "arguments": { "text": null } }
        }),
    );
    assert!(search.get("error").is_none(), "search error: {search}");
    let initial_count = search["result"]["structuredContent"]["output"]["count"]
        .as_u64()
        .unwrap();
    assert!(initial_count >= 4);

    let first = &search["result"]["structuredContent"]["output"]["recipes"][0];
    let export = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0", "id": 51, "method": "tools/call",
            "params": {
                "name": "mise.export_recipe_markdown",
                "arguments": { "recipe_id": first["id"] }
            }
        }),
    );
    let output = &export["result"]["structuredContent"]["output"];
    assert_eq!(output["recipe_id"], first["id"]);
    let title = first["title"].as_str().unwrap();
    assert!(
        output["markdown"]
            .as_str()
            .unwrap()
            .starts_with(&format!("# {title}\n"))
    );

    // 6. tools/call mise.propose_draft -> permitted, stages draft without mutating live library
    let draft = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "mise.propose_draft",
                "arguments": {
                    "title": "MCP Proposed Garlic Shrimp",
                    "base_servings": 2.0,
                    "rationale": "Proposed safely via MCP 2026-07-28"
                }
            }
        }),
    );
    assert!(draft.get("error").is_none(), "propose_draft error: {draft}");

    // 7. Unauthorized direct writes (mise.create_recipe & mise.delete_recipe) MUST be denied!
    let denied_create = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "mise.create_recipe",
                "arguments": { "title": "Bypass Attempt", "base_servings": 2.0 }
            }
        }),
    );
    assert!(
        denied_create.get("error").is_some()
            || denied_create["result"]["isError"] == Value::Bool(true),
        "unauthorized create_recipe must be denied: {denied_create}"
    );

    let first_recipe_id = search["result"]["structuredContent"]["output"]["recipes"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let denied_delete = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": {
                "name": "mise.delete_recipe",
                "arguments": { "recipe_id": first_recipe_id }
            }
        }),
    );
    assert!(
        denied_delete.get("error").is_some()
            || denied_delete["result"]["isError"] == Value::Bool(true),
        "unauthorized delete_recipe must be denied: {denied_delete}"
    );

    // Confirm store count remained completely unchanged.
    let after = send(
        &mut stdin,
        &mut reader,
        json!({
            "jsonrpc": "2.0",
            "id": 8,
            "method": "tools/call",
            "params": { "name": "mise.search_recipes", "arguments": { "text": null } }
        }),
    );
    assert_eq!(
        after["result"]["structuredContent"]["output"]["count"].as_u64(),
        Some(initial_count)
    );

    drop(stdin);
    let status = child.wait().unwrap();
    assert!(status.success());
}

#[tokio::test]
async fn mise_cli_mcp_streamable_http_endpoint_enforces_2026_07_28_and_guardrails() {
    let tmp = tempdir().unwrap();
    let (router, _handle) =
        build_mcp_http_router(tmp.path(), "http-mcp-agent", None, true).unwrap();

    // 1. POST /mcp server/discover
    let req = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header("content-type", "application/json")
        .header("accept", "application/json")
        .header("mcp-protocol-version", "2026-07-28")
        .body(Body::from(
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "server/discover",
                "params": {}
            })
            .to_string(),
        ))
        .unwrap();
    let resp = router.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get("mcp-protocol-version")
            .and_then(|v| v.to_str().ok()),
        Some("2026-07-28")
    );
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let disc: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(disc["result"]["supportedVersions"][0], "2026-07-28");

    // 2. POST /mcp tools/call mise.propose_draft -> allowed
    let req_draft = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header("content-type", "application/json")
        .header("accept", "application/json")
        .header("mcp-protocol-version", "2026-07-28")
        .body(Body::from(
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {
                    "name": "mise.propose_draft",
                    "arguments": {
                        "title": "HTTP MCP Draft Noodle",
                        "base_servings": 2.0,
                        "rationale": "Safe draft over Streamable HTTP /mcp"
                    }
                }
            })
            .to_string(),
        ))
        .unwrap();
    let resp = router.clone().oneshot(req_draft).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let draft_res: Value = serde_json::from_slice(&body).unwrap();
    assert!(draft_res.get("error").is_none(), "draft error: {draft_res}");

    // 3. POST /mcp tools/call mise.create_recipe -> denied under default-deny guardrail
    let req_bad = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header("content-type", "application/json")
        .header("accept", "application/json")
        .header("mcp-protocol-version", "2026-07-28")
        .body(Body::from(
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "mise.create_recipe",
                    "arguments": { "title": "Unauthorized HTTP Write", "base_servings": 2.0 }
                }
            })
            .to_string(),
        ))
        .unwrap();
    let resp = router.oneshot(req_bad).await.unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let denied: Value = serde_json::from_slice(&body).unwrap();
    assert!(
        denied.get("error").is_some() || denied["result"]["isError"] == Value::Bool(true),
        "HTTP MCP direct write must be denied: {denied}"
    );
}
