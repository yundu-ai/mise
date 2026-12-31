use mise_core::{
    Collection, CookSession, CookStep, CookingTimer, IngredientLine, Recipe, RecipeDraft,
    RecipeOrigin,
};

use super::DemoTuple;

pub(super) fn build_fixtures() -> DemoTuple {
    let col_quick = Collection::new("快手晚餐", 1_000).expect("collection");
    let col_soup = Collection::new("暖胃炖煮", 1_000).expect("collection");
    let col_seafood = Collection::new("低脂海鲜", 1_000).expect("collection");

    let mut noodles = Recipe::new("姜葱捞面", 2.0, 1_000).expect("recipe");
    noodles.subtitle = Some("小火熬香葱油，12 分钟端上桌的深夜暖胃面".into());
    noodles.collection_ids = vec![col_quick.id];
    noodles.total_duration_secs = Some(720);
    let wheat = IngredientLine::new("手擀细面", 1024.0)
        .unwrap()
        .with_group("主料")
        .with_amount(240.0, "g")
        .unwrap()
        .with_note("劲道不糊汤");
    let wheat_id = wheat.id;
    let scallion = IngredientLine::new("小葱段", 2048.0)
        .unwrap()
        .with_group("葱油")
        .with_amount(60.0, "g")
        .unwrap();
    let scallion_id = scallion.id;
    let sauce = IngredientLine::new("生抽老抽混合汁", 3072.0)
        .unwrap()
        .with_group("调味")
        .with_amount(30.0, "ml")
        .unwrap();
    let sauce_id = sauce.id;
    let ginger = IngredientLine::new("嫩姜丝", 4096.0)
        .unwrap()
        .with_group("葱油")
        .with_note("少许提香");
    let ginger_id = ginger.id;
    noodles.ingredients = vec![wheat, scallion, sauce, ginger];
    noodles.steps = vec![
        CookStep::new(
            "冷锅入花生油，小火慢炸小葱段与姜丝 5 分钟至微焦发香",
            1024.0,
        )
        .unwrap()
        .with_ingredients(vec![scallion_id, ginger_id])
        .with_duration_secs(300)
        .unwrap(),
        CookStep::new("淋入生抽老抽混合汁微沸 30 秒关火，葱油酱即成", 2048.0)
            .unwrap()
            .with_ingredients(vec![sauce_id])
            .with_duration_secs(30)
            .unwrap(),
        CookStep::new("沸水下细面煮 3 分钟捞出沥干，趁热拌匀葱油开吃", 3072.0)
            .unwrap()
            .with_ingredients(vec![wheat_id])
            .with_duration_secs(180)
            .unwrap(),
    ];

    let mut salmon = Recipe::new("味噌烤三文鱼", 2.0, 1_100).expect("recipe");
    salmon.subtitle = Some("白味噌与味醂焦糖化上色，外焦里嫩的快手硬菜".into());
    salmon.collection_ids = vec![col_quick.id, col_seafood.id];
    salmon.total_duration_secs = Some(1_080);
    salmon.ingredients = vec![
        IngredientLine::new("三文鱼柳", 1024.0)
            .unwrap()
            .with_group("主料")
            .with_amount(320.0, "g")
            .unwrap(),
        IngredientLine::new("白味噌", 2048.0)
            .unwrap()
            .with_group("腌料")
            .with_amount(30.0, "g")
            .unwrap(),
        IngredientLine::new("味醂", 3072.0)
            .unwrap()
            .with_group("腌料")
            .with_amount(20.0, "ml")
            .unwrap(),
    ];
    salmon.steps = vec![
        CookStep::new("白味噌与味醂调匀均匀涂抹鱼身，冷藏腌制 15 分钟", 1024.0)
            .unwrap()
            .with_duration_secs(900)
            .unwrap(),
        CookStep::new("200°C 预热烤箱，中层烘烤 14 分钟至表层焦糖微冒泡", 2048.0)
            .unwrap()
            .with_duration_secs(840)
            .unwrap(),
    ];

    let mut beef = Recipe::new("清炖白萝卜牛腩", 4.0, 1_150).expect("recipe");
    beef.subtitle = Some("牛腩慢炖至软烂，萝卜吸满清甜肉汤".into());
    beef.collection_ids = vec![col_soup.id];
    beef.total_duration_secs = Some(4_500);
    beef.ingredients = vec![
        IngredientLine::new("牛腩块", 1024.0)
            .unwrap()
            .with_group("主料")
            .with_amount(600.0, "g")
            .unwrap(),
        IngredientLine::new("白萝卜", 2048.0)
            .unwrap()
            .with_group("配菜")
            .with_amount(400.0, "g")
            .unwrap()
            .with_note("滚刀切块"),
        IngredientLine::new("姜片与葱结", 3072.0)
            .unwrap()
            .with_group("去腥"),
    ];
    beef.steps = vec![
        CookStep::new("牛腩冷水下锅加姜片料酒焯出血沫后洗净沥干", 1024.0)
            .unwrap()
            .with_duration_secs(300)
            .unwrap(),
        CookStep::new("加热水小火慢炖 55 分钟，再下白萝卜续炖 15 分钟", 2048.0)
            .unwrap()
            .with_duration_secs(4_200)
            .unwrap(),
    ];

    let mut egg = Recipe::new("嫩滑蒸水蛋", 2.0, 1_180).expect("recipe");
    egg.subtitle = Some("温水过筛小火慢蒸，如布丁般镜面嫩滑".into());
    egg.collection_ids = vec![col_quick.id];
    egg.total_duration_secs = Some(600);
    egg.ingredients = vec![
        IngredientLine::new("可生食鸡蛋", 1024.0)
            .unwrap()
            .with_group("主料")
            .with_amount(3.0, "个")
            .unwrap(),
        IngredientLine::new("温水", 2048.0)
            .unwrap()
            .with_group("蛋液")
            .with_amount(220.0, "ml")
            .unwrap(),
        IngredientLine::new("蒸鱼豉油", 3072.0)
            .unwrap()
            .with_group("淋汁")
            .with_amount(10.0, "ml")
            .unwrap(),
    ];
    egg.steps = vec![
        CookStep::new("鸡蛋打散兑温水过筛撇去浮沫，覆保鲜膜扎小孔", 1024.0).unwrap(),
        CookStep::new("水开上锅中小火蒸 9 分钟，关火焖 2 分钟淋豉油", 2048.0)
            .unwrap()
            .with_duration_secs(540)
            .unwrap(),
    ];

    let session = CookSession::start(&noodles, 2.0, 1_200).expect("session");
    let timer = CookingTimer::start(
        "小火熬葱油",
        300,
        Some(session.id),
        Some(noodles.steps[0].id),
        1_200,
    )
    .expect("timer");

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

    (
        vec![col_quick, col_soup, col_seafood],
        vec![noodles, salmon, beef, egg],
        session,
        timer,
        draft,
        "小葱擦干水分再下锅熬，葱油清亮不发苦。",
    )
}
