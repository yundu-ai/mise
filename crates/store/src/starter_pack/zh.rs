//! Simplified Chinese (`zh-CN`) copyright-original built-in `StarterPack` contents.

use mise_core::{
    Collection, CollectionId, CookStep, IngredientLine, MiseError, NutritionProfile, Recipe,
};

use super::{
    COL_BRAISE_ID, COL_BREAKFAST_ID, COL_WEEKNIGHT_ID, attach_starter_origin, fixed_collection,
};

pub(super) fn build_pack_contents(
    ts: i64,
) -> Result<(&'static str, Vec<Collection>, Vec<Recipe>), MiseError> {
    let col_weeknight = fixed_collection(COL_WEEKNIGHT_ID, "工作日快手", ts);
    let col_braise = fixed_collection(COL_BRAISE_ID, "周末慢炖", ts);
    let col_breakfast = fixed_collection(COL_BREAKFAST_ID, "元气早餐", ts);

    let r1 = ginger_scallion_noodles(col_weeknight.id, ts)?;
    let r2 = miso_roasted_salmon(col_weeknight.id, ts)?;
    let r3 = braised_radish_beef(col_braise.id, ts)?;
    let r4 = silky_steamed_egg(col_breakfast.id, ts)?;

    Ok((
        "原创双语预置菜谱包，展示份量缩放、并发计时、营养估算与合集管理。",
        vec![col_weeknight, col_braise, col_breakfast],
        vec![r1, r2, r3, r4],
    ))
}

fn ginger_scallion_noodles(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("姜葱捞面", 2.0, ts)?;
    r.subtitle = Some("15 分钟快手晚饭 · 热油激出姜葱焦香".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(480);
    r.cook_duration_secs = Some(720);
    r.total_duration_secs = Some(1_200);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 碗".into()),
        calories_kcal: Some(460.0),
        protein_g: Some(12.5),
        fat_g: Some(16.0),
        carbohydrate_g: Some(66.0),
        sodium_mg: Some(780.0),
    });
    r.ingredients = vec![
        IngredientLine::new("鲜碱面", 100.0)?
            .with_group("主料")
            .with_amount(240.0, "g")?,
        IngredientLine::new("香葱", 200.0)?
            .with_group("葱油")
            .with_amount(60.0, "g")?
            .with_note("切 4 厘米段"),
        IngredientLine::new("生抽", 300.0)?
            .with_group("酱汁")
            .with_amount(2.0, "勺")?,
        IngredientLine::new("熟白芝麻", 400.0)?
            .with_group("点缀")
            .with_note("少许"),
    ];
    r.steps = vec![
        CookStep::new("冷油下葱段与姜丝，小火慢炸至焦黄酥香，滤出葱油。", 100.0)?
            .with_duration_secs(480)?,
        CookStep::new("碱面沸水煮至弹牙，沥干后立即拌入生抽与热葱油。", 200.0)?
            .with_duration_secs(240)?,
    ];
    attach_starter_origin(&mut r, "starter/ginger-scallion-noodles");
    Ok(r)
}

fn miso_roasted_salmon(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("味噌烤三文鱼", 2.0, ts)?;
    r.subtitle = Some("免看火空气炸锅/烤箱主菜 · 焦香嫩滑".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(600);
    r.cook_duration_secs = Some(720);
    r.total_duration_secs = Some(1_320);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 块".into()),
        calories_kcal: Some(410.0),
        protein_g: Some(36.0),
        fat_g: Some(23.0),
        carbohydrate_g: Some(12.0),
        sodium_mg: Some(690.0),
    });
    r.ingredients = vec![
        IngredientLine::new("三文鱼排", 100.0)?
            .with_group("主料")
            .with_amount(320.0, "g")?
            .with_note("带皮擦干"),
        IngredientLine::new("白味噌", 200.0)?
            .with_group("酱汁")
            .with_amount(30.0, "g")?,
        IngredientLine::new("味淋", 300.0)?
            .with_group("酱汁")
            .with_amount(15.0, "ml")?,
        IngredientLine::new("柑橘皮屑", 400.0)?
            .with_group("点缀")
            .with_note("适量"),
    ];
    r.steps = vec![
        CookStep::new("白味噌与味淋调匀成顺滑酱汁，均匀刷在鱼肉表面。", 100.0)?,
        CookStep::new("210℃ 烤至表面微焦、内里刚好嫩熟，出炉点缀皮屑。", 200.0)?
            .with_duration_secs(720)?,
    ];
    attach_starter_origin(&mut r, "starter/miso-citrus-salmon");
    Ok(r)
}

fn braised_radish_beef(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("清炖白萝卜牛腩", 4.0, ts)?;
    r.subtitle = Some("周末一锅炖全家 · 汤清肉烂萝卜回甜".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(900);
    r.cook_duration_secs = Some(4_500);
    r.total_duration_secs = Some(5_400);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 碗".into()),
        calories_kcal: Some(390.0),
        protein_g: Some(34.0),
        fat_g: Some(18.0),
        carbohydrate_g: Some(21.0),
        sodium_mg: Some(640.0),
    });
    r.ingredients = vec![
        IngredientLine::new("牛腩", 100.0)?
            .with_group("炖锅")
            .with_amount(700.0, "g")?
            .with_note("切 4 厘米块"),
        IngredientLine::new("白萝卜", 200.0)?
            .with_group("炖锅")
            .with_amount(450.0, "g")?
            .with_note("去皮切滚刀块"),
        IngredientLine::new("生姜", 300.0)?
            .with_group("香料")
            .with_amount(25.0, "g")?,
        IngredientLine::new("白胡椒粉", 400.0)?
            .with_group("调味")
            .with_note("现磨少许"),
    ];
    r.steps = vec![
        CookStep::new("牛腩冷水下锅焯水，撇净浮沫后捞出温水冲净。", 100.0)?
            .with_duration_secs(600)?,
        CookStep::new("牛腩与姜片加热水，小火慢炖至筷子可轻松穿透。", 200.0)?
            .with_duration_secs(2_700)?,
        CookStep::new("加入白萝卜块继续炖至透亮入味，撒白胡椒粉出锅。", 300.0)?
            .with_duration_secs(1_200)?,
    ];
    attach_starter_origin(&mut r, "starter/braised-beef-daikon");
    Ok(r)
}

fn silky_steamed_egg(col: CollectionId, ts: i64) -> Result<Recipe, MiseError> {
    let mut r = Recipe::new("嫩滑蒸水蛋", 2.0, ts)?;
    r.subtitle = Some("镜面无气孔 · 孩子和大人都爱的快手嫩蛋".into());
    r.collection_ids = vec![col];
    r.prep_duration_secs = Some(300);
    r.cook_duration_secs = Some(600);
    r.total_duration_secs = Some(900);
    r.nutrition = Some(NutritionProfile {
        serving_size: Some("1 盅".into()),
        calories_kcal: Some(155.0),
        protein_g: Some(11.0),
        fat_g: Some(11.5),
        carbohydrate_g: Some(2.0),
        sodium_mg: Some(420.0),
    });
    r.ingredients = vec![
        IngredientLine::new("鸡蛋", 100.0)?
            .with_group("蛋液")
            .with_amount(3.0, "个")?,
        IngredientLine::new("温水", 200.0)?
            .with_group("蛋液")
            .with_amount(240.0, "ml")?
            .with_note("约蛋液 1.5 倍"),
        IngredientLine::new("香油", 300.0)?
            .with_group("点缀")
            .with_note("几滴"),
    ];
    r.steps = vec![
        CookStep::new("鸡蛋与温水、少许盐打匀，过筛撇泡后倒扣一只浅盘。", 100.0)?,
        CookStep::new("水开转中小火蒸至表面微颤凝固，淋几滴香油即可。", 200.0)?
            .with_duration_secs(600)?,
    ];
    attach_starter_origin(&mut r, "starter/silky-steamed-egg");
    Ok(r)
}
