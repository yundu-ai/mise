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
