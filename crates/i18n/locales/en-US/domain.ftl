# Domain labels: ShoppingList aisles, units/notes, ads, notifications, servings

aisle-produce = Produce
aisle-protein-dairy = Meat & Dairy
aisle-pantry = Pantry & Spices
aisle-chilled-frozen = Chilled & Frozen
aisle-other = Other

shopping-note-to-taste = to taste
shopping-export-title = Mise Shopping List
shopping-export-section = [{ $aisle }]
shopping-export-line = - { $name }: { $amount }
shopping-reminder-line = [{ $aisle }] { $name } ({ $amount })
shopping-export-ready = Shopping list ready ({ $count } chars) for sharing or Apple Reminders.
shopping-export-from-recipes = For: { $recipes }
shopping-pantry-badge = Pantry staple
shopping-item-count =
    { $count ->
        [one] 1 item to buy
       *[other] { $count } items to buy
    }

servings-count =
    { $count ->
        [one] 1 serving
       *[other] { $count } servings
    }
recipe-count =
    { $count ->
        [one] 1 recipe
       *[other] { $count } recipes
    }
draft-count =
    { $count ->
        [one] 1 draft to review
       *[other] { $count } drafts to review
    }
step-count =
    { $count ->
        [one] 1 step
       *[other] { $count } steps
    }

timer-notification-title = Timer done: { $label }
timer-notification-default-label = Cooking Timer

ad-badge-sponsored = Sponsored
ad-sample-title = Seasonal Produce Box · Next-Day Delivery
ad-sample-subtitle = Pairs with your weekly Mise meal plan with zero grocery lines.
ad-sample-cta = Learn more
ad-sample-upgrade-cta = Upgrade to Mise Pro to remove ads
ad-sample-sponsor = Mise Partner

status-recipe-saved = Saved changes to local cookbook.
status-recipe-deleted = Deleted recipe from local library.
status-draft-accepted = Accepted draft into live cookbook.
status-draft-discarded = Discarded pending draft.
status-inbox-submitted = Saved to Recipe Inbox as a pending draft.
status-demo-mode = Demo fixture mode (no persistent SQLite attached).
status-starter-reloaded = StarterPack reloaded: +{ $imported } new, { $updated } updated, { $skipped } unchanged, { $conflicts } draft conflicts.
status-bundle-imported = Imported .mise bundle: +{ $imported } new, { $updated } updated, { $skipped } skipped, { $conflicts } drafts.
status-bundle-path-missing = Enter a local .mise bundle path (or set MISE_IMPORT_BUNDLE) first.
status-recipe-title-empty = Recipe title cannot be empty.
status-plugin-no-runtime = No runtime attached for plugin action dispatch.

ingredient-unknown-quantity = Quantity unspecified
