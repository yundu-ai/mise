use super::{IngredientLine, format_natural_ingredient_line, parse_natural_ingredient_line};

fn assert_approx(actual: Option<f64>, expected: f64) {
    let val = actual.expect("expected numeric quantity");
    assert!(
        (val - expected).abs() < 1e-6,
        "expected {expected}, got {val}"
    );
}

#[test]
fn parses_quantity_before_name_with_decimals_fractions_and_chinese_units() {
    let cases = [
        ("200g 面粉", "面粉", 200.0, Some("g"), None),
        ("200 g flour", "flour", 200.0, Some("g"), None),
        ("1.5 tbsp olive oil", "olive oil", 1.5, Some("tbsp"), None),
        ("1/2 cup milk", "milk", 0.5, Some("cup"), None),
        ("1 1/2 tsp salt", "salt", 1.5, Some("tsp"), None),
        ("0.25 勺 糖", "糖", 0.25, Some("勺"), None),
        ("½ cup water", "water", 0.5, Some("cup"), None),
        ("1½ cups flour", "flour", 1.5, Some("cups"), None),
        ("2 勺 生抽", "生抽", 2.0, Some("勺"), None),
        ("200g面粉", "面粉", 200.0, Some("g"), None),
        ("3 large eggs", "large eggs", 3.0, None, None),
        ("0.0001 g 糖", "糖", 0.0001, Some("g"), None),
        (
            "2 tbsp light soy sauce, divided",
            "light soy sauce",
            2.0,
            Some("tbsp"),
            Some("divided"),
        ),
    ];
    for (raw, name, qty, unit, note) in cases {
        let line = parse_natural_ingredient_line(raw, 100.0).expect(raw);
        assert_eq!(line.name, name, "raw={raw}");
        assert_approx(line.quantity, qty);
        assert_eq!(line.unit.as_deref(), unit, "raw={raw}");
        assert_eq!(line.note.as_deref(), note, "raw={raw}");
    }
}

#[test]
fn parses_quantity_after_name_with_prep_notes_and_chinese_numerals() {
    let cases = [
        ("面粉 200g", "面粉", 200.0, Some("g"), None),
        ("面粉 200 g", "面粉", 200.0, Some("g"), None),
        ("生抽 2 勺", "生抽", 2.0, Some("勺"), None),
        ("葱 1 根", "葱", 1.0, Some("根"), None),
        ("鸡蛋 2 个", "鸡蛋", 2.0, Some("个"), None),
        (
            "三文鱼排 320g 带皮擦干",
            "三文鱼排",
            320.0,
            Some("g"),
            Some("带皮擦干"),
        ),
        (
            "白萝卜 400g 滚刀切块",
            "白萝卜",
            400.0,
            Some("g"),
            Some("滚刀切块"),
        ),
        (
            "手擀细面 240g 劲道不糊汤",
            "手擀细面",
            240.0,
            Some("g"),
            Some("劲道不糊汤"),
        ),
        (
            "香葱 60g 切 4 厘米段",
            "香葱",
            60.0,
            Some("g"),
            Some("切 4 厘米段"),
        ),
        (
            "温水 240ml 约蛋液 1.5 倍",
            "温水",
            240.0,
            Some("ml"),
            Some("约蛋液 1.5 倍"),
        ),
        ("面粉：200g", "面粉", 200.0, Some("g"), None),
        ("鸡蛋两个", "鸡蛋", 2.0, Some("个"), None),
        ("白萝卜半根", "白萝卜", 0.5, Some("根"), None),
        ("0卡糖 10g", "0卡糖", 10.0, Some("g"), None),
        ("蒜 0.5", "蒜", 0.5, None, None),
    ];
    for (raw, name, qty, unit, note) in cases {
        let line = parse_natural_ingredient_line(raw, 100.0).expect(raw);
        assert_eq!(line.name, name, "raw={raw}");
        assert_approx(line.quantity, qty);
        assert_eq!(line.unit.as_deref(), unit, "raw={raw}");
        assert_eq!(line.note.as_deref(), note, "raw={raw}");
    }
}

#[test]
fn parses_qualitative_and_ambiguous_lines_without_fabricating_numbers() {
    let cases = [
        ("盐 少许", "盐", Some("少许"), true),
        ("黑胡椒 适量", "黑胡椒", Some("适量"), true),
        ("salt to taste", "salt", Some("to taste"), true),
        ("pinch of salt", "salt", Some("pinch"), true),
        ("a pinch of sea salt", "sea salt", Some("a pinch"), true),
        ("葱姜 若干", "葱姜", Some("若干"), true),
        ("少许盐", "盐", Some("少许"), true),
        ("盐适量", "盐", Some("适量"), true),
        ("生抽 1-2勺", "生抽", Some("1-2勺"), false),
        ("蒜 2~3瓣 切片", "蒜", Some("2~3瓣 切片"), false),
        ("1-2 tbsp olive oil", "olive oil", Some("1-2 tbsp"), false),
        ("糖 约20g", "糖", Some("约20g"), false),
        ("鸡蛋 两三个", "鸡蛋", Some("两三个"), false),
        ("香菜", "香菜", None, false),
        ("五花肉", "五花肉", None, false),
        ("八角", "八角", None, false),
    ];
    for (raw, name, note, has_amount) in cases {
        let line = parse_natural_ingredient_line(raw, 100.0).expect(raw);
        assert_eq!(line.name, name, "raw={raw}");
        assert_eq!(line.quantity, None, "must not fabricate quantity for {raw}");
        assert_eq!(line.unit, None, "raw={raw}");
        assert_eq!(line.note.as_deref(), note, "raw={raw}");
        assert_eq!(line.has_amount(), has_amount, "has_amount raw={raw}");
    }
}

#[test]
fn parses_legacy_pipe_format_and_strips_list_prefixes() {
    let p1 = parse_natural_ingredient_line("面粉 | 200 g | 过筛", 100.0).unwrap();
    assert_eq!(p1.name, "面粉");
    assert_approx(p1.quantity, 200.0);
    assert_eq!(p1.unit.as_deref(), Some("g"));
    assert_eq!(p1.note.as_deref(), Some("过筛"));

    let p2 = parse_natural_ingredient_line("盐 | 少许", 200.0).unwrap();
    assert_eq!(p2.name, "盐");
    assert_eq!(p2.quantity, None);
    assert_eq!(p2.note.as_deref(), Some("少许"));

    let b1 = parse_natural_ingredient_line("- 200g 面粉", 100.0).unwrap();
    assert_eq!(b1.name, "面粉");
    assert_approx(b1.quantity, 200.0);
    assert_eq!(b1.unit.as_deref(), Some("g"));

    let b2 = parse_natural_ingredient_line("• 葱 1 根", 100.0).unwrap();
    assert_eq!(b2.name, "葱");
    assert_approx(b2.quantity, 1.0);
    assert_eq!(b2.unit.as_deref(), Some("根"));

    let b3 = parse_natural_ingredient_line("1. 盐 少许", 100.0).unwrap();
    assert_eq!(b3.name, "盐");
    assert_eq!(b3.quantity, None);
    assert_eq!(b3.note.as_deref(), Some("少许"));

    assert!(parse_natural_ingredient_line("   ", 100.0).is_err());
    assert!(parse_natural_ingredient_line("面粉 | -5 g", 100.0).is_err());
    assert!(parse_natural_ingredient_line("面粉 0g", 100.0).is_err());
    assert!(parse_natural_ingredient_line("1/0 cup milk", 100.0).is_err());
}

#[test]
fn formats_without_pipes_and_round_trips_cleanly() {
    let lines = vec![
        IngredientLine::new("面粉", 100.0)
            .unwrap()
            .with_amount(200.0, "g")
            .unwrap(),
        IngredientLine::new("白萝卜", 200.0)
            .unwrap()
            .with_amount(400.0, "g")
            .unwrap()
            .with_note("滚刀切块"),
        IngredientLine::new("盐", 300.0).unwrap().with_note("少许"),
        IngredientLine::new("姜", 400.0).unwrap().with_note("切片"),
        IngredientLine::new("Light soy sauce", 500.0)
            .unwrap()
            .with_amount(2.0, "tbsp")
            .unwrap(),
        IngredientLine::new("糖", 600.0)
            .unwrap()
            .with_amount(0.0001, "g")
            .unwrap(),
        IngredientLine::new("蒜", 700.0)
            .unwrap()
            .with_amount(0.5, "")
            .unwrap(),
        IngredientLine::new("香葱", 800.0)
            .unwrap()
            .with_amount(60.0, "g")
            .unwrap()
            .with_note("切 4 厘米段"),
        IngredientLine::new("Citrus zest", 900.0)
            .unwrap()
            .with_note("grated to taste"),
    ];

    assert_eq!(format_natural_ingredient_line(&lines[0]), "面粉 200g");
    assert_eq!(
        format_natural_ingredient_line(&lines[1]),
        "白萝卜 400g 滚刀切块"
    );
    assert_eq!(format_natural_ingredient_line(&lines[2]), "盐 少许");

    for original in lines {
        let text = format_natural_ingredient_line(&original);
        assert!(!text.contains('|'), "must not contain pipe: {text}");
        let parsed = parse_natural_ingredient_line(&text, original.position).expect(&text);
        assert_eq!(parsed.name, original.name, "text={text}");
        assert_eq!(parsed.quantity, original.quantity, "text={text}");
        assert_eq!(parsed.unit, original.unit, "text={text}");
        assert_eq!(parsed.note, original.note, "text={text}");
    }
}
