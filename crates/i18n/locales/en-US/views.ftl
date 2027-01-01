# Feature view copy (complete en-US catalog for all Mise 1.0 views)

theme-toggle-light = Light
theme-toggle-dark = Dark
starter-seeded-banner = Seeded 4 original starter recipes ready to customize.

# Onboarding (KitchenProfile)
onboarding-step0-title = How do you cook?
onboarding-step0-subtitle = Mise tailors your home view and recommendations. Change this anytime.
onboarding-step1-title = How many at the table?
onboarding-step1-subtitle = Meal plans and cook mode scale ingredient quantities automatically.
onboarding-step2-title = Preferences & allergens?
onboarding-step2-subtitle = Adaptations and suggestions will avoid allergens and dislikes first.
onboarding-role-family-title = Family Meal Planner
onboarding-role-family-desc = Plan weeknight dinners and build a merged grocery list
onboarding-role-solo-title = Solo Home Cook
onboarding-role-solo-desc = Collect favorite recipes with effortless single-serving scaling
onboarding-role-geek-title = Builder & AI Enthusiast
onboarding-role-geek-desc = Unlock MCP tools, sandboxed plugins, and .mise bundles
onboarding-size-1-title = Just for 1
onboarding-size-1-desc = Single portions with zero leftovers
onboarding-size-2-title = Table for 2
onboarding-size-2-desc = Cozy weeknight balance
onboarding-size-4-title = 3–4 Household
onboarding-size-4-desc = Fast weeknights and weekend grocery runs
onboarding-size-6-title = 5+ Crowd
onboarding-size-6-desc = Accurate scaling for gatherings and batch cooking
onboarding-tag-weeknight = Weeknight Fast
onboarding-tag-mild = Kid-Friendly
onboarding-tag-light = Lighter Fare
onboarding-tag-seafood = Shellfish Allergy
onboarding-tag-peanut = Peanut Allergy
onboarding-tag-airfryer = Air Fryer
onboarding-cta-continue = Continue
onboarding-cta-start = Start using Mise

# MealPlan ("Today")
meal-tonight-badge = Tonight
meal-tonight-badge-pick = Tonight · Pick
meal-duration-approx = ~{ $mins } min
meal-duration-quick = Weeknight
meal-meta-line =
    { $servings ->
        [one] { $duration } · 1 serving
       *[other] { $duration } · { $servings } servings
    }
meal-start-cooking = Start Cooking
meal-weekly-heading = Planned Meals
meal-add-btn = + Plan
meal-empty-title = Nothing planned yet
meal-empty-desc = Tap "+ Plan" above or browse your library to schedule dinners.
meal-untitled-recipe = Untitled Recipe
meal-slot-breakfast = Breakfast
meal-slot-lunch = Lunch
meal-slot-dinner = Dinner
meal-row-meta =
    { $servings ->
        [one] { $date } { $slot } · 1 serving
       *[other] { $date } { $slot } · { $servings } servings
    }
meal-view-shopping =
    { $count ->
        [one] View shopping list (1 item)
       *[other] View shopping list ({ $count } items)
    }
meal-pick-recipes = Pick recipes for this week from your library

# ShoppingList
shopping-summary = { $remaining } left · { $checked } bought
shopping-export-btn = Export Reminders
shopping-empty-title = Shopping list is empty
shopping-empty-desc = Plan meals in Today and Mise will merge matching ingredients automatically.
shopping-empty-cta = Plan this week

# Library
library-more = Show more recipes
library-categories = More ▾
library-collapse = Collapse ▴
cover-generated = AI image
library-all-chip = All { $count }
library-empty-title = Your cookbook is empty
library-empty-desc = Paste a link or import a .mise bundle in Inbox to add your first recipe.
library-empty-cta = Add first recipe
library-duration-mins = { $mins } min
library-card-meta =
    { $servings ->
        [one] { $duration } · 1 serving
       *[other] { $duration } · { $servings } servings
    }
library-master-meta =
    { $count ->
        [one] { $duration } · 1 ingredient
       *[other] { $duration } · { $count } ingredients
    }
library-quick-tonight = + Tonight

# Recipe Detail
detail-empty-selection = Select a recipe to inspect
detail-meta-summary = { $duration } · { $ingredients } ingredients · { $steps } steps
detail-unspecified = See steps
detail-add-tonight = Add to Tonight
detail-ingredients-heading = Ingredients
detail-steps-heading = Steps
detail-step-timer-label = Step { $step } · { $title }
detail-start-timer = Start { $mins } min timer

# CookSession
cook-empty-title = No active dish
cook-back-library = Back to Library
cook-exit = Exit
cook-step-progress = Step { $current } of { $total }
cook-step-ready = Ready to plate and serve!
cook-timer-running = Running · { $label }
cook-ingredients-strip = Ingredients · { $servings } servings
cook-finish = Finish Cooking
cook-finished-banner = Dish complete — enjoy!
cook-prev-step = Previous Step

# Recipe Editor (.native() form)
editor-heading = Edit Recipe
editor-save = Save Recipe
editor-section-meta = Recipe Metadata
editor-field-title = Title
editor-field-title-ph = Recipe title...
editor-field-servings = Base Servings
editor-field-notes = Editorial Notes
editor-field-notes-ph = Prep notes, flavor balance, or storage tips...
editor-section-prefs = Schedule & Kitchen Preferences
editor-prefs-footer = Saved recipes are available offline on this device.
editor-field-date = Cook Date
editor-field-visibility = Visibility
editor-vis-private = Private
editor-vis-unlisted = Unlisted (Link Only)
editor-vis-public = Public (Community)
editor-field-keep-awake = Keep Screen Awake
editor-keep-awake-switch = Keep screen awake while cooking

# Draft Review (AI RecipeDraft studio)
draft-empty-list = No drafts to review.
draft-sheet-title = Draft: { $title }
draft-badge-ai = AI Proposal
draft-allergen-warning = Allergen Check: Review peanuts, shellfish, dairy, and gluten before saving.
draft-proposed-by = Proposed by { $by } · { $rationale }
draft-accept = Accept to Library
draft-discard = Discard

# Inbox, LAN QR Sync & Device Language Settings
library-search-ph = Search recipes, ingredients, or tags...
library-search-clear = Clear
inbox-card-title = Recipe Inbox
inbox-card-desc = Paste a recipe, then review the ingredients and steps.
inbox-input-ph = Paste a recipe URL or recipe text here...
inbox-submit-btn = Save and review
inbox-scan-photo = Scan Photo / Screenshot
inbox-photo-ready-banner = System photo picker ready — selected recipe photos will extract into a pending draft.
inbox-empty-input = Paste a recipe link or text first.
inbox-view-drafts = Review Drafts
sync-card-title = Local QR Sync
sync-card-desc = On the same Wi-Fi, scan the Mac code with your phone. Only connect your own devices. Both will exchange sync history and images.
sync-generate-qr = Show Sync QR
sync-import-bundle = Import .mise Bundle
sync-reload-starter = Reload StarterPack
lang-card-title = Language (This Device Only)
lang-card-desc = Saved locally on this device. Never synced across devices and never alters saved recipes or units.
dev-card-title = Developer & AI Agent Tools
dev-card-desc = Developer mode enabled: connect agents via mise-cli mcp (stdio or Streamable HTTP /mcp), manage plugins, and validate .mise v2 bundles.

# Plugin slot headers & native island
plugin-heading-footer = PLUGIN EXTENSIONS · RECIPE FOOTER
plugin-heading-sidebar = PLUGIN EXTENSIONS · LIBRARY TOOLBOX
plugin-heading-overlay = PLUGIN EXTENSIONS · COOK OVERLAY
plugin-native-island = NATIVE ISLAND

# Native ad card & timer tray
ad-pro-activated-banner = Mise Pro enabled — ads removed everywhere.
tray-timer-running = Timer

nav-paywall = Mise Pro
onboarding-eyebrow = YOUR PRIVATE KITCHEN OS
sidebar-pro-title = Upgrade to Pro
sidebar-pro-desc = Cloud sync and weekly meal reuse
sidebar-pro-active = Mise Pro Active
paywall-badge = Mise Pro
paywall-title = Cook with calm, every single evening
paywall-subtitle = Remove sponsored cards and focus on cooking.
paywall-feat-noads-title = 100% Ad-Free Kitchen
paywall-feat-noads-desc = Remove every sponsored card across your library and shopping list.
paywall-plan-annual-title = Annual Plan
paywall-plan-annual-badge = Annual
paywall-plan-annual-note = Renews yearly. Cancel in system settings.
paywall-plan-lifetime-title = Lifetime Unlock
paywall-plan-lifetime-badge = One-time
paywall-plan-lifetime-note = One purchase, no automatic renewal.
paywall-cta-annual = Subscribe annually
paywall-cta-lifetime = Unlock Lifetime Pro
paywall-restore = Restore Purchases
paywall-close = Not now
paywall-legal-note = Purchases and shared recipe editing are separate.
paywall-unlocked-banner = Welcome to Mise Pro

meal-schedule = Schedule

meal-save = Save meal

meal-remove = Remove meal

meal-swap = Select recipe

editor-check-content = Add ingredients and steps. Check that quantities are positive.

editor-lines = One ingredient per line, e.g. 200g flour, Flour 200g, or Salt to taste. One step per line.

editor-ingredients = Ingredients

editor-steps = Steps

draft-edit = Review and edit

draft-source = Original text

share-copied = List copied. Paste it into a message.

shopping-share = Share a copy
share-pending = Requested sharing a copy of this list.
share-cancelled = Sharing cancelled. Your list is unchanged.
share-handed-off = Copy handed to the system. It won’t update automatically.
export-denied = Reminders access denied. Share a copy instead.

export-pending = Saving reminders…

export-failed = Could not save. Check permissions or share the list.

export-done = Saved to Reminders.

store-empty = No active purchases found.

store-incomplete = Purchase not completed.

store-error = Store unavailable. Try again later.

notification-error = Notification unavailable. Keep the app open.

ocr-error = No text recognized. Try a clearer image.

store-unavailable = No products available. You can still restore purchases.

store-busy = Waiting for the store…

pair-wait = Scan within two minutes using your own device.

pair-failed = Sync not confirmed. Pair again on the same network.

pair-done = Both devices confirmed sync.

pair-scan = Scan Mac code

pair-busy = Pairing…

store-read-error = Cannot open the library. Check disk space and permissions, then restart.

write-failed-retry = Could not complete the action. Check local storage and try again.

share-error = Could not open the share sheet. Try again.

cook-timer-completed = Done · { $label }

cook-timer-return = Return to this step

cook-timer-cancel = Cancel timer

cook-timer-dismiss = Dismiss timer
draft-source-only = Source saved only
draft-incomplete = Needs more information
draft-ready = Ready to plan after review
draft-missing-ingredients = Missing ingredients
draft-missing-steps = Missing steps
draft-missing-amount = Check quantity for { $name }
draft-dietary-match = Check dietary restrictions for { $name }

pair-connecting = Connecting. Waiting for both devices to confirm storage.

pair-last = Last QR transfer { $time }

sync-local-title = Local import

sync-local-desc = Import a recipe bundle or reload the built-in recipes.
draft-pause = Back to drafts

shopping-organize = Organize
shopping-done = Done
shopping-undo = Undo
shopping-mark = Keep in pantry
shopping-restore = Buy this time
shopping-unmark = Remove from pantry
shopping-merge-as = Shop as { $name }
shopping-unmerge = Restore { $name }

cloud-desc = iCloud sync uses the same Apple Account on both devices. Family Sharing shares purchases only.
cloud-count = Pending field changes: { $count }
cloud-last = Last iCloud sync: { $time }
cloud-start = Sync with iCloud
cloud-busy = Syncing with iCloud…
cloud-done = iCloud sync completed
cloud-failed = iCloud sync failed. Local changes are safe. Check your account and connection, then retry.

cook-show-all-ingredients = Show all ingredients
cook-hide-all-ingredients = Hide full list
cook-other-timers = Other active timers
meal-week-board-title = Weekly Dinner Plan
meal-day-empty = Open
meal-shopping-delta = { $count } ingredients queued for shopping
meal-undo-btn = Undo
draft-source-toggle-show = Show original source
draft-source-toggle-hide = Hide original source
editor-add-ingredient = + Add ingredient
editor-add-step = + Add step
editor-remove-row = Remove
editor-structured-heading = Structured Ingredients & Steps
editor-quick-paste = Quick natural-text entry
editor-step-timer-none = No timer
editor-step-timer-mins = { $mins } min
editor-new-ingredient-default = New ingredient
editor-new-step-default = New cooking step
recipe-export-title = Export original recipe
recipe-export-bundle = Mise recipe bundle (.mise)
recipe-export-markdown = Markdown text (.md)
recipe-export-contract = Schema.org recipe (.jsonld)
recipe-export-pending = Preparing recipe file…
recipe-exported = Recipe copy exported.
recipe-export-cancelled = Export cancelled.
recipe-export-error = Couldn’t export the recipe. Try again.
recipe-export-bundle-error = Couldn’t export the recipe. Check that images are downloaded or try a text format.
