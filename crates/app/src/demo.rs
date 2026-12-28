//! Rich bilingual sample data for launching Mise on desktop (macOS) and mobile (iOS).

use mise_core::{
    CookSession, CookStep, CookingTimer, IngredientLine, Recipe, RecipeDraft, RecipeOrigin,
};

use crate::state::{EditRecipeForm, MiseScreen, MiseUiState};
use crate::theme::ThemeAppearance;

pub(crate) fn build_demo_state() -> MiseUiState {
    let mut mapo = Recipe::new("川味麻婆豆腐 · Mapo Tofu", 2.0, 1_000).expect("recipe");
    mapo.subtitle = Some("麻辣鲜香、豆腐嫩滑不碎的家常经典".into());
    let tofu = IngredientLine::new("嫩豆腐", 1024.0)
        .unwrap()
        .with_group("主料")
        .with_amount(350.0, "g")
        .unwrap()
        .with_note("切 2cm 小块");
    let beef = IngredientLine::new("牛肉末", 2048.0)
        .unwrap()
        .with_group("主料")
        .with_amount(100.0, "g")
        .unwrap();
    let pepper = IngredientLine::new("汉源花椒粉", 3072.0)
        .unwrap()
        .with_group("调味")
        .with_note("少许，出锅前撒");
    let tofu_id = tofu.id;
    mapo.ingredients = vec![tofu, beef, pepper];
    mapo.steps = vec![
        CookStep::new("嫩豆腐入微沸淡盐水焯烫 2 分钟去除豆腥味并定型", 1024.0)
            .unwrap()
            .with_ingredients(vec![tofu_id])
            .with_duration_secs(120)
            .unwrap(),
        CookStep::new("小火煸香牛肉末与郫县豆瓣酱至红油透亮", 2048.0).unwrap(),
        CookStep::new("加高汤微沸焖煮 4 分钟，分三次勾薄芡出锅", 3072.0)
            .unwrap()
            .with_duration_secs(240)
            .unwrap(),
    ];

    let mut basque = Recipe::new("宇治抹茶巴斯克 · Matcha Basque", 6.0, 1_100).expect("recipe");
    basque.subtitle = Some("焦香表皮与流心芝士的深夜甜点".into());
    basque.ingredients = vec![
        IngredientLine::new("奶油奶酪", 1024.0)
            .unwrap()
            .with_group("面糊")
            .with_amount(450.0, "g")
            .unwrap(),
        IngredientLine::new("淡奶油", 2048.0)
            .unwrap()
            .with_group("面糊")
            .with_amount(220.0, "ml")
            .unwrap(),
        IngredientLine::new("宇治抹茶粉", 3072.0)
            .unwrap()
            .with_group("风味")
            .with_amount(14.0, "g")
            .unwrap()
            .with_note("过筛"),
    ];
    basque.steps = vec![
        CookStep::new("220°C 预热烤箱，中层烘烤 24 分钟至表面焦糖色", 1024.0)
            .unwrap()
            .with_duration_secs(1440)
            .unwrap(),
    ];

    let mut beef = Recipe::new("番茄慢炖牛腩 · Tomato Braised Beef", 4.0, 1_150).expect("recipe");
    beef.subtitle = Some("酸甜浓郁、慢火酥烂的冬日暖锅".into());
    beef.ingredients = vec![
        IngredientLine::new("牛腩块", 1024.0)
            .unwrap()
            .with_group("主料")
            .with_amount(600.0, "g")
            .unwrap(),
        IngredientLine::new("熟透番茄", 2048.0)
            .unwrap()
            .with_group("主料")
            .with_amount(400.0, "g")
            .unwrap()
            .with_note("去皮切丁"),
        IngredientLine::new("番茄膏", 3072.0)
            .unwrap()
            .with_group("调味")
            .with_amount(30.0, "g")
            .unwrap(),
    ];
    beef.steps = vec![
        CookStep::new("牛腩冷水下锅加姜片料酒焯出血沫后洗净沥干", 1024.0)
            .unwrap()
            .with_duration_secs(300)
            .unwrap(),
        CookStep::new("番茄丁炒出红油后下牛腩翻炒，加热水小火慢炖 70 分钟", 2048.0)
            .unwrap()
            .with_duration_secs(4200)
            .unwrap(),
    ];

    let mut oyakodon = Recipe::new("日式亲子丼 · Oyakodon", 2.0, 1_180).expect("recipe");
    oyakodon.subtitle = Some("滑嫩蛋液包裹柴鱼高汤与炭香鸡腿".into());
    oyakodon.ingredients = vec![
        IngredientLine::new("去骨鸡腿肉", 1024.0)
            .unwrap()
            .with_group("主料")
            .with_amount(260.0, "g")
            .unwrap(),
        IngredientLine::new("可生食鸡蛋", 2048.0)
            .unwrap()
            .with_group("主料")
            .with_amount(3.0, "个")
            .unwrap(),
        IngredientLine::new("昆布柴鱼高汤", 3072.0)
            .unwrap()
            .with_group("汤汁")
            .with_amount(150.0, "ml")
            .unwrap(),
    ];
    oyakodon.steps = vec![
        CookStep::new("洋葱丝与高汤味淋煮软，下鸡腿肉中火煮 4 分钟", 1024.0)
            .unwrap()
            .with_duration_secs(240)
            .unwrap(),
        CookStep::new("分两次淋入蛋液，盖盖焖 30 秒至半凝固滑落米饭", 2048.0)
            .unwrap()
            .with_duration_secs(30)
            .unwrap(),
    ];

    let session = CookSession::start(&mapo, 2.0, 1_200).expect("session");
    let timer =
        CookingTimer::start("焯烫嫩豆腐", 120, Some(session.id), None, 1_200).expect("timer");

    let mut ai_recipe = Recipe::new("味噌黄油烤三文鱼 (AI 提议)", 2.0, 1_300).expect("ai recipe");
    ai_recipe.subtitle = Some("根据冰箱剩余白味噌与三文鱼生成".into());
    ai_recipe.origin = RecipeOrigin::AiGenerated {
        provider: "Apple FoundationModels".into(),
    };
    let draft = RecipeDraft::new(
        None,
        ai_recipe,
        "Mise AI Chef",
        "等待确认后写入私房库，绝不静默覆盖",
        1_300,
    );

    let selected_id = mapo.id;
    let base_servings = mapo.base_servings;
    let edit_form = EditRecipeForm {
        title: mapo.title.clone(),
        servings: base_servings,
        notes: "豆腐先焯淡盐水不易碎，最后淋一勺花椒油增香。".into(),
        visibility: mapo.visibility,
        keep_awake: true,
    };

    let (demo_kernel, demo_plugins) = crate::persistence::open_demo_plugin_runtime();
    let mut state = MiseUiState {
        screen: MiseScreen::Library,
        appearance: ThemeAppearance::Light,
        viewport_width: 1040.0,
        kitchen_profile: mise_core::KitchenProfile {
            onboarding_completed: true,
            ..mise_core::KitchenProfile::default()
        },
        recipes: vec![mapo, basque, beef, oyakodon],
        selected_recipe_id: Some(selected_id),
        active_sessions: vec![session],
        tray_timers: vec![timer],
        pending_drafts: vec![draft],
        edit_form,
        detail_servings: base_servings,
        logged_days: vec![
            (2026, 12, 3),
            (2026, 12, 6),
            (2026, 12, 9),
            (2026, 12, 12),
            (2026, 12, 15),
            (2026, 12, 19),
            (2026, 12, 22),
            (2026, 12, 25),
            (2026, 12, 26),
        ],
        kernel: Some(crate::persistence::KernelRef(demo_kernel)),
        plugin_host: Some(crate::persistence::PluginHostRef(demo_plugins.clone())),
        ..MiseUiState::default()
    };
    crate::persistence::sync_plugin_slots_from_host(&demo_plugins, &mut state);
    state
}
