use crate::{
    AisleCategory, IngredientLine, Recipe, build_shopping_list, format_shopping_list_text,
};

#[test]
fn shopping_list_sums_compatible_units_and_keeps_incompatible_units_side_by_side() {
    let mut r1 = Recipe::new("葱烧鸡胸肉", 2.0, 1_000).unwrap();
    r1.ingredients = vec![
        IngredientLine::new("鸡胸肉", 1024.0)
            .unwrap()
            .with_amount(300.0, "g")
            .unwrap(),
        IngredientLine::new("大葱", 2048.0)
            .unwrap()
            .with_amount(2.0, "根")
            .unwrap(),
        IngredientLine::new("生抽", 3072.0)
            .unwrap()
            .with_amount(30.0, "ml")
            .unwrap(),
    ];

    let mut r2 = Recipe::new("宫保鸡丁", 2.0, 1_001).unwrap();
    r2.ingredients = vec![
        IngredientLine::new("鸡胸肉", 1024.0)
            .unwrap()
            .with_amount(0.7, "kg")
            .unwrap(),
        IngredientLine::new("大葱", 2048.0)
            .unwrap()
            .with_amount(50.0, "g")
            .unwrap(),
        IngredientLine::new("大葱", 3072.0)
            .unwrap()
            .with_note("少许"),
        IngredientLine::new("生抽", 4096.0)
            .unwrap()
            .with_amount(20.0, "毫升")
            .unwrap(),
    ];

    let items = build_shopping_list(&[(r1, 2.0), (r2, 2.0)], &["生抽".into()], 2_000);

    // 鸡胸肉: 300g + 0.7kg = 1.0kg
    let chicken = items
        .iter()
        .find(|i| i.ingredient_name == "鸡胸肉")
        .unwrap();
    assert_eq!(chicken.aisle, AisleCategory::MeatSeafoodEggs);
    assert_eq!(chicken.amounts.len(), 1);
    assert!((chicken.amounts[0].quantity.unwrap() - 1.0).abs() < 1e-6);
    assert_eq!(chicken.amounts[0].unit.as_deref(), Some("kg"));
    assert_eq!(chicken.amounts[0].source_recipes.len(), 2);

    // 大葱: 2根 + 50g + 少许 -> grouped under one item, 3 side-by-side entries, never guessed!
    let scallion = items.iter().find(|i| i.ingredient_name == "大葱").unwrap();
    assert_eq!(scallion.aisle, AisleCategory::Produce);
    assert_eq!(scallion.amounts.len(), 3);

    // 生抽: 30ml + 20毫升 = 50ml, marked as in_pantry from staple memory.
    let soy = items.iter().find(|i| i.ingredient_name == "生抽").unwrap();
    assert!(soy.in_pantry);
    assert_eq!(soy.amounts.len(), 1);
    assert!((soy.amounts[0].quantity.unwrap() - 50.0).abs() < 1e-6);
    assert_eq!(soy.amounts[0].unit.as_deref(), Some("ml"));

    // Export omits in_pantry items (生抽) and groups remaining items by canonical aisle.
    let text = format_shopping_list_text(&items);
    assert!(text.contains("[Produce]"));
    assert!(text.contains("大葱"));
    assert!(text.contains("[Meat & Dairy]"));
    assert!(text.contains("1kg"));
    assert!(!text.contains("生抽"));
}

#[test]
fn exports_trace_amounts_and_distinguish_preparation_from_quantity() {
    let mut dish = Recipe::new("姜葱鸡", 2., 0).unwrap();
    dish.ingredients = vec![
        IngredientLine::new("鸡肉", 1.)
            .unwrap()
            .with_amount(250., "g")
            .unwrap(),
        IngredientLine::new("姜", 2.).unwrap().with_note("切片"),
        IngredientLine::new("葱", 3.).unwrap().with_note("少许"),
    ];
    let items = build_shopping_list(&[(dish, 2.)], &[], 0);
    for output in [
        format_shopping_list_text(&items),
        crate::shopping_list_reminder_items(&items).join("\n"),
    ] {
        assert!(output.contains("250g · 姜葱鸡"), "{output}");
        assert!(
            output.contains("quantity unspecified · 切片 · 姜葱鸡"),
            "{output}"
        );
        assert!(output.contains("少许 · 姜葱鸡"), "{output}");
        assert_eq!(output.matches("quantity unspecified").count(), 1);
    }
}

#[test]
fn chinese_prep_aliases_extract_base_names_preserve_prep_notes_and_block_false_merges() {
    use crate::{
        build_shopping_list_with_aliases, procurement_base_name, suggest_purchase_alias,
        suggested_purchase_name,
    };
    use std::collections::BTreeSet;

    // Ginger family -> 生姜
    for (variant, expected_prep) in [
        ("嫩姜丝", Some("嫩姜切丝")),
        ("老姜片", Some("老姜切片")),
        ("姜片", Some("切片")),
        ("姜末", Some("切末")),
    ] {
        let s = suggest_purchase_alias(variant).expect(variant);
        assert_eq!(s.base_name, "生姜");
        assert_eq!(s.prep_note, expected_prep);
    }
    assert_eq!(suggested_purchase_name("生姜"), None);
    assert_eq!(procurement_base_name("生姜"), "生姜");

    // Scallion family -> 小葱; Welsh onion -> 大葱; Bulb onion -> 洋葱 (NEVER cross-merged!)
    for variant in ["小葱段", "葱花", "葱段", "香葱"] {
        assert_eq!(suggested_purchase_name(variant), Some("小葱"), "{variant}");
    }
    assert_eq!(suggested_purchase_name("大葱段"), Some("大葱"));
    assert_eq!(suggested_purchase_name("洋葱"), None);
    assert_eq!(suggested_purchase_name("洋葱丝"), Some("洋葱"));
    assert_ne!(procurement_base_name("洋葱"), procurement_base_name("小葱"));
    assert_ne!(procurement_base_name("洋葱"), procurement_base_name("香葱"));
    assert_ne!(procurement_base_name("洋葱"), procurement_base_name("葱段"));
    assert_ne!(
        procurement_base_name("大葱段"),
        procurement_base_name("小葱")
    );

    // Garlic & radish prep forms
    for variant in ["蒜末", "蒜片", "蒜瓣"] {
        assert_eq!(suggested_purchase_name(variant), Some("大蒜"), "{variant}");
    }
    assert_eq!(suggested_purchase_name("大蒜"), None);
    assert_eq!(suggested_purchase_name("白萝卜块"), Some("白萝卜"));
    assert_eq!(procurement_base_name("白萝卜"), "白萝卜");

    // Compound & distinct ingredients MUST NEVER be suggested
    for distinct in [
        "葱姜丝",
        "葱姜",
        "葱蒜",
        "蒜苗",
        "蒜苔",
        "红葱头",
        "蒜蓉辣酱",
    ] {
        assert_eq!(suggested_purchase_name(distinct), None, "{distinct}");
    }

    // End-to-end reversible merge preserves prep notes and keeps 洋葱 completely separate.
    let mut r1 = Recipe::new("姜葱捞面", 2.0, 1).unwrap();
    r1.ingredients = vec![
        IngredientLine::new("嫩姜丝", 1.0)
            .unwrap()
            .with_amount(20.0, "g")
            .unwrap(),
        IngredientLine::new("香葱", 2.0)
            .unwrap()
            .with_amount(40.0, "g")
            .unwrap(),
    ];
    let mut r2 = Recipe::new("清炖萝卜牛腩", 2.0, 2).unwrap();
    r2.ingredients = vec![
        IngredientLine::new("老姜片", 1.0)
            .unwrap()
            .with_amount(30.0, "g")
            .unwrap(),
        IngredientLine::new("白萝卜块", 2.0)
            .unwrap()
            .with_amount(400.0, "g")
            .unwrap(),
        IngredientLine::new("洋葱", 3.0)
            .unwrap()
            .with_amount(1.0, "个")
            .unwrap(),
        IngredientLine::new("葱花", 4.0)
            .unwrap()
            .with_amount(10.0, "g")
            .unwrap(),
    ];

    // Default build never auto-merges without explicit user confirmation.
    let unmerged = build_shopping_list(&[(r1.clone(), 2.0), (r2.clone(), 2.0)], &[], 10);
    assert_eq!(unmerged.len(), 6);

    // Confirmed aliases merge cleanly into procurement bases while preserving prep notes.
    let confirmed: BTreeSet<String> = ["嫩姜丝", "老姜片", "香葱", "葱花", "白萝卜块", "洋葱"]
        .into_iter()
        .map(String::from)
        .collect();
    let merged = build_shopping_list_with_aliases(&[(r1, 2.0), (r2, 2.0)], &[], 10, &confirmed);
    assert_eq!(merged.len(), 4); // 生姜, 小葱, 白萝卜, 洋葱

    let ginger = merged.iter().find(|i| i.ingredient_name == "生姜").unwrap();
    assert_eq!(ginger.amounts.len(), 1);
    assert!((ginger.amounts[0].quantity.unwrap() - 50.0).abs() < 1e-6);
    assert!(
        ginger.amounts[0]
            .note
            .as_deref()
            .unwrap()
            .contains("嫩姜切丝")
    );
    assert!(
        ginger.amounts[0]
            .note
            .as_deref()
            .unwrap()
            .contains("老姜切片")
    );
    assert!(ginger.amounts[0].merged_aliases.contains("嫩姜丝"));
    assert!(ginger.amounts[0].merged_aliases.contains("老姜片"));

    let scallion = merged.iter().find(|i| i.ingredient_name == "小葱").unwrap();
    assert!((scallion.amounts[0].quantity.unwrap() - 50.0).abs() < 1e-6);
    assert!(
        scallion.amounts[0]
            .note
            .as_deref()
            .unwrap()
            .contains("切葱花")
    );

    let onion = merged.iter().find(|i| i.ingredient_name == "洋葱").unwrap();
    assert_eq!(onion.amounts[0].quantity, Some(1.0));
    assert_eq!(onion.amounts[0].unit.as_deref(), Some("个"));

    let radish = merged
        .iter()
        .find(|i| i.ingredient_name == "白萝卜")
        .unwrap();
    assert_eq!(radish.amounts[0].note.as_deref(), Some("切块"));
}
