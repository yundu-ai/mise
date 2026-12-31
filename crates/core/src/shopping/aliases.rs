//! Reversible Chinese & English procurement alias and prep-form extraction.
//!
//! Exact suggestions only: compound ingredients (`葱姜丝`, `葱蒜`) and distinct or ambiguous items
//! (`洋葱` vs `小葱`, `大葱` vs `小葱`, `红葱头`, `蒜苗`, `蒜苔`) are never merged together.

/// Suggested procurement base name and optional preparation note extracted from an ingredient name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PurchaseAliasSuggestion {
    pub base_name: &'static str,
    pub prep_note: Option<&'static str>,
}

impl PurchaseAliasSuggestion {
    const fn new(base_name: &'static str, prep_note: Option<&'static str>) -> Self {
        Self {
            base_name,
            prep_note,
        }
    }
}

/// Suggests a procurement base name and extracted prep form for known Chinese/English variants.
///
/// Returns `None` when `name` is already a canonical procurement base name, a compound ingredient,
/// or a distinct/ambiguous ingredient.
pub fn suggest_purchase_alias(name: &str) -> Option<PurchaseAliasSuggestion> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }

    let cn = match trimmed {
        // Ginger family -> 生姜
        "姜" => Some(PurchaseAliasSuggestion::new("生姜", None)),
        "嫩姜" => Some(PurchaseAliasSuggestion::new("生姜", Some("嫩姜"))),
        "老姜" => Some(PurchaseAliasSuggestion::new("生姜", Some("老姜"))),
        "嫩姜丝" => Some(PurchaseAliasSuggestion::new("生姜", Some("嫩姜切丝"))),
        "嫩姜片" => Some(PurchaseAliasSuggestion::new("生姜", Some("嫩姜切片"))),
        "老姜片" => Some(PurchaseAliasSuggestion::new("生姜", Some("老姜切片"))),
        "老姜丝" => Some(PurchaseAliasSuggestion::new("生姜", Some("老姜切丝"))),
        "姜丝" | "生姜丝" => Some(PurchaseAliasSuggestion::new("生姜", Some("切丝"))),
        "姜片" | "生姜片" => Some(PurchaseAliasSuggestion::new("生姜", Some("切片"))),
        "姜末" | "生姜末" => Some(PurchaseAliasSuggestion::new("生姜", Some("切末"))),
        "姜块" => Some(PurchaseAliasSuggestion::new("生姜", Some("切块"))),
        "姜蓉" | "姜泥" => Some(PurchaseAliasSuggestion::new("生姜", Some("擦蓉"))),

        // Scallion family -> 小葱 (strictly distinct from 洋葱 and 大葱)
        "香葱" | "细香葱" => Some(PurchaseAliasSuggestion::new("小葱", None)),
        "小葱段" | "香葱段" | "葱段" => {
            Some(PurchaseAliasSuggestion::new("小葱", Some("切段")))
        }
        "葱花" | "小葱花" | "香葱花" | "香葱末" | "小葱末" => {
            Some(PurchaseAliasSuggestion::new("小葱", Some("切葱花")))
        }
        "葱丝" | "小葱丝" => Some(PurchaseAliasSuggestion::new("小葱", Some("切丝"))),

        // Welsh onion / leek family -> 大葱 (strictly distinct from 小葱 and 洋葱)
        "大葱段" => Some(PurchaseAliasSuggestion::new("大葱", Some("切段"))),
        "大葱丝" => Some(PurchaseAliasSuggestion::new("大葱", Some("切丝"))),
        "大葱片" => Some(PurchaseAliasSuggestion::new("大葱", Some("切片"))),
        "大葱末" => Some(PurchaseAliasSuggestion::new("大葱", Some("切末"))),
        "葱白" | "大葱白" => Some(PurchaseAliasSuggestion::new("大葱", Some("取葱白"))),

        // Bulb onion family -> 洋葱 (NEVER merges with 小葱 / 香葱 / 大葱 / 葱)
        "洋葱丝" => Some(PurchaseAliasSuggestion::new("洋葱", Some("切丝"))),
        "洋葱丁" => Some(PurchaseAliasSuggestion::new("洋葱", Some("切丁"))),
        "洋葱块" => Some(PurchaseAliasSuggestion::new("洋葱", Some("切块"))),
        "洋葱片" => Some(PurchaseAliasSuggestion::new("洋葱", Some("切片"))),
        "洋葱末" => Some(PurchaseAliasSuggestion::new("洋葱", Some("切末"))),

        // Garlic family -> 大蒜 (strictly distinct from 蒜苗 / 蒜苔)
        "蒜" | "蒜瓣" | "大蒜瓣" | "蒜头" => {
            Some(PurchaseAliasSuggestion::new("大蒜", None))
        }
        "蒜末" | "大蒜末" => Some(PurchaseAliasSuggestion::new("大蒜", Some("切末"))),
        "蒜片" | "大蒜片" => Some(PurchaseAliasSuggestion::new("大蒜", Some("切片"))),
        "蒜蓉" | "蒜泥" => Some(PurchaseAliasSuggestion::new("大蒜", Some("捣蒜蓉"))),
        "蒜粒" => Some(PurchaseAliasSuggestion::new("大蒜", Some("切粒"))),

        // Common Chinese produce & protein prep cuts
        "白萝卜块" => Some(PurchaseAliasSuggestion::new("白萝卜", Some("切块"))),
        "白萝卜丝" => Some(PurchaseAliasSuggestion::new("白萝卜", Some("切丝"))),
        "白萝卜片" => Some(PurchaseAliasSuggestion::new("白萝卜", Some("切片"))),
        "白萝卜丁" => Some(PurchaseAliasSuggestion::new("白萝卜", Some("切丁"))),
        "胡萝卜块" => Some(PurchaseAliasSuggestion::new("胡萝卜", Some("切块"))),
        "胡萝卜丝" => Some(PurchaseAliasSuggestion::new("胡萝卜", Some("切丝"))),
        "胡萝卜片" => Some(PurchaseAliasSuggestion::new("胡萝卜", Some("切片"))),
        "胡萝卜丁" => Some(PurchaseAliasSuggestion::new("胡萝卜", Some("切丁"))),
        "马铃薯" => Some(PurchaseAliasSuggestion::new("土豆", None)),
        "土豆块" => Some(PurchaseAliasSuggestion::new("土豆", Some("切块"))),
        "土豆丝" => Some(PurchaseAliasSuggestion::new("土豆", Some("切丝"))),
        "土豆片" => Some(PurchaseAliasSuggestion::new("土豆", Some("切片"))),
        "土豆丁" => Some(PurchaseAliasSuggestion::new("土豆", Some("切丁"))),
        "西红柿" => Some(PurchaseAliasSuggestion::new("番茄", None)),
        "西红柿块" | "番茄块" => Some(PurchaseAliasSuggestion::new("番茄", Some("切块"))),
        "西红柿丁" | "番茄丁" => Some(PurchaseAliasSuggestion::new("番茄", Some("切丁"))),
        "青椒丝" => Some(PurchaseAliasSuggestion::new("青椒", Some("切丝"))),
        "青椒块" => Some(PurchaseAliasSuggestion::new("青椒", Some("切块"))),
        "青椒丁" => Some(PurchaseAliasSuggestion::new("青椒", Some("切丁"))),
        "青椒片" => Some(PurchaseAliasSuggestion::new("青椒", Some("切片"))),
        "红椒丝" => Some(PurchaseAliasSuggestion::new("红椒", Some("切丝"))),
        "红椒块" => Some(PurchaseAliasSuggestion::new("红椒", Some("切块"))),
        "红椒丁" => Some(PurchaseAliasSuggestion::new("红椒", Some("切丁"))),
        "香菜段" => Some(PurchaseAliasSuggestion::new("香菜", Some("切段"))),
        "香菜碎" | "香菜末" => Some(PurchaseAliasSuggestion::new("香菜", Some("切碎"))),
        "五花肉片" => Some(PurchaseAliasSuggestion::new("五花肉", Some("切片"))),
        "五花肉块" => Some(PurchaseAliasSuggestion::new("五花肉", Some("切块"))),
        "五花肉丁" => Some(PurchaseAliasSuggestion::new("五花肉", Some("切丁"))),
        "鸡胸肉丝" => Some(PurchaseAliasSuggestion::new("鸡胸肉", Some("切丝"))),
        "鸡胸肉丁" => Some(PurchaseAliasSuggestion::new("鸡胸肉", Some("切丁"))),
        "鸡胸肉片" => Some(PurchaseAliasSuggestion::new("鸡胸肉", Some("切片"))),
        "鸡胸肉块" => Some(PurchaseAliasSuggestion::new("鸡胸肉", Some("切块"))),
        "牛腩块" => Some(PurchaseAliasSuggestion::new("牛腩", Some("切块"))),
        "排骨块" | "排骨段" => Some(PurchaseAliasSuggestion::new("排骨", Some("斩块"))),
        _ => None,
    };
    if cn.is_some() {
        return cn;
    }

    match trimmed.to_ascii_lowercase().as_str() {
        "green onions" | "spring onions" => Some(PurchaseAliasSuggestion::new("scallions", None)),
        "sliced scallions" => Some(PurchaseAliasSuggestion::new("scallions", Some("sliced"))),
        "chopped scallions" => Some(PurchaseAliasSuggestion::new("scallions", Some("chopped"))),
        "ginger slices" => Some(PurchaseAliasSuggestion::new("ginger", Some("sliced"))),
        "ginger slivers" => Some(PurchaseAliasSuggestion::new("ginger", Some("slivered"))),
        "minced ginger" => Some(PurchaseAliasSuggestion::new("ginger", Some("minced"))),
        "grated ginger" => Some(PurchaseAliasSuggestion::new("ginger", Some("grated"))),
        "young ginger" => Some(PurchaseAliasSuggestion::new("ginger", Some("young ginger"))),
        "garlic cloves" => Some(PurchaseAliasSuggestion::new("garlic", None)),
        "minced garlic" => Some(PurchaseAliasSuggestion::new("garlic", Some("minced"))),
        "sliced garlic" => Some(PurchaseAliasSuggestion::new("garlic", Some("sliced"))),
        "crushed garlic" => Some(PurchaseAliasSuggestion::new("garlic", Some("crushed"))),
        "daikon chunks" => Some(PurchaseAliasSuggestion::new(
            "daikon radish",
            Some("cut into chunks"),
        )),
        "daikon slices" => Some(PurchaseAliasSuggestion::new(
            "daikon radish",
            Some("sliced"),
        )),
        _ => None,
    }
}

/// Exact procurement base-name suggestion for a known variant or prep form.
/// Compound ingredients and unlisted names return `None`.
pub fn suggested_purchase_name(name: &str) -> Option<&'static str> {
    suggest_purchase_alias(name).map(|s| s.base_name)
}

/// Returns the canonical procurement base name for `name` (or trimmed `name` itself if already base).
pub fn procurement_base_name(name: &str) -> &str {
    suggested_purchase_name(name).unwrap_or_else(|| name.trim())
}
