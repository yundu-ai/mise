use std::collections::{BTreeMap, BTreeSet};

use fluent_bundle::FluentResource;
use fluent_syntax::ast;

use crate::context::embedded_sources;
use crate::{
    AppLocale, FluentArgs, I18nContext, LayoutDir, LocalePreference, format_cook_duration_secs,
    format_date_short, format_decimal, format_integer, format_month_name, format_month_year,
    format_relative_minutes, format_weekday_narrow, format_weekday_short, negotiate_locale,
    resolve_locale,
};

#[test]
fn embedded_ftl_catalogs_parse_and_have_exact_key_and_placeholder_parity() {
    let zh = collect_catalog_schema(AppLocale::ZhCn);
    let en = collect_catalog_schema(AppLocale::EnUs);

    let zh_keys: BTreeSet<&String> = zh.keys().collect();
    let en_keys: BTreeSet<&String> = en.keys().collect();
    assert_eq!(
        zh_keys,
        en_keys,
        "FTL key mismatch between zh-CN and en-US: only_zh={:?}, only_en={:?}",
        zh_keys.difference(&en_keys).collect::<Vec<_>>(),
        en_keys.difference(&zh_keys).collect::<Vec<_>>(),
    );

    for (key, zh_vars) in &zh {
        let en_vars = &en[key];
        assert_eq!(
            zh_vars, en_vars,
            "FTL placeholder mismatch for key `{key}`: zh-CN={zh_vars:?}, en-US={en_vars:?}"
        );
    }
}

#[test]
fn negotiation_handles_exact_regional_variants_and_fallback() {
    assert_eq!(negotiate_locale(&["zh-CN"]), AppLocale::ZhCn);
    assert_eq!(negotiate_locale(&["zh-Hans-SG"]), AppLocale::ZhCn);
    assert_eq!(negotiate_locale(&["zh-Hant-TW"]), AppLocale::ZhCn);
    assert_eq!(negotiate_locale(&["zh_CN.UTF-8"]), AppLocale::ZhCn);
    assert_eq!(negotiate_locale(&["en-US"]), AppLocale::EnUs);
    assert_eq!(negotiate_locale(&["en-GB", "fr-FR"]), AppLocale::EnUs);
    assert_eq!(negotiate_locale(&["fr-FR", "zh-CN"]), AppLocale::ZhCn);
    assert_eq!(negotiate_locale(&["de-DE", "ja-JP"]), AppLocale::EnUs);
    assert_eq!(negotiate_locale::<&str>(&[]), AppLocale::EnUs);
    assert_eq!(negotiate_locale(&["C", "POSIX"]), AppLocale::EnUs);
}

#[test]
fn preference_resolution_respects_manual_override_over_os_locales() {
    assert_eq!(
        resolve_locale(LocalePreference::Explicit(AppLocale::EnUs), &["zh-CN"]),
        AppLocale::EnUs
    );
    assert_eq!(
        resolve_locale(LocalePreference::Explicit(AppLocale::ZhCn), &["en-US"]),
        AppLocale::ZhCn
    );
    assert_eq!(
        resolve_locale(LocalePreference::System, &["zh-CN"]),
        AppLocale::ZhCn
    );
    assert_eq!(
        LocalePreference::from_meta_value("zh-CN"),
        LocalePreference::Explicit(AppLocale::ZhCn)
    );
    assert_eq!(
        LocalePreference::from_meta_value("en-US"),
        LocalePreference::Explicit(AppLocale::EnUs)
    );
    assert_eq!(
        LocalePreference::from_meta_value("system"),
        LocalePreference::System
    );
    assert_eq!(
        LocalePreference::from_meta_value("unknown-XX"),
        LocalePreference::System
    );
}

#[test]
fn layout_direction_marks_rtl_for_future_bcp47_tags() {
    assert_eq!(AppLocale::ZhCn.layout_dir(), LayoutDir::Ltr);
    assert_eq!(AppLocale::EnUs.layout_dir(), LayoutDir::Ltr);
    assert_eq!(LayoutDir::for_bcp47("ar-SA"), LayoutDir::Rtl);
    assert_eq!(LayoutDir::for_bcp47("he-IL"), LayoutDir::Rtl);
    assert_eq!(LayoutDir::for_bcp47("fa-IR"), LayoutDir::Rtl);
    assert_eq!(LayoutDir::for_bcp47("zh-CN"), LayoutDir::Ltr);
}

#[test]
fn context_formats_plurals_interpolation_and_missing_key_safely() {
    let en = I18nContext::new(AppLocale::EnUs);
    let zh = I18nContext::new(AppLocale::ZhCn);

    assert_eq!(en.t_count("recipe-count", 1), "1 recipe");
    assert_eq!(en.t_count("recipe-count", 3), "3 recipes");
    assert_eq!(zh.t_count("recipe-count", 3), "3 道菜谱");

    assert_eq!(en.t_count("servings-count", 1), "1 serving");
    assert_eq!(en.t_count("servings-count", 4), "4 servings");
    assert_eq!(zh.t_count("servings-count", 4), "4 人份");

    let mut args = FluentArgs::new();
    args.set("label", "Broth");
    assert_eq!(
        en.t_args("timer-notification-title", &args),
        "Timer done: Broth"
    );
    assert_eq!(en.t("non-existent-key"), "non-existent-key");
    assert_eq!(en.t_opt("non-existent-key", None), None);
}

#[test]
fn lightweight_formatters_produce_locale_appropriate_strings() {
    assert_eq!(format_integer(1234567, AppLocale::EnUs), "1,234,567");
    assert_eq!(format_integer(-42, AppLocale::ZhCn), "-42");
    assert_eq!(format_decimal(1234.50, 2, AppLocale::EnUs), "1,234.5");
    assert_eq!(format_decimal(2.00, 2, AppLocale::ZhCn), "2");
    assert_eq!(format_month_name(12, AppLocale::ZhCn), "12月");
    assert_eq!(format_month_name(12, AppLocale::EnUs), "December");
    assert_eq!(format_month_year(2026, 12, AppLocale::ZhCn), "2026年12月");
    assert_eq!(
        format_month_year(2026, 12, AppLocale::EnUs),
        "December 2026"
    );
    assert_eq!(format_date_short(12, 28, AppLocale::ZhCn), "12月28日");
    assert_eq!(format_date_short(12, 28, AppLocale::EnUs), "Dec 28");
    assert_eq!(format_weekday_narrow(0, AppLocale::ZhCn), "日");
    assert_eq!(format_weekday_narrow(0, AppLocale::EnUs), "Su");
    assert_eq!(format_weekday_short(1, AppLocale::ZhCn), "周一");
    assert_eq!(format_weekday_short(1, AppLocale::EnUs), "Mon");
    assert_eq!(format_cook_duration_secs(45, AppLocale::ZhCn), "45 秒");
    assert_eq!(format_cook_duration_secs(45, AppLocale::EnUs), "45s");
    assert_eq!(format_cook_duration_secs(1500, AppLocale::ZhCn), "25 分钟");
    assert_eq!(format_cook_duration_secs(1500, AppLocale::EnUs), "25 min");
    assert_eq!(
        format_cook_duration_secs(5400, AppLocale::EnUs),
        "1 hr 30 min"
    );
    assert_eq!(format_relative_minutes(0, AppLocale::EnUs), "Just now");
    assert_eq!(format_relative_minutes(-1, AppLocale::EnUs), "1 minute ago");
    assert_eq!(format_relative_minutes(5, AppLocale::ZhCn), "5 分钟后");
}

fn collect_catalog_schema(locale: AppLocale) -> BTreeMap<String, BTreeSet<String>> {
    let mut keys = BTreeMap::new();
    for (filename, source) in embedded_sources(locale) {
        let resource = FluentResource::try_new((*source).to_string())
            .unwrap_or_else(|(_, errs)| panic!("syntax error in {locale}/{filename}: {errs:?}"));
        for entry in resource.entries() {
            if let ast::Entry::Message(msg) = entry {
                let id = msg.id.name.to_string();
                let mut vars = BTreeSet::new();
                if let Some(pattern) = &msg.value {
                    collect_pattern_vars(pattern, &mut vars);
                }
                assert!(
                    keys.insert(id.clone(), vars).is_none(),
                    "duplicate FTL key `{id}` in {locale}/{filename}"
                );
            }
        }
    }
    keys
}

fn collect_pattern_vars(pattern: &ast::Pattern<&str>, vars: &mut BTreeSet<String>) {
    for elem in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = elem {
            collect_expr_vars(expression, vars);
        }
    }
}

fn collect_expr_vars(expr: &ast::Expression<&str>, vars: &mut BTreeSet<String>) {
    match expr {
        ast::Expression::Select { selector, variants } => {
            collect_inline_vars(selector, vars);
            for variant in variants {
                collect_pattern_vars(&variant.value, vars);
            }
        }
        ast::Expression::Inline(inline) => collect_inline_vars(inline, vars),
    }
}

fn collect_inline_vars(inline: &ast::InlineExpression<&str>, vars: &mut BTreeSet<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            vars.insert(id.name.to_string());
        }
        ast::InlineExpression::FunctionReference { arguments, .. }
        | ast::InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => {
            for arg in &arguments.positional {
                collect_inline_vars(arg, vars);
            }
            for named in &arguments.named {
                collect_inline_vars(&named.value, vars);
            }
        }
        ast::InlineExpression::Placeable { expression } => collect_expr_vars(expression, vars),
        _ => {}
    }
}
