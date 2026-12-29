use std::fs;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use ironside_kernel::AgentKernel;
use mise_core::MAX_MEDIA_LONG_EDGE;
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use mise_store::{MediaStore, MiseStore, import_mise_bundle, read_zip, validate_mise_bundle_bytes};
use serde_json::json;
use tempfile::tempdir;

use crate::{
    BASE_PREP_CATEGORY, COOKLIKEHOC_CATEGORIES, COOKLIKEHOC_IMPORTER_ID, COOKLIKEHOC_PLUGIN_ID,
    ImporterOutput, MisePluginHost, pack_cooklikehoc_directory,
    register_cooklikehoc_importer_plugin,
};

use super::parser::{extract_duration_secs, parse_dish_markdown};

fn encode_png(width: u32, height: u32) -> Vec<u8> {
    let img = RgbImage::from_pixel(width, height, Rgb([196, 98, 56]));
    let mut cur = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(img)
        .write_to(&mut cur, ImageFormat::Png)
        .unwrap();
    cur.into_inner()
}

#[test]
fn parser_preserves_parenthetical_notes_non_numeric_items_step_durations_and_nutrition() {
    let md = r#"# 小炒黄牛肉

![小炒黄牛肉](../images/dish.png)

## 配料

- 黄牛肉 300g（中央厨房逆纹切片）
- 泡椒 30g（剁碎）
- 蒜苗 适量（切段）

## 步骤

1. 大火热锅滑炒牛肉 45秒 变色盛出。
2. 爆香泡椒后回锅翻炒 2分钟 出锅。
3. 小火慢炖 1小时30分钟 收汁。

## 营养成分

| 项目 | 每份(280g) |
| --- | --- |
| 热量 | 420 kcal |
| 蛋白质 | 34.0 g |
| 脂肪 | 24.5 g |
| 碳水化合物 | 10.0 g |
| 钠 | 860 mg |
"#;

    let dish = parse_dish_markdown(md, "fallback").expect("parse dish");
    assert_eq!(dish.title, "小炒黄牛肉");
    assert_eq!(dish.cover_image.as_deref(), Some("../images/dish.png"));
    assert_eq!(dish.ingredients.len(), 3);

    assert_eq!(dish.ingredients[0].name, "黄牛肉");
    assert_eq!(dish.ingredients[0].quantity, Some(300.0));
    assert_eq!(dish.ingredients[0].unit.as_deref(), Some("g"));
    assert_eq!(
        dish.ingredients[0].note.as_deref(),
        Some("中央厨房逆纹切片")
    );

    assert_eq!(dish.ingredients[2].name, "蒜苗");
    assert_eq!(dish.ingredients[2].quantity, None);
    assert_eq!(dish.ingredients[2].note.as_deref(), Some("适量；切段"));

    assert_eq!(dish.steps.len(), 3);
    assert_eq!(
        dish.steps[0].instruction,
        "大火热锅滑炒牛肉 45秒 变色盛出。"
    );
    assert_eq!(dish.steps[0].suggested_duration_secs, Some(45));
    assert_eq!(dish.steps[1].suggested_duration_secs, Some(120));
    assert_eq!(dish.steps[2].suggested_duration_secs, Some(5400));
    assert_eq!(extract_duration_secs("静置 5分钟 备用"), Some(300));

    let nut = dish.nutrition.expect("nutrition profile");
    assert_eq!(nut.serving_size.as_deref(), Some("每份(280g)"));
    assert_eq!(nut.calories_kcal, Some(420.0));
    assert_eq!(nut.protein_g, Some(34.0));
    assert_eq!(nut.fat_g, Some(24.5));
    assert_eq!(nut.carbohydrate_g, Some(10.0));
    assert_eq!(nut.sodium_mg, Some(860.0));
}

#[test]
fn cooklikehoc_importer_packs_valid_v2_bundle_normalizes_large_images_and_imports_idempotently() {
    assert_eq!(COOKLIKEHOC_CATEGORIES.len(), 14);
    assert_eq!(BASE_PREP_CATEGORY, "配料");

    let tmp = tempdir().unwrap();
    let root = tmp.path().join("hoc-src");
    fs::create_dir_all(root.join("炒菜")).unwrap();
    fs::create_dir_all(root.join("配料")).unwrap();
    fs::create_dir_all(root.join("images")).unwrap();

    // Oversized image (2400x1200) must be resized down to long edge <= 2048px.
    fs::write(root.join("images/wide.png"), encode_png(2400, 1200)).unwrap();
    fs::write(
        root.join("炒菜/小炒黄牛肉.md"),
        r#"# 小炒黄牛肉

![小炒黄牛肉](../images/wide.png)

## 配料
- 黄牛肉 300g（中央厨房逆纹切片）
- 蒜苗 适量（切段）

## 步骤
1. 滑炒牛肉 45秒 盛出。
2. 回锅翻炒 2分钟 出锅。

## 营养成分
| 项目 | 每份(280g) |
| --- | --- |
| 热量 | 420 kcal |
| 蛋白质 | 34.0 g |
"#,
    )
    .unwrap();
    fs::write(
        root.join("配料/秘制炒菜料汁.md"),
        "# 秘制炒菜料汁\n\n## 配料\n- 生抽 100ml（海天）\n\n## 步骤\n1. 搅匀静置 5分钟 备用。\n",
    )
    .unwrap();

    // 1. Direct pack produces valid .mise v2 bundle with normalized image.
    let (direct_bytes, stats) = pack_cooklikehoc_directory(&root, 1_735_000_000_000).unwrap();
    assert_eq!(stats.recipe_count, 2);
    assert_eq!(stats.collection_count, 2);
    assert_eq!(stats.base_prep_count, 1);
    assert_eq!(stats.media_asset_count, 1);

    let check = validate_mise_bundle_bytes(&direct_bytes);
    assert!(check.valid, "validation errors: {:?}", check.errors);
    let entries = read_zip(&direct_bytes).unwrap();
    let manifest: mise_core::RecipeBundleManifest =
        serde_json::from_slice(entries.get("manifest.json").unwrap()).unwrap();
    assert_eq!(manifest.media_assets.len(), 1);
    assert!(manifest.media_assets[0].width <= MAX_MEDIA_LONG_EDGE);
    assert!(manifest.media_assets[0].height <= MAX_MEDIA_LONG_EDGE);

    // 2. Plugin host execution path via register_cooklikehoc_importer_plugin.
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let mut host = MisePluginHost::new();
    let pid = register_cooklikehoc_importer_plugin(&mut host, &mut kernel).unwrap();
    assert_eq!(host.find_plugin_by_key(COOKLIKEHOC_PLUGIN_ID), Some(pid));

    let ImporterOutput::MiseBundleBytes(bundle_bytes) = host
        .run_importer(pid, &root, &json!({}))
        .expect("importer run must succeed")
    else {
        panic!("expected .mise bundle bytes from {COOKLIKEHOC_IMPORTER_ID}");
    };

    // 3. First import inserts 2 recipes & 2 collections (incl. 配料); second import skips 2.
    let store = MiseStore::open_in_memory().unwrap();
    let media = MediaStore::open(tmp.path().join("media")).unwrap();

    let first = import_mise_bundle(&store, &media, &bundle_bytes, "hoc", 1_735_000_000_100)
        .expect("first import");
    assert_eq!(first.imported_recipe_ids.len(), 2);
    assert_eq!(first.skipped_recipe_ids.len(), 0);
    assert!(store.find_collection_by_name("炒菜").unwrap().is_some());
    assert!(
        store
            .find_collection_by_name(BASE_PREP_CATEGORY)
            .unwrap()
            .is_some()
    );

    let second = import_mise_bundle(&store, &media, &bundle_bytes, "hoc", 1_735_000_000_200)
        .expect("second import");
    assert_eq!(second.imported_recipe_ids.len(), 0);
    assert_eq!(second.skipped_recipe_ids.len(), 2);
}
