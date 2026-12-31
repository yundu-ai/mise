//! Section detection, noise filtering, servings, and step-duration heuristics for `RecipeInbox`.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Auto,
    Ingredients,
    Steps,
    Tips,
}

pub(super) fn detect_section(line: &str) -> Option<(Section, Option<String>, Option<&str>)> {
    let trimmed = line.trim().trim_start_matches('#').trim();
    let (head_raw, inline) = split_header_colon(trimmed);
    let head = clean_header_token(head_raw);
    let lower = head.to_ascii_lowercase();

    let ing_groups = [
        ("主料", Some("主料")),
        ("辅料", Some("辅料")),
        ("配料", Some("配料")),
        ("调料", Some("调料")),
        ("调味料", Some("调味料")),
        ("酱汁", Some("酱汁")),
        ("料汁", Some("料汁")),
        ("食材", None),
        ("用料", None),
        ("原料", None),
        ("材料", None),
        ("准备食材", None),
        ("所需食材", None),
        ("食材清单", None),
        ("ingredients", None),
        ("what you need", None),
        ("for the sauce", Some("Sauce")),
        ("for the marinade", Some("Marinade")),
    ];
    for (kw, group) in ing_groups {
        if lower == kw {
            return Some((Section::Ingredients, group.map(str::to_string), inline));
        }
    }

    let step_headers = [
        "步骤",
        "做法",
        "制作步骤",
        "制作方法",
        "烹饪步骤",
        "操作步骤",
        "教程",
        "方法",
        "instructions",
        "directions",
        "steps",
        "method",
        "preparation",
        "how to make",
    ];
    if step_headers.contains(&lower.as_str()) {
        return Some((Section::Steps, None, inline));
    }

    let tip_headers = [
        "小贴士",
        "小技巧",
        "提示",
        "备注",
        "tips",
        "notes",
        "chef's note",
    ];
    if tip_headers.contains(&lower.as_str()) {
        return Some((Section::Tips, None, inline));
    }

    None
}

fn split_header_colon(s: &str) -> (&str, Option<&str>) {
    for sep in ['：', ':'] {
        if let Some((a, b)) = s.split_once(sep) {
            let bt = b.trim();
            return (a.trim(), (!bt.is_empty()).then_some(bt));
        }
    }
    (s, None)
}

fn clean_header_token(s: &str) -> String {
    s.trim()
        .trim_matches(|c: char| {
            matches!(
                c,
                '#' | '*' | '-' | '•' | '·' | '[' | ']' | '【' | '】' | ':' | '：'
            ) || is_decorative_symbol(c)
        })
        .trim()
        .to_string()
}

pub(super) fn clean_title(s: &str) -> String {
    let mut t = s
        .trim()
        .trim_start_matches(|c: char| {
            matches!(c, '#' | '*' | '•' | '·' | ' ') || is_decorative_symbol(c)
        })
        .trim();
    for prefix in ["菜名：", "菜名:", "标题：", "标题:", "Recipe:", "Title:"] {
        if let Some(rest) = t.strip_prefix(prefix) {
            t = rest.trim();
        }
    }
    if t.is_empty() {
        s.trim().to_string()
    } else {
        t.to_string()
    }
}

fn is_decorative_symbol(c: char) -> bool {
    let code = c as u32;
    (0x2600..=0x27BF).contains(&code) || (0x1F300..=0x1FAFF).contains(&code)
}

pub(super) fn is_noise_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    if line
        .split_whitespace()
        .all(|tok| tok.starts_with('#') || tok.starts_with('＃'))
    {
        return !line.starts_with("# ") && !line.starts_with("## ");
    }
    let boilerplate = [
        "jump to recipe",
        "print recipe",
        "copy link",
        "save recipe",
        "点赞收藏",
        "关注我",
        "小红书号",
        "阅读原文",
        "点击链接",
    ];
    if boilerplate.iter().any(|kw| lower.contains(kw)) {
        return true;
    }
    let page = lower.trim_matches(['-', ' ']);
    if let Some(rest) = page.strip_prefix("p.") {
        return !rest.trim().is_empty() && rest.trim().bytes().all(|b| b.is_ascii_digit());
    }
    false
}

pub(super) fn extract_pure_servings_line(line: &str) -> Option<f64> {
    let lower = line.to_ascii_lowercase();
    let is_meta = lower.starts_with("servings")
        || lower.starts_with("serves")
        || lower.starts_with("yield")
        || line.starts_with("份量")
        || line.starts_with("分量")
        || (line.chars().count() <= 8 && (line.ends_with("人份") || line.ends_with("人食")));
    is_meta.then(|| extract_inline_servings(line)).flatten()
}

pub(super) fn extract_inline_servings(line: &str) -> Option<f64> {
    for marker in ["人份", "人食", "份量：", "份量:", "分量：", "分量:"] {
        if let Some(pos) = line.find(marker) {
            let candidate = if marker.ends_with(['：', ':']) {
                &line[pos + marker.len()..]
            } else {
                &line[..pos]
            };
            if let Some(n) = pick_number(candidate, !marker.ends_with(['：', ':'])) {
                return Some(n);
            }
        }
    }
    let lower = line.to_ascii_lowercase();
    for marker in ["servings:", "servings ", "serves ", "yield:"] {
        if let Some(pos) = lower.find(marker)
            && let Some(n) = pick_number(&line[pos + marker.len()..], false)
        {
            return Some(n);
        }
    }
    None
}

fn pick_number(s: &str, from_end: bool) -> Option<f64> {
    let nums: Vec<f64> = s
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter(|tok| !tok.is_empty())
        .filter_map(|tok| tok.parse::<f64>().ok())
        .filter(|n| n.is_finite() && *n > 0.0 && *n <= 50.0)
        .collect();
    if from_end {
        nums.last().copied()
    } else {
        nums.first().copied()
    }
}

pub(super) fn strip_explicit_step_marker(line: &str) -> Option<&str> {
    if let Some(first) = line.chars().next()
        && ('①'..='⑩').contains(&first)
    {
        return Some(line[first.len_utf8()..].trim_start_matches([' ', '.', '、', ':', '：']));
    }
    if let Some(rest) = line.strip_prefix('第')
        && let Some(pos) = rest.find('步')
        && pos > 0
        && pos <= 6
    {
        return Some(rest[pos + '步'.len_utf8()..].trim_start_matches([' ', '.', '、', ':', '：']));
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("step ") {
        let after = &line[5..];
        let digits = after.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 {
            return Some(after[digits..].trim_start_matches([' ', '.', ':', '：', ')', '-']));
        }
    }
    None
}

pub(super) fn strip_step_prefix(line: &str) -> &str {
    if let Some(rest) = strip_explicit_step_marker(line) {
        return rest.trim();
    }
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && digits <= 2 {
        let after = &line[digits..];
        for sep in [". ", "、", ") ", "）"] {
            if let Some(rest) = after.strip_prefix(sep) {
                return rest.trim();
            }
        }
    }
    line.trim_start_matches(['-', '*', '•', '·', ' ']).trim()
}

pub(super) fn looks_like_step(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let has_temp_or_time = [
        "℃", "°c", "°f", "度烤", "分钟", "小时", "minutes", "minute", "mins", "seconds",
    ]
    .iter()
    .any(|k| lower.contains(k));
    if has_temp_or_time || line.ends_with(['。', '！', '!']) {
        return true;
    }
    let verbs = [
        "热锅",
        "起锅",
        "下锅",
        "翻炒",
        "爆香",
        "炒熟",
        "炒匀",
        "炒至",
        "小火",
        "大火",
        "中火",
        "沸水",
        "冷水",
        "水开",
        "煮至",
        "煮熟",
        "慢炖",
        "炖至",
        "蒸熟",
        "蒸至",
        "烤至",
        "煎至",
        "炸至",
        "拌匀",
        "拌入",
        "出锅",
        "倒入",
        "放入",
        "加入",
        "焖",
        "焯水",
        "腌制",
        "搅拌",
        "打散",
        "沥干",
        "淋上",
        "撒上",
        "关火",
        "转小火",
        "heat ",
        "preheat ",
        "boil ",
        "simmer ",
        "roast ",
        "bake ",
        "fry ",
        "stir",
        "whisk ",
        "drain ",
        "toss ",
        "serve ",
        "add ",
        "pour ",
        "mix ",
        "cook ",
        "steam ",
        "saute",
        "sauté",
        "combine ",
        "brush ",
        "place ",
        "transfer ",
        "bring to ",
    ];
    verbs.iter().any(|v| lower.contains(v))
}

pub(super) fn looks_like_prep_note(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    [
        "切块",
        "切片",
        "切丝",
        "切丁",
        "切段",
        "切末",
        "滚刀",
        "去皮",
        "擦干",
        "过筛",
        "minced",
        "diced",
        "sliced",
        "chopped",
        "divided",
        "patted dry",
        "skin-on",
    ]
    .iter()
    .any(|w| lower.contains(w))
}

pub(super) fn extract_step_duration_secs(text: &str) -> Option<u32> {
    let lower = text.to_ascii_lowercase();
    for (unit, mult) in [
        ("分钟", 60u32),
        ("小时", 3600u32),
        ("minutes", 60u32),
        ("minute", 60u32),
        ("mins", 60u32),
        ("hours", 3600u32),
        ("hour", 3600u32),
    ] {
        if let Some(pos) = lower.find(unit) {
            let before = text[..pos].trim_end();
            let digit_start = before.rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| {
                i + before[i..].chars().next().map_or(1, char::len_utf8)
            });
            if digit_start > 0 {
                let prev = before[..digit_start].trim_end();
                if prev.ends_with(['-', '~', '～', '到', '至']) {
                    return None;
                }
            }
            if let Ok(n) = before[digit_start..].parse::<u32>()
                && n > 0
                && n <= 600
            {
                return n.checked_mul(mult);
            }
        }
    }
    None
}
