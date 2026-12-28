//! Business-layer internationalization infrastructure for Mise (ADR-0011).
//!
//! Deliberately depends on neither `mise-core`, `ironside-*`, nor any UI crate.
//! All translations live in compile-time embedded Project Fluent (`.ftl`) catalogs,
//! and runtime locale switching passes an explicit [`I18nContext`] without globals.

mod context;
mod format;
mod locale;
#[cfg(test)]
mod tests;

pub use context::{FluentArgs, FluentValue, I18nContext};
pub use format::{
    format_cook_duration_secs, format_date_short, format_decimal, format_integer,
    format_month_name, format_month_year, format_relative_minutes, format_weekday_narrow,
    format_weekday_short,
};
pub use locale::{
    AppLocale, LayoutDir, LocalePreference, META_DEVICE_LOCALE, negotiate_locale, resolve_locale,
};
