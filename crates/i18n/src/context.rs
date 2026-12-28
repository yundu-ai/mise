//! Immutable, explicit [`I18nContext`] wrapping a concurrent Project Fluent bundle.

use std::sync::Arc;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
pub use fluent_bundle::{FluentArgs, FluentValue};

use crate::locale::{AppLocale, LayoutDir, negotiate_locale};

const ZH_CN_SOURCES: &[(&str, &str)] = &[
    ("common.ftl", include_str!("../locales/zh-CN/common.ftl")),
    ("domain.ftl", include_str!("../locales/zh-CN/domain.ftl")),
    ("ui.ftl", include_str!("../locales/zh-CN/ui.ftl")),
    ("views.ftl", include_str!("../locales/zh-CN/views.ftl")),
    ("plugins.ftl", include_str!("../locales/zh-CN/plugins.ftl")),
];

const EN_US_SOURCES: &[(&str, &str)] = &[
    ("common.ftl", include_str!("../locales/en-US/common.ftl")),
    ("domain.ftl", include_str!("../locales/en-US/domain.ftl")),
    ("ui.ftl", include_str!("../locales/en-US/ui.ftl")),
    ("views.ftl", include_str!("../locales/en-US/views.ftl")),
    ("plugins.ftl", include_str!("../locales/en-US/plugins.ftl")),
];

/// Returns raw embedded `(filename, source)` FTL pairs for a supported locale.
pub(crate) fn embedded_sources(locale: AppLocale) -> &'static [(&'static str, &'static str)] {
    match locale {
        AppLocale::ZhCn => ZH_CN_SOURCES,
        AppLocale::EnUs => EN_US_SOURCES,
    }
}

/// Thread-safe, cloneable translation context passed explicitly into views and formatters.
///
/// Contains no global state or `thread_local!`. Cloning only increments an `Arc` refcount.
#[derive(Clone)]
pub struct I18nContext {
    locale: AppLocale,
    layout_dir: LayoutDir,
    bundle: Arc<FluentBundle<FluentResource>>,
    fallback: Option<Arc<FluentBundle<FluentResource>>>,
}

impl std::fmt::Debug for I18nContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("I18nContext")
            .field("locale", &self.locale)
            .field("layout_dir", &self.layout_dir)
            .finish()
    }
}

impl PartialEq for I18nContext {
    fn eq(&self, other: &Self) -> bool {
        self.locale == other.locale && self.layout_dir == other.layout_dir
    }
}

impl Eq for I18nContext {}

impl Default for I18nContext {
    fn default() -> Self {
        Self::new(AppLocale::EnUs)
    }
}

impl I18nContext {
    /// Builds a context for the given supported locale using compile-time embedded `.ftl` files.
    pub fn new(locale: AppLocale) -> Self {
        let bundle = Arc::new(build_bundle(locale));
        let fallback = if locale != AppLocale::EnUs {
            Some(Arc::new(build_bundle(AppLocale::EnUs)))
        } else {
            None
        };
        Self {
            locale,
            layout_dir: locale.layout_dir(),
            bundle,
            fallback,
        }
    }

    /// Builds a context by negotiating from OS preferred BCP-47 tags.
    pub fn from_preferred<S: AsRef<str>>(preferred: &[S]) -> Self {
        Self::new(negotiate_locale(preferred))
    }

    pub const fn locale(&self) -> AppLocale {
        self.locale
    }

    pub const fn locale_tag(&self) -> &'static str {
        self.locale.tag()
    }

    pub const fn layout_dir(&self) -> LayoutDir {
        self.layout_dir
    }

    pub const fn is_zh(&self) -> bool {
        self.locale.is_zh()
    }

    /// Formats a message with no arguments; falls back to `en-US`, then returns the key itself.
    pub fn t(&self, key: &str) -> String {
        self.format_internal(key, None)
            .unwrap_or_else(|| key.to_string())
    }

    /// Formats a message with Fluent arguments; falls back to `en-US`, then returns the key itself.
    pub fn t_args(&self, key: &str, args: &FluentArgs<'_>) -> String {
        self.format_internal(key, Some(args))
            .unwrap_or_else(|| key.to_string())
    }

    /// Convenience helper for pluralized or count-interpolated messages expecting `$count`.
    pub fn t_count(&self, key: &str, count: i64) -> String {
        let mut args = FluentArgs::new();
        args.set("count", count);
        self.t_args(key, &args)
    }

    /// Convenience helper for messages with a single named string argument.
    pub fn t_one(&self, key: &str, arg_name: &str, value: &str) -> String {
        let mut args = FluentArgs::new();
        args.set(arg_name, value);
        self.t_args(key, &args)
    }

    /// Returns `Some(formatted)` if the key exists in the active bundle or fallback bundle.
    pub fn t_opt(&self, key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
        self.format_internal(key, args)
    }

    fn format_internal(&self, key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
        if let Some(text) = format_from_bundle(&self.bundle, key, args) {
            return Some(text);
        }
        if let Some(fallback) = &self.fallback {
            if let Some(text) = format_from_bundle(fallback, key, args) {
                return Some(text);
            }
        }
        None
    }
}

fn build_bundle(locale: AppLocale) -> FluentBundle<FluentResource> {
    let mut bundle = FluentBundle::new_concurrent(vec![locale.langid()]);
    // Avoid invisible FSI/PDI bidi isolate glyphs in LTR GPU text, notifications, and plain-text exports.
    bundle.set_use_isolating(locale.layout_dir().is_rtl());
    for (filename, source) in embedded_sources(locale) {
        let resource = FluentResource::try_new((*source).to_string())
            .unwrap_or_else(|(_, errs)| panic!("invalid FTL {locale}/{filename}: {errs:?}"));
        bundle
            .add_resource(resource)
            .unwrap_or_else(|errs| panic!("duplicate FTL key in {locale}/{filename}: {errs:?}"));
    }
    bundle
}

fn format_from_bundle(
    bundle: &FluentBundle<FluentResource>,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let msg = bundle.get_message(key)?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let value = bundle.format_pattern(pattern, args, &mut errors);
    Some(value.into_owned())
}
