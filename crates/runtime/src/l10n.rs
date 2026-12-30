//! Business-layer localization helpers bridging `mise-core` domain values and `mise-i18n`.
//!
//! Keeps `mise-core` and `mise-kernel` free of translation dependencies (ADR-0011).

use mise_core::{AisleCategory, NativeAdCard, ShoppingAmountEntry, ShoppingListItem};
use mise_i18n::{FluentArgs, I18nContext};

/// Returns the localized supermarket aisle label for `aisle`.
pub fn aisle_label(aisle: AisleCategory, i18n: &I18nContext) -> String {
    let key = match aisle {
        AisleCategory::Produce => "aisle-produce",
        AisleCategory::MeatSeafoodEggs => "aisle-protein-dairy",
        AisleCategory::PantrySeasonings => "aisle-pantry",
        AisleCategory::ChilledFrozen => "aisle-chilled-frozen",
        AisleCategory::Other => "aisle-other",
    };
    i18n.t(key)
}

/// Formats one shopping amount entry in the active locale without converting measurement units.
pub fn format_amount_compact(entry: &ShoppingAmountEntry, i18n: &I18nContext) -> String {
    format_ingredient_amount(
        entry.quantity,
        entry.unit.as_deref(),
        entry.note.as_deref(),
        i18n,
    )
}

/// Ingredient lines and shopping amounts share precision, units and missing-value handling.
pub fn format_ingredient_amount(
    quantity: Option<f64>,
    unit: Option<&str>,
    note: Option<&str>,
    i18n: &I18nContext,
) -> String {
    let note = note.unwrap_or_default().trim();
    let amount = match quantity {
        Some(q) => {
            let number = if q > 0.0 && q < 0.000001 {
                q.to_string()
            } else {
                mise_i18n::format_decimal(q, 6, i18n.locale())
            };
            format!("{number}{}", unit.unwrap_or_default())
        }
        None if mise_core::ingredient::is_qualitative_amount(note) => return note.to_string(),
        None => i18n.t("ingredient-unknown-quantity"),
    };
    if note.is_empty() {
        amount
    } else {
        format!("{amount} · {note}")
    }
}

fn export_amount(entry: &ShoppingAmountEntry, i18n: &I18nContext) -> String {
    let amount = format_amount_compact(entry, i18n);
    if entry.source_recipes.is_empty() {
        amount
    } else {
        format!("{} · {}", amount, entry.source_recipes.join(" / "))
    }
}

/// Formats all active (`!checked && !in_pantry`) shopping items grouped by localized aisle.
pub fn format_shopping_list_text_l10n(items: &[ShoppingListItem], i18n: &I18nContext) -> String {
    let mut lines = Vec::new();
    for aisle in AisleCategory::ALL {
        let group: Vec<_> = items
            .iter()
            .filter(|i| i.aisle == aisle && !i.checked && !i.in_pantry)
            .collect();
        if group.is_empty() {
            continue;
        }
        let aisle_name = aisle_label(aisle, i18n);
        lines.push(i18n.t_one("shopping-export-section", "aisle", &aisle_name));
        for item in group {
            let amount_str = item
                .amounts
                .iter()
                .map(|a| export_amount(a, i18n))
                .collect::<Vec<_>>()
                .join(" + ");
            let mut args = FluentArgs::new();
            args.set("name", item.ingredient_name.as_str());
            args.set("amount", amount_str);
            lines.push(i18n.t_args("shopping-export-line", &args));
        }
    }
    lines.join("\n")
}

/// Formats flat Apple Reminders items using localized aisle labels and default notes.
pub fn shopping_list_reminder_items_l10n(
    items: &[ShoppingListItem],
    i18n: &I18nContext,
) -> Vec<String> {
    items
        .iter()
        .filter(|i| !i.checked && !i.in_pantry)
        .map(|item| {
            let aisle_name = aisle_label(item.aisle, i18n);
            let amount_str = item
                .amounts
                .iter()
                .map(|a| export_amount(a, i18n))
                .collect::<Vec<_>>()
                .join(" + ");
            let mut args = FluentArgs::new();
            args.set("aisle", aisle_name);
            args.set("name", item.ingredient_name.as_str());
            args.set("amount", amount_str);
            i18n.t_args("shopping-reminder-line", &args)
        })
        .collect()
}

/// Formats an OS background notification title for a `CookingTimer`.
pub fn format_timer_notification_title(label: &str, i18n: &I18nContext) -> String {
    let trimmed = label.trim();
    let effective = if trimmed.is_empty() || trimmed == "Cooking Timer" {
        i18n.t("timer-notification-default-label")
    } else {
        trimmed.to_string()
    };
    i18n.t_one("timer-notification-title", "label", &effective)
}

/// Localizes a pure-native Free-tier sponsored card's disclosure badge and editorial copy.
pub fn localize_native_ad_card(mut card: NativeAdCard, i18n: &I18nContext) -> NativeAdCard {
    card.badge_label = i18n.t("ad-badge-sponsored");
    card.headline = i18n.t("ad-sample-title");
    card.subtitle = i18n.t("ad-sample-subtitle");
    card.cta_label = i18n.t("ad-sample-cta");
    card.upgrade_cta_label = i18n.t("ad-sample-upgrade-cta");
    card
}
