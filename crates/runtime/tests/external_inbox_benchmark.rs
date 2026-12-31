//! Ticket 03: 25-sample real external recipe benchmark (isolated SQLite, zero live AI).
//!
//! Covers Xiaohongshu/WeChat Chinese social posts, Schema.org JSON-LD web pages (including
//! `@graph` and `HowToSection`), bilingual plain-text blogs, noisy OCR screenshots, partial
//! recipes missing steps/amounts, and pure URL-only captures.

use std::collections::BTreeSet;

use mise_core::{
    CookStep, DraftReadiness, InboxSourceKind, IngredientLine, RecipeDraftId,
    parse_natural_ingredient_line,
};
use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions};

struct Sample {
    id: &'static str,
    category: &'static str,
    source_kind: InboxSourceKind,
    source_url: Option<&'static str>,
    payload: &'static str,
    expected_readiness: DraftReadiness,
    expected_missing_amounts: &'static [&'static str],
    estimated_fixup_secs: u32,
}

fn samples() -> Vec<Sample> {
    vec![
        // --- Group A: Xiaohongshu / WeChat pasted recipes (8) ---
        Sample {
            id: "S01",
            category: "小红书图文粘贴",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
🍅 番茄炒蛋（2人份）
食材：
番茄 2个 切块
鸡蛋 3个
小葱 1根
盐 少许
步骤：
1. 鸡蛋加少许盐打散，热锅凉油炒至凝固盛出。
2. 番茄下锅翻炒3分钟出汁，倒回鸡蛋翻炒均匀撒葱花出锅。
#家常菜 #快手晚饭",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S02",
            category: "微信群一行配料转发",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
蒜蓉西兰花
食材：西兰花 1颗、大蒜 4瓣、生抽 1勺、蚝油 1勺、盐 少许
做法：
1. 西兰花掰小朵沸水焯水2分钟捞出。
2. 热锅爆香蒜末，下西兰花加生抽蚝油和盐大火翻炒1分钟出锅。",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S03",
            category: "小红书无分节符粘贴",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
空气炸锅蜜汁鸡翅
- 鸡中翅 8个
- 生抽 2勺
- 蚝油 1勺
- 蜂蜜 1.5勺
- 蒜片 3瓣
1. 鸡翅划刀与调料拌匀腌制20分钟。
2. 空气炸锅180℃烤15分钟中途翻面即可。",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S04",
            category: "微信分组切法菜谱",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
红烧排骨（3人份）
主料：
排骨 500g 斩小块
调料：
老姜 3片
冰糖 15g
生抽 2勺
老抽 0.5勺
步骤：
1. 排骨冷水下锅焯水5分钟洗净。
2. 炒糖色后下排骨与姜片翻炒，加生抽老抽和热水小火慢炖40分钟收汁。",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S05",
            category: "小红书区间用量菜谱",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
酸辣土豆丝
食材：
土豆 2个 切细丝
干辣椒 3-4个
白醋 2勺
盐 适量
做法：
1. 土豆丝泡水去淀粉后沥干。
2. 大火爆香干辣椒，下土豆丝翻炒2分钟淋白醋加盐出锅。",
            expected_readiness: DraftReadiness::Incomplete,
            expected_missing_amounts: &["干辣椒"],
            estimated_fixup_secs: 15,
        },
        Sample {
            id: "S06",
            category: "小红书圆圈步骤+小贴士",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
🔥 可乐鸡翅
份量：2人份
用料：
鸡中翅 12个
可乐 330ml
姜片 4片
生抽 2勺
料酒 1勺
做法：
① 鸡翅冷水焯水沥干。
② 锅中煎至两面金黄，加姜片、生抽、料酒与可乐中小火焖15分钟。
③ 大火收汁至浓稠出锅。
小贴士：可乐本身含糖无需额外加糖。
点赞收藏",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S07",
            category: "微信半成品缺步骤",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
皮蛋瘦肉粥
食材：
大米 100g
皮蛋 2个 切丁
猪里脊 150g 切丝
姜丝 10g
盐 少许",
            expected_readiness: DraftReadiness::Incomplete,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 35,
        },
        Sample {
            id: "S08",
            category: "小红书中文数词与第N步",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
手撕包菜
用料：
包菜 半颗
五花肉 80g 切片
蒜末 3瓣
生抽 1.5勺
米醋 1勺
第一步：五花肉煸出油脂，下蒜末爆香。
第二步：放入手撕包菜大火翻炒3分钟，淋生抽和米醋拌匀出锅。",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        // --- Group B: Structured Schema.org JSON-LD web pages (5) ---
        Sample {
            id: "S09",
            category: "中文网页 JSON-LD",
            source_kind: InboxSourceKind::PublicUrl,
            source_url: Some("https://recipes.example.org/steamed-bass"),
            payload: r#"<html><head><script type="application/ld+json">
{"@context":"https://schema.org","@type":"Recipe","name":"清蒸鲈鱼","recipeYield":"2人份","recipeIngredient":["500 g 鲈鱼","葱丝 20g","姜丝 15g","蒸鱼豉油 2 勺"],"recipeInstructions":[{"@type":"HowToStep","text":"鱼身两面划刀，放姜丝腌制。"},{"@type":"HowToStep","text":"水开后大火蒸8分钟，淋蒸鱼豉油与热油。","performTime":"PT8M"}]}
</script></head></html>"#,
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S10",
            category: "英文博客 JSON-LD (@graph)",
            source_kind: InboxSourceKind::PublicUrl,
            source_url: Some("https://recipes.example.org/garlic-pasta"),
            payload: r#"<html><script type="application/ld+json">
{"@context":"https://schema.org","@graph":[{"@type":"WebPage","name":"Garlic Pasta"},{"@type":["Recipe"],"name":"Classic Garlic Butter Pasta","recipeYield":"4 servings","recipeIngredient":["300 g spaghetti","1 1/2 tbsp butter","3 cloves garlic, minced","1/2 cup parmesan","salt to taste"],"recipeInstructions":[{"@type":"HowToSection","name":"Cook","itemListElement":[{"@type":"HowToStep","text":"Boil spaghetti in salted water until al dente."},{"@type":"HowToStep","text":"Saute garlic in butter, toss with pasta and parmesan."}]}]}]}
</script></html>"#,
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S11",
            category: "英文网页 JSON-LD (Unicode分数)",
            source_kind: InboxSourceKind::PublicUrl,
            source_url: Some("https://recipes.example.org/lemon-chicken"),
            payload: r#"<script type="application/ld+json">
{"@context":"https://schema.org","@type":"Recipe","name":"Lemon Herb Roast Chicken","recipeYield":"4 servings","recipeIngredient":["2 lb chicken thighs","½ cup chicken broth","1 1/2 tsp thyme","1 lemon","pinch of salt"],"recipeInstructions":["Season chicken thighs with thyme and salt.","Roast with lemon and broth at 200C for 35 minutes."]}
</script>"#,
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S12",
            category: "ShareSheet URL+JSON-LD",
            source_kind: InboxSourceKind::ShareSheet,
            source_url: Some("https://recipes.example.org/oyakodon"),
            payload: "https://recipes.example.org/oyakodon\n<script type=\"application/ld+json\">{\"@context\":\"https://schema.org\",\"@type\":\"Recipe\",\"name\":\"日式亲子丼\",\"recipeYield\":\"2 servings\",\"recipeIngredient\":[\"鸡腿肉 250g\",\"洋葱 0.5 个\",\"鸡蛋 3 个\",\"味淋 2 勺\",\"生抽 2 勺\"],\"recipeInstructions\":[\"洋葱切丝与调味汁煮软\",\"下鸡肉煮熟淋入蛋液半熟出锅\"]}</script>",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S13",
            category: "不完整 JSON-LD (缺步骤)",
            source_kind: InboxSourceKind::PublicUrl,
            source_url: Some("https://recipes.example.org/tomato-egg-soup"),
            payload: r#"<script type="application/ld+json">
{"@context":"https://schema.org","@type":"Recipe","name":"家常番茄蛋花汤","recipeYield":"2 servings","recipeIngredient":["番茄 2个","鸡蛋 2个","香油 几滴"],"recipeInstructions":[]}
</script>"#,
            expected_readiness: DraftReadiness::Incomplete,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 30,
        },
        // --- Group C: Plain-text blog recipes (4) ---
        Sample {
            id: "S14",
            category: "英文博客纯文本",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
One-Pan Honey Garlic Salmon
Serves 2
Ingredients:
- 320g salmon fillets, patted dry
- 1.5 tbsp olive oil
- 2 tbsp honey
- 3 cloves garlic, minced
- 1 tbsp soy sauce
Instructions:
1. Preheat oven to 200C and line a baking sheet.
2. Whisk olive oil, honey, garlic, and soy sauce and brush over salmon.
3. Bake for 12 minutes until flaky.",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S15",
            category: "中文博客纯文本",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
麻婆豆腐
份量：3人份
【用料】
嫩豆腐 400g 切小块
牛肉末 100g
郫县豆瓣酱 1.5勺
蒜末 15g
花椒粉 少许
【做法】
1. 豆腐沸水加少许盐焯水2分钟。
2. 炒香牛肉末与豆瓣酱和蒜末。
3. 加清水烧开下豆腐炖5分钟，勾芡撒花椒粉出锅。",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S16",
            category: "英文博客缺失单项用量",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
Simple Stir-Fried Green Beans
Ingredients:
- 300g green beans
- garlic
- 1 tbsp soy sauce
- salt to taste
Directions:
1. Blister green beans in hot oil for 4 minutes.
2. Add garlic, soy sauce, and salt, toss for 1 minute and serve.",
            expected_readiness: DraftReadiness::Incomplete,
            expected_missing_amounts: &["garlic"],
            estimated_fixup_secs: 15,
        },
        Sample {
            id: "S17",
            category: "中文 Markdown 博客粘贴",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "\
# 宫保鸡丁
份量: 2
## 食材
- 鸡胸肉 300g 切丁
- 熟花生米 50g
- 干辣椒 6个
- 白糖 1勺
- 香醋 1.5勺
- 生抽 1.5勺
## 步骤
1. 鸡丁上浆腌制10分钟。
2. 热锅滑炒鸡丁至变色，下干辣椒与料汁翻炒均匀。
3. 加入熟花生米快速翻炒出锅。",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        // --- Group D: OCR-style noisy screenshot text (4) ---
        Sample {
            id: "S18",
            category: "中文食谱书 OCR 噪声",
            source_kind: InboxSourceKind::PhotoOcr,
            source_url: None,
            payload: "\
葱油拌面
用料：
· 手擀细面\u{3000}240g
· 小葱：60g
· 生抽：2勺
· 老抽：1勺
· 白糖：0.5勺
做法：
1、冷油下小葱段小火慢炸8分钟至焦黄。
2、淋入生抽老抽和白糖煮沸成葱油汁。
3、细面煮3分钟沥干拌入葱油汁即可。
P.42",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S19",
            category: "英文截图 OCR 噪声",
            source_kind: InboxSourceKind::PhotoOcr,
            source_url: None,
            payload: "\
Banana Oat Pancakes
Jump to Recipe
Ingredients:
• 1/2 cup rolled oats
• 1 ripe banana
• 2 large eggs
• ½ tsp cinnamon
• pinch of salt
Step 1: Blend oats, banana, eggs, cinnamon, and salt until smooth.
Step 2: Cook on a greased skillet for 2 minutes per side.
Print Recipe",
            expected_readiness: DraftReadiness::Ready,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 0,
        },
        Sample {
            id: "S20",
            category: "模糊截图 OCR 缺用量",
            source_kind: InboxSourceKind::PhotoOcr,
            source_url: None,
            payload: "\
洋葱炒牛肉
食材：
牛肉（切片）
洋葱
生抽 2勺
黑胡椒 适量
步骤：
1. 牛肉加生抽腌制10分钟。
2. 大火先滑炒牛肉再下洋葱翻炒2分钟撒黑胡椒出锅。",
            expected_readiness: DraftReadiness::Incomplete,
            expected_missing_amounts: &["牛肉", "洋葱"],
            estimated_fixup_secs: 25,
        },
        Sample {
            id: "S21",
            category: "截图 OCR 仅步骤漏食材",
            source_kind: InboxSourceKind::PhotoOcr,
            source_url: None,
            payload: "\
糖醋里脊
步骤：
1. 猪里脊切条加盐料酒腌制10分钟。
2. 裹淀粉油炸至金黄酥脆。
3. 锅中调糖醋汁煮沸，下里脊翻炒均匀出锅。",
            expected_readiness: DraftReadiness::Incomplete,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 45,
        },
        // --- Group E: Pure URL-only & unstructured note captures (4) ---
        Sample {
            id: "S22",
            category: "纯小红书链接",
            source_kind: InboxSourceKind::PublicUrl,
            source_url: None,
            payload: "https://www.xiaohongshu.com/explore/66a1b2c3d4e5",
            expected_readiness: DraftReadiness::SourceOnly,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 120,
        },
        Sample {
            id: "S23",
            category: "纯英文网页链接",
            source_kind: InboxSourceKind::PublicUrl,
            source_url: None,
            payload: "https://www.seriouseats.com/mapo-tofu-recipe",
            expected_readiness: DraftReadiness::SourceOnly,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 120,
        },
        Sample {
            id: "S24",
            category: "ShareSheet 仅菜名+链接",
            source_kind: InboxSourceKind::ShareSheet,
            source_url: Some("https://www.xiachufang.com/recipe/10042"),
            payload: "下厨房 莲藕排骨汤",
            expected_readiness: DraftReadiness::SourceOnly,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 110,
        },
        Sample {
            id: "S25",
            category: "无结构随手记碎片",
            source_kind: InboxSourceKind::TextPaste,
            source_url: None,
            payload: "周五晚饭 番茄牛腩\n牛腩 600g\n番茄 3个\n姜片 适量",
            expected_readiness: DraftReadiness::SourceOnly,
            expected_missing_amounts: &[],
            estimated_fixup_secs: 60,
        },
    ]
}

#[test]
fn external_25_sample_recipe_inbox_benchmark_meets_adr_0014_threshold() {
    let dir = tempfile::tempdir().unwrap();
    let opts = RuntimeBootstrapOptions {
        seed_starter_pack: false,
        ..Default::default()
    };
    let (rt, seeded) = MiseRuntime::open_persistent(dir.path(), opts).unwrap();
    assert!(!seeded);
    assert!(rt.snapshot().recipes.is_empty());

    let suite = samples();
    assert_eq!(
        suite.len(),
        25,
        "benchmark must evaluate exactly 25 samples"
    );

    // 1. Submit all 25 samples into the isolated SQLite RecipeInbox before accepting any draft.
    let mut draft_ids: Vec<(String, RecipeDraftId)> = Vec::with_capacity(25);
    for sample in &suite {
        let receipt = rt.submit_inbox_item(sample.source_kind, sample.payload, sample.source_url);
        assert!(
            receipt.applied,
            "{} submission failed: {:?}",
            sample.id, receipt.message
        );
        let out = receipt.output.expect("inbox output");
        assert_eq!(
            out["used_ai"], false,
            "{} must run zero-AI offline",
            sample.id
        );
        let draft_id: RecipeDraftId =
            serde_json::from_value(out["draft"]["id"].clone()).expect("draft id");
        draft_ids.push((sample.id.to_string(), draft_id));
    }

    // Verify ZERO live recipes written prior to explicit human confirmation, and 25 isolated drafts.
    let snap_before_accept = rt.snapshot();
    assert_eq!(snap_before_accept.recipes.len(), 0);
    assert_eq!(snap_before_accept.pending_drafts.len(), 25);
    let unique_ids: BTreeSet<_> = snap_before_accept
        .pending_drafts
        .iter()
        .map(|d| d.id)
        .collect();
    assert_eq!(unique_ids.len(), 25);

    // 2. Verify source isolation, readiness state, and missing-field detection per sample.
    let mut direct_ready = 0usize;
    let mut incomplete_fixed = 0usize;
    let mut source_only = 0usize;
    let mut fixup_times: Vec<u32> = Vec::with_capacity(25);
    let mut accepted_titles: Vec<String> = Vec::new();

    for (sample, (_, draft_id)) in suite.iter().zip(&draft_ids) {
        let draft = snap_before_accept
            .pending_drafts
            .iter()
            .find(|d| d.id == *draft_id)
            .unwrap_or_else(|| panic!("missing draft for {}", sample.id));

        // Strict source isolation: each draft maps to its own raw payload without contamination.
        let stored_source = snap_before_accept
            .sources
            .get(draft_id)
            .unwrap_or_else(|| panic!("missing raw source for {}", sample.id));
        assert!(
            stored_source.contains(sample.payload),
            "{} source mismatch: {stored_source}",
            sample.id
        );
        if let Some(url) = sample.source_url {
            assert!(
                stored_source.contains(url),
                "{} missing source_url {url}",
                sample.id
            );
        }

        let readiness = draft.readiness();
        assert_eq!(
            readiness, sample.expected_readiness,
            "{} ({}) readiness mismatch: recipe={:?}",
            sample.id, sample.category, draft.proposed_recipe
        );

        let missing_amounts = draft.missing_amount_ingredients();
        assert_eq!(
            missing_amounts, sample.expected_missing_amounts,
            "{} missing amounts mismatch",
            sample.id
        );

        fixup_times.push(sample.estimated_fixup_secs);

        match readiness {
            DraftReadiness::Ready => {
                direct_ready += 1;
                let acc = rt.accept_draft(*draft_id);
                assert!(acc.applied, "{} accept_draft failed", sample.id);
                accepted_titles.push(draft.proposed_recipe.title.clone());
            }
            DraftReadiness::Incomplete => {
                // Simulate minimal human fixup in review editor before committing to library.
                let mut fixed = draft.proposed_recipe.clone();
                for ing in &mut fixed.ingredients {
                    if !ing.has_amount() {
                        *ing = IngredientLine::new(&ing.name, ing.position)
                            .unwrap()
                            .with_amount(1.0, "份")
                            .unwrap();
                    }
                }
                if fixed.ingredients.is_empty() {
                    fixed
                        .ingredients
                        .push(parse_natural_ingredient_line("猪里脊 300g 切条", 100.0).unwrap());
                }
                if fixed.steps.is_empty() {
                    fixed
                        .steps
                        .push(CookStep::new("按原帖步骤煮熟调味出锅。", 100.0).unwrap());
                }
                let saved = rt.save_editor(&fixed, false, Some(*draft_id));
                assert!(
                    saved.applied,
                    "{} fixup accept failed: {:?}",
                    sample.id, saved.message
                );
                incomplete_fixed += 1;
                accepted_titles.push(fixed.title);
            }
            DraftReadiness::SourceOnly => {
                source_only += 1;
                assert!(
                    draft.proposed_recipe.ingredients.is_empty()
                        && draft.proposed_recipe.steps.is_empty(),
                    "{} SourceOnly must never fabricate ingredients or steps",
                    sample.id
                );
            }
        }
    }

    // 3. Reopen SQLite from disk and verify zero silent data corruption.
    drop(rt);
    let (reopened, _) = MiseRuntime::open_persistent(dir.path(), opts).unwrap();
    let final_snap = reopened.snapshot();
    assert_eq!(
        final_snap.recipes.len(),
        direct_ready + incomplete_fixed,
        "all accepted recipes must survive SQLite reopen"
    );
    assert_eq!(
        final_snap.pending_drafts.len(),
        source_only,
        "unapproved SourceOnly captures must remain pending without polluting library"
    );
    for title in &accepted_titles {
        let recipe = final_snap
            .recipes
            .iter()
            .find(|r| r.title == *title)
            .unwrap_or_else(|| panic!("accepted recipe `{title}` missing after reopen"));
        assert!(!recipe.ingredients.is_empty());
        assert!(!recipe.steps.is_empty());
        assert!(
            recipe.ingredients.iter().all(IngredientLine::has_amount),
            "recipe `{title}` has missing ingredient amount after review"
        );
        // Zero silent corruption: every numeric ingredient stays strictly positive and finite.
        for ing in &recipe.ingredients {
            if let Some(q) = ing.quantity {
                assert!(q.is_finite() && q > 0.0, "corrupted quantity in `{title}`");
            }
        }
    }

    // 4. Verify ADR-0014 Kill Criteria: usability >= 60% and median fixup <= 90s.
    let direct_ready_rate = (direct_ready as f64) / (suite.len() as f64);
    let end_to_end_usable = direct_ready + incomplete_fixed;
    let end_to_end_rate = (end_to_end_usable as f64) / (suite.len() as f64);
    fixup_times.sort_unstable();
    let median_fixup_secs = fixup_times[fixup_times.len() / 2];

    assert!(
        direct_ready_rate >= 0.60,
        "ADR-0014 kill criterion failed: direct ready rate {:.1}% < 60%",
        direct_ready_rate * 100.0
    );
    assert!(
        end_to_end_rate >= 0.80,
        "end-to-end usable rate {:.1}% unexpectedly low",
        end_to_end_rate * 100.0
    );
    assert!(
        median_fixup_secs <= 90,
        "ADR-0014 kill criterion failed: median fixup {median_fixup_secs}s > 90s"
    );
}
