//! BCP-47 locale identifiers, layout direction, preference parsing, and negotiation.

use std::fmt;

use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use unic_langid::LanguageIdentifier;

/// Persistence key in local SQLite `app_meta` (device-local; never synced via `KitchenProfile`).
pub const META_DEVICE_LOCALE: &str = "device_locale";

/// Logical horizontal layout direction derived from the active locale.
///
/// Mapped to Ironside's pure geometry `LayoutDirection` only at the UI boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LayoutDir {
    #[default]
    Ltr,
    Rtl,
}

impl LayoutDir {
    pub const fn is_rtl(self) -> bool {
        matches!(self, Self::Rtl)
    }

    /// Returns the layout direction for an arbitrary BCP-47 tag (reserved for future RTL locales).
    pub fn for_bcp47(tag: &str) -> Self {
        let primary = tag
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(primary.as_str(), "ar" | "he" | "fa" | "ur" | "iw") {
            Self::Rtl
        } else {
            Self::Ltr
        }
    }
}

/// Supported UI locales in Mise 1.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppLocale {
    ZhCn,
    #[default]
    EnUs,
}

impl AppLocale {
    pub const ALL: [Self; 2] = [Self::ZhCn, Self::EnUs];

    /// Canonical BCP-47 tag used in persistence, Fluent bundles, and bridge payloads.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }

    /// Native endonym displayed in the language switcher regardless of the active locale.
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::ZhCn => "简体中文",
            Self::EnUs => "English",
        }
    }

    pub const fn layout_dir(self) -> LayoutDir {
        match self {
            Self::ZhCn | Self::EnUs => LayoutDir::Ltr,
        }
    }

    pub const fn is_zh(self) -> bool {
        matches!(self, Self::ZhCn)
    }

    /// Parses an exact or normalized BCP-47 tag into a supported locale.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let normalized = normalize_bcp47_tag(tag);
        match normalized.to_ascii_lowercase().as_str() {
            "zh-cn" | "zh-hans" | "zh-hans-cn" | "zh" => Some(Self::ZhCn),
            "en-us" | "en" => Some(Self::EnUs),
            _ => None,
        }
    }

    /// Parses into a `unic_langid::LanguageIdentifier`.
    pub fn langid(self) -> LanguageIdentifier {
        self.tag()
            .parse()
            .expect("supported AppLocale tag is valid BCP-47")
    }
}

impl fmt::Display for AppLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.tag())
    }
}

/// Device-local language selection stored under `app_meta["device_locale"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LocalePreference {
    #[default]
    System,
    Explicit(AppLocale),
}

impl LocalePreference {
    pub const ALL: [Self; 3] = [
        Self::System,
        Self::Explicit(AppLocale::ZhCn),
        Self::Explicit(AppLocale::EnUs),
    ];

    /// Serializes to the value persisted in `app_meta["device_locale"]`.
    pub const fn as_meta_value(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Explicit(locale) => locale.tag(),
        }
    }

    /// Parses a persisted `app_meta["device_locale"]` value (unknown values fall back to `System`).
    pub fn from_meta_value(raw: &str) -> Self {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("system") {
            return Self::System;
        }
        AppLocale::from_tag(trimmed).map_or(Self::System, Self::Explicit)
    }

    pub const fn explicit_locale(self) -> Option<AppLocale> {
        match self {
            Self::System => None,
            Self::Explicit(locale) => Some(locale),
        }
    }
}

/// Negotiates the best supported [`AppLocale`] from an ordered list of OS preferred BCP-47 tags.
///
/// Falls back to [`AppLocale::EnUs`] when no preferred tag matches a supported locale.
pub fn negotiate_locale<S: AsRef<str>>(preferred: &[S]) -> AppLocale {
    let mut parsed_requested: Vec<LanguageIdentifier> = Vec::new();
    for raw in preferred {
        if let Some(id) = parse_and_map_variant(raw.as_ref()) {
            if !parsed_requested.contains(&id) {
                parsed_requested.push(id);
            }
        }
    }
    if parsed_requested.is_empty() {
        return AppLocale::EnUs;
    }

    let available: [LanguageIdentifier; 2] = [AppLocale::ZhCn.langid(), AppLocale::EnUs.langid()];
    let default_lang = AppLocale::EnUs.langid();
    let matched = negotiate_languages(
        &parsed_requested,
        &available,
        Some(&default_lang),
        NegotiationStrategy::Lookup,
    );
    matched
        .first()
        .and_then(|id| AppLocale::from_tag(&id.to_string()))
        .unwrap_or(AppLocale::EnUs)
}

/// Resolves the active locale using precedence:
/// `app_meta["device_locale"]` override -> OS `preferred_locales` negotiation -> `en-US`.
pub fn resolve_locale<S: AsRef<str>>(
    preference: LocalePreference,
    os_preferred: &[S],
) -> AppLocale {
    match preference {
        LocalePreference::Explicit(locale) => locale,
        LocalePreference::System => negotiate_locale(os_preferred),
    }
}

fn normalize_bcp47_tag(raw: &str) -> String {
    let trimmed = raw.trim();
    // Strip POSIX encoding/modifier suffixes such as "zh_CN.UTF-8@euro".
    let without_encoding = trimmed.split(['.', '@']).next().unwrap_or(trimmed);
    without_encoding.replace('_', "-")
}

fn parse_and_map_variant(raw: &str) -> Option<LanguageIdentifier> {
    let normalized = normalize_bcp47_tag(raw);
    if normalized.is_empty()
        || normalized.eq_ignore_ascii_case("C")
        || normalized.eq_ignore_ascii_case("POSIX")
    {
        return None;
    }
    let parsed: LanguageIdentifier = normalized.parse().ok()?;
    let lang = parsed.language.as_str();
    // In 1.0, regional/script Chinese variants (e.g. zh-Hans-SG, zh-Hant-TW, zh-HK)
    // negotiate cleanly to zh-CN before falling back to en-US.
    if lang.eq_ignore_ascii_case("zh") {
        return Some(AppLocale::ZhCn.langid());
    }
    Some(parsed)
}
