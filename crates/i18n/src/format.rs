//! Lightweight localized number, date, weekday, month, and cooking duration formatters.
//!
//! Intentionally avoids pulling full ICU4X data blobs in Mise 1.0 (ADR-0011).
//! Callers pass `AppLocale` or `I18nContext` so ICU4X can be plugged in later behind the same API.

use crate::locale::AppLocale;

/// Formats an integer with locale-appropriate thousands separators.
pub fn format_integer(value: i64, locale: AppLocale) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let grouped = match locale {
        // Both zh-CN and en-US group decimal digits every 3 positions with ','.
        AppLocale::ZhCn | AppLocale::EnUs => group_thousands(&digits, ','),
    };
    if negative {
        format!("-{grouped}")
    } else {
        grouped
    }
}

/// Formats a decimal number with fixed fractional precision and trimmed trailing zeros when desired.
pub fn format_decimal(value: f64, decimals: usize, locale: AppLocale) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let formatted = format!("{value:.decimals$}");
    let Some((int_part, frac_part)) = formatted.split_once('.') else {
        return format_integer(value as i64, locale);
    };
    let negative = int_part.starts_with('-');
    let unsigned_int = int_part.strip_prefix('-').unwrap_or(int_part);
    let grouped = group_thousands(unsigned_int, ',');
    let trimmed_frac = frac_part.trim_end_matches('0');
    let sep = match locale {
        AppLocale::ZhCn | AppLocale::EnUs => '.',
    };
    let sign = if negative { "-" } else { "" };
    if trimmed_frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}{sep}{trimmed_frac}")
    }
}

/// Formats a calendar month (1–12) as a localized month name.
pub fn format_month_name(month: u32, locale: AppLocale) -> &'static str {
    match locale {
        AppLocale::ZhCn => match month {
            1 => "1月",
            2 => "2月",
            3 => "3月",
            4 => "4月",
            5 => "5月",
            6 => "6月",
            7 => "7月",
            8 => "8月",
            9 => "9月",
            10 => "10月",
            11 => "11月",
            12 => "12月",
            _ => "",
        },
        AppLocale::EnUs => match month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "",
        },
    }
}

/// Formats a month and year header (e.g. `"2026年12月"` / `"December 2026"`).
pub fn format_month_year(year: i32, month: u32, locale: AppLocale) -> String {
    match locale {
        AppLocale::ZhCn => format!("{year}年{month}月"),
        AppLocale::EnUs => format!("{} {year}", format_month_name(month, locale)),
    }
}

/// Formats a short calendar date (e.g. `"12月28日"` / `"Dec 28"`).
pub fn format_date_short(month: u32, day: u32, locale: AppLocale) -> String {
    match locale {
        AppLocale::ZhCn => format!("{month}月{day}日"),
        AppLocale::EnUs => {
            let abbr = match month {
                1 => "Jan",
                2 => "Feb",
                3 => "Mar",
                4 => "Apr",
                5 => "May",
                6 => "Jun",
                7 => "Jul",
                8 => "Aug",
                9 => "Sep",
                10 => "Oct",
                11 => "Nov",
                12 => "Dec",
                _ => "",
            };
            format!("{abbr} {day}")
        }
    }
}

/// Formats a weekday index (`0` = Sunday .. `6` = Saturday) as a narrow column label.
pub fn format_weekday_narrow(weekday_sun0: usize, locale: AppLocale) -> &'static str {
    match locale {
        AppLocale::ZhCn => match weekday_sun0 % 7 {
            0 => "日",
            1 => "一",
            2 => "二",
            3 => "三",
            4 => "四",
            5 => "五",
            _ => "六",
        },
        AppLocale::EnUs => match weekday_sun0 % 7 {
            0 => "Su",
            1 => "Mo",
            2 => "Tu",
            3 => "We",
            4 => "Th",
            5 => "Fr",
            _ => "Sa",
        },
    }
}

/// Formats a weekday index (`0` = Sunday .. `6` = Saturday) as a short label.
pub fn format_weekday_short(weekday_sun0: usize, locale: AppLocale) -> &'static str {
    match locale {
        AppLocale::ZhCn => match weekday_sun0 % 7 {
            0 => "周日",
            1 => "周一",
            2 => "周二",
            3 => "周三",
            4 => "周四",
            5 => "周五",
            _ => "周六",
        },
        AppLocale::EnUs => match weekday_sun0 % 7 {
            0 => "Sun",
            1 => "Mon",
            2 => "Tue",
            3 => "Wed",
            4 => "Thu",
            5 => "Fri",
            _ => "Sat",
        },
    }
}

/// Formats a cooking duration in seconds into a concise localized string.
pub fn format_cook_duration_secs(total_secs: u64, locale: AppLocale) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    if mins == 0 {
        return match locale {
            AppLocale::ZhCn => format!("{secs} 秒"),
            AppLocale::EnUs => format!("{secs}s"),
        };
    }
    let hours = mins / 60;
    let rem_mins = mins % 60;
    if hours > 0 {
        return match (locale, rem_mins) {
            (AppLocale::ZhCn, 0) => format!("{hours} 小时"),
            (AppLocale::ZhCn, m) => format!("{hours} 小时 {m} 分钟"),
            (AppLocale::EnUs, 0) => format!("{hours} hr"),
            (AppLocale::EnUs, m) => format!("{hours} hr {m} min"),
        };
    }
    match (locale, secs) {
        (AppLocale::ZhCn, 0) => format!("{mins} 分钟"),
        (AppLocale::ZhCn, s) => format!("{mins} 分 {s} 秒"),
        (AppLocale::EnUs, 0) => format!("{mins} min"),
        (AppLocale::EnUs, s) => format!("{mins}m {s}s"),
    }
}

/// Formats a relative offset in minutes (negative = past, zero = now, positive = future).
pub fn format_relative_minutes(delta_minutes: i64, locale: AppLocale) -> String {
    if delta_minutes == 0 {
        return match locale {
            AppLocale::ZhCn => "刚刚".into(),
            AppLocale::EnUs => "Just now".into(),
        };
    }
    let abs = delta_minutes.unsigned_abs();
    match (locale, delta_minutes > 0) {
        (AppLocale::ZhCn, true) => format!("{abs} 分钟后"),
        (AppLocale::ZhCn, false) => format!("{abs} 分钟前"),
        (AppLocale::EnUs, true) if abs == 1 => "in 1 minute".into(),
        (AppLocale::EnUs, true) => format!("in {abs} minutes"),
        (AppLocale::EnUs, false) if abs == 1 => "1 minute ago".into(),
        (AppLocale::EnUs, false) => format!("{abs} minutes ago"),
    }
}

fn group_thousands(digits: &str, sep: char) -> String {
    let len = digits.len();
    if len <= 3 {
        return digits.to_string();
    }
    let mut out = String::with_capacity(len + (len - 1) / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}
