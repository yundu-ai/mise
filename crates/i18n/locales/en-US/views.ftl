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
meal-weekly-heading = This Week's Dinners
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
detail-add-tonight = Add to Tonight
detail-ingredients-heading = Ingredients
detail-steps-heading = Steps
detail-step-timer-label = Step { $step } · { $title }
detail-start-timer = ⏱ Start { $mins } min timer

# CookSession
cook-empty-title = No active dish
cook-back-library = Back to Library
cook-exit = ✕ Exit
cook-step-progress = Step { $current } of { $total }
cook-step-ready = Ready to plate and serve!
cook-timer-running = Running · { $label }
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
editor-prefs-footer = All fields bind directly to native OS controls and sync offline via SQLite.
editor-field-date = Cook Date
editor-field-visibility = Visibility
editor-vis-private = Private (Personal Library)
editor-vis-unlisted = Unlisted (Link Only)
editor-vis-public = Public (Community)
editor-field-keep-awake = Keep Screen Awake
editor-keep-awake-switch = Keep screen awake while cooking

# Draft Review (AI RecipeDraft studio)
draft-preview-eyebrow = AI CHEF PREVIEW
draft-preview-title = Miso Butter Salmon
draft-preview-meta = 200°C · 14 min · 2 servings
draft-phase-status = Balancing miso glaze...
draft-replay-aurora = Replay Aurora
draft-reveal-preview = Reveal Draft Preview
draft-scan-eyebrow = HANDWRITTEN RECIPE
draft-scan-sample = White Miso · 2 tbsp\nUnsalted Butter · 20 g\nSalmon Fillet · 320 g
draft-scan-status = Detected
draft-empty-list = No pending AI drafts — your cookbook is up to date.
draft-check-ingredients = Ingredients parsed with original units intact,
draft-check-cow = live cookbook untouched (CoW guard),
draft-check-ready = ready for chef approval.
draft-sheet-title = Draft: { $title }
draft-badge-ai = AI Proposal
draft-allergen-warning = Allergen Check: Review peanuts, shellfish, dairy, and gluten before saving.
draft-proposed-by = Proposed by { $by } · { $rationale }
draft-accept = Accept to Library
draft-discard = Discard
draft-confirm-safety = Confirm Safety Check

# Inbox, LAN QR Sync & Device Language Settings
inbox-card-title = Recipe Inbox
inbox-card-desc = Paste notes, public recipe URLs, or screenshots into pending drafts. Standard JSON-LD pages parse with zero AI cost.
inbox-view-drafts = Review Pending Drafts
sync-card-title = LAN QR Device Sync
sync-card-desc = Scan from your Mac to transfer KitchenProfile, recipes, history, and media over encrypted local Wi-Fi alongside iCloud sync.
sync-generate-qr = Generate Sync QR Code
sync-qr-ready-banner = LAN encrypted sync session ready (120s TTL). Share a .mise bundle if Wi-Fi blocks direct connections.
sync-import-bundle = Import .mise Bundle
sync-reload-starter = Reload StarterPack
lang-card-title = Language (This Device Only)
lang-card-desc = Saved locally on this device. Never synced via KitchenProfile and never alters saved recipes or units.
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
