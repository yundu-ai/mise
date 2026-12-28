// Five atomic AppIntents for Mise 1.0:
// 1. ShowTonightMealIntent (with iOS 26 / macOS 26 interactive SnippetIntent + legacy fallback)
// 2. ToggleShoppingItemIntent (check / uncheck with UndoableIntent on iOS 26 / macOS 26)
// 3. StartCookingIntent (foreground CookSession launch via supportedModes on iOS 26 / macOS 26)
// 4. CaptureRecipeToInboxIntent (submits text or URL to RecipeInbox as pending RecipeDraft)
// 5. ControlCookingTimerIntent (pause / resume / status on active CookingTimer)

import AppIntents
import Foundation
import SwiftUI

// MARK: - Supporting AppEnum for Timer Control

@available(iOS 16.0, macOS 13.0, *)
public enum TimerActionAppEnum: String, AppEnum, Sendable, Hashable, Codable {
    case status = "status"
    case pause = "pause"
    case resume = "resume"

    public static let typeDisplayRepresentation = TypeDisplayRepresentation(name: "Timer Action")

    public static let caseDisplayRepresentations: [TimerActionAppEnum: DisplayRepresentation] = [
        .status: DisplayRepresentation(title: "Check Status", image: .init(systemName: "timer")),
        .pause: DisplayRepresentation(title: "Pause", image: .init(systemName: "pause.circle")),
        .resume: DisplayRepresentation(title: "Resume", image: .init(systemName: "play.circle")),
    ]

    var bridgeCommand: MiseTimerCommand {
        switch self {
        case .status: return .status
        case .pause: return .pause
        case .resume: return .resume
        }
    }
}

// MARK: - 1. ShowTonightMealIntent (Interactive Snippet on iOS 26 / macOS 26 + Static Fallback)

@available(iOS 26.0, macOS 26.0, *)
public struct ShowTonightMealIntent: AppIntent {
    public static let title: LocalizedStringResource = "Show Tonight's Meal"
    public static let description = IntentDescription("Shows what is planned for dinner tonight in Mise with a one-tap start cooking button.")
    public static var supportedModes: IntentModes { .background }

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public func perform() async throws -> some ReturnsValue<[MealPlanEntryEntity]> & ShowsSnippetIntent & ProvidesDialog {
        let records = try await store.bridge.tonightMealPlanEntries()
        guard let primary = records.first else {
            throw MiseIntentError.noTonightMealPlanned
        }
        let entries = records.map(MealPlanEntryEntity.init(record:))
        let dialog: IntentDialog = entries.count == 1
            ? "Tonight's dinner is \(primary.recipeTitle)."
            : "Tonight's dinner starts with \(primary.recipeTitle) and \(entries.count - 1) more dish(es)."
        return .result(
            value: entries,
            dialog: dialog,
            snippetIntent: TonightMealSnippetIntent(entryID: primary.id)
        )
    }
}

/// Side-effect-free live snippet for Tonight's Meal with an interactive `Button(intent:)` to start cooking.
@available(iOS 26.0, macOS 26.0, *)
public struct TonightMealSnippetIntent: SnippetIntent {
    public static let title: LocalizedStringResource = "Tonight's Meal Card"

    @Parameter(title: "Meal Entry ID")
    public var entryID: String

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {
        self.entryID = ""
    }

    public init(entryID: String) {
        self.entryID = entryID
    }

    public func perform() async throws -> some IntentResult & ShowsSnippetView {
        // Pure read — safe for repeated system redraws and reload().
        let entries = try await store.bridge.tonightMealPlanEntries()
        let selected = entries.first(where: { $0.id == entryID }) ?? entries.first
        let recipeRecord: MiseRecipeRecord?
        if let selected {
            recipeRecord = try await store.bridge.recipes(ids: [selected.recipeID]).first
        } else {
            recipeRecord = nil
        }
        let entryEntity = selected.map(MealPlanEntryEntity.init(record:))
        let recipeEntity = recipeRecord.map(RecipeEntity.init(record:))
        return .result(view: TonightMealSnippetView(entry: entryEntity, recipe: recipeEntity))
    }
}

/// Static fallback for OS versions below iOS 26 / macOS 26 where `SnippetIntent` is unavailable.
@available(iOS 16.0, macOS 13.0, *)
public struct ShowTonightMealLegacyIntent: AppIntent {
    public static let title: LocalizedStringResource = "Show Tonight's Meal"
    public static let description = IntentDescription("Shows what is planned for dinner tonight in Mise.")

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public func perform() async throws -> some ReturnsValue<[MealPlanEntryEntity]> & ShowsSnippetView & ProvidesDialog {
        let records = try await store.bridge.tonightMealPlanEntries()
        guard let primary = records.first else {
            throw MiseIntentError.noTonightMealPlanned
        }
        let entries = records.map(MealPlanEntryEntity.init(record:))
        let recipeRecord = try await store.bridge.recipes(ids: [primary.recipeID]).first
        let entryEntity = MealPlanEntryEntity(record: primary)
        let recipeEntity = recipeRecord.map(RecipeEntity.init(record:))
        return .result(
            value: entries,
            dialog: "Tonight's dinner is \(primary.recipeTitle).",
            view: TonightMealStaticSnippetView(entry: entryEntity, recipe: recipeEntity)
        )
    }
}

@available(iOS 26.0, macOS 26.0, *)
private struct TonightMealSnippetView: View {
    let entry: MealPlanEntryEntity?
    let recipe: RecipeEntity?

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 8) {
                Image(systemName: "fork.knife.circle.fill")
                    .font(.title2)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Tonight in Mise")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text(entry?.recipeTitle ?? "No Meal Planned")
                        .font(.headline)
                }
                Spacer(minLength: 8)
            }

            if let entry {
                Text("\(entry.mealSlot.capitalized) · \(entry.servings) servings · \(entry.scheduledDateISO)")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }

            if let recipe {
                Button(intent: StartCookingIntent(recipe: recipe)) {
                    Label("Start Cooking", systemImage: "flame.fill")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
            }
        }
        .padding(14)
    }
}

@available(iOS 16.0, macOS 13.0, *)
private struct TonightMealStaticSnippetView: View {
    let entry: MealPlanEntryEntity
    let recipe: RecipeEntity?

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Label("Tonight in Mise", systemImage: "fork.knife")
                .font(.caption)
                .foregroundStyle(.secondary)
            Text(entry.recipeTitle)
                .font(.headline)
            if let recipe {
                Text("\(recipe.prepMinutes + recipe.cookMinutes) min · \(entry.servings) servings")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }
        }
        .padding(14)
    }
}

// MARK: - 2. ToggleShoppingItemIntent (Check / Uncheck + Undoable on iOS 26 / macOS 26)

@available(iOS 16.0, macOS 13.0, *)
public struct ToggleShoppingItemIntent: AppIntent {
    public static let title: LocalizedStringResource = "Toggle Shopping Item"
    public static let description = IntentDescription("Checks or unchecks an item on your Mise shopping list.")

    @Parameter(title: "Shopping Item")
    public var item: ShoppingItemEntity

    @Parameter(
        title: "Checked",
        description: "Leave empty to toggle, or explicitly set checked/unchecked to undo."
    )
    public var checked: Bool?

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public init(item: ShoppingItemEntity, checked: Bool? = nil) {
        self.item = item
        self.checked = checked
    }

    public static var parameterSummary: some ParameterSummary {
        Summary("Toggle \(\.$item) on shopping list") {
            \.$checked
        }
    }

    public func perform() async throws -> some ReturnsValue<ShoppingItemEntity> & ProvidesDialog {
        let outcome = try await store.bridge.setShoppingItemChecked(id: item.id, checked: checked)
        let updatedEntity = ShoppingItemEntity(record: outcome.updated)

        if #available(iOS 26.0, macOS 26.0, *) {
            await registerUndoIfAvailable(
                itemID: outcome.updated.id,
                previousChecked: outcome.previousChecked
            )
        }

        let dialog: IntentDialog = updatedEntity.isChecked
            ? "Checked off \(updatedEntity.name)."
            : "Unchecked \(updatedEntity.name)."
        return .result(value: updatedEntity, dialog: dialog)
    }

    @available(iOS 26.0, macOS 26.0, *)
    @MainActor
    private func registerUndoIfAvailable(itemID: String, previousChecked: Bool) {
        let storeRef = store
        undoManager?.registerUndo(withTarget: storeRef) { target in
            Task {
                _ = try? await target.bridge.setShoppingItemChecked(
                    id: itemID,
                    checked: previousChecked
                )
            }
        }
    }
}

@available(iOS 26.0, macOS 26.0, *)
extension ToggleShoppingItemIntent: UndoableIntent {}

// MARK: - 3. StartCookingIntent (Foreground CookSession Launch)

@available(iOS 16.0, macOS 13.0, *)
public struct StartCookingIntent: AppIntent {
    public static let title: LocalizedStringResource = "Start Cooking"
    public static let description = IntentDescription("Opens Mise and starts a guided CookSession for the chosen recipe.")

    @available(iOS 26.0, macOS 26.0, *)
    public static var supportedModes: IntentModes { .foreground(.immediate) }

    @Parameter(title: "Recipe")
    public var recipe: RecipeEntity

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public init(recipe: RecipeEntity) {
        self.recipe = recipe
    }

    public static var parameterSummary: some ParameterSummary {
        Summary("Start cooking \(\.$recipe)")
    }

    public func perform() async throws -> some ReturnsValue<RecipeEntity> & ProvidesDialog {
        let receipt = try await store.bridge.startCookSession(recipeID: recipe.id)
        return .result(
            value: recipe,
            dialog: "Started cooking \(receipt.recipeTitle) (\(receipt.totalSteps) steps)."
        )
    }
}

// MARK: - 4. CaptureRecipeToInboxIntent (Submit to RecipeInbox as Pending RecipeDraft)

@available(iOS 16.0, macOS 13.0, *)
public struct CaptureRecipeToInboxIntent: AppIntent {
    public static let title: LocalizedStringResource = "Capture Recipe to Inbox"
    public static let description = IntentDescription("Sends recipe text or a web link to Mise RecipeInbox as a pending RecipeDraft for review.")

    @Parameter(title: "Recipe Text")
    public var content: String?

    @Parameter(title: "Recipe URL")
    public var sourceURL: URL?

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public init(content: String? = nil, sourceURL: URL? = nil) {
        self.content = content
        self.sourceURL = sourceURL
    }

    public static var parameterSummary: some ParameterSummary {
        Summary("Save \(\.$content) to Mise inbox") {
            \.$sourceURL
        }
    }

    public func perform() async throws -> some ReturnsValue<String> & ProvidesDialog {
        // Validate all inputs before mutating so re-invocation on needsValueError stays side-effect-free.
        let trimmed = content?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if trimmed.isEmpty && sourceURL == nil {
            throw $content.needsValueError("What recipe text or link would you like to save to your Mise inbox?")
        }

        let receipt = try await store.bridge.captureRecipeToInbox(
            content: trimmed.isEmpty ? nil : trimmed,
            sourceURL: sourceURL
        )
        return .result(
            value: receipt.draftID,
            dialog: "Saved \"\(receipt.titlePreview)\" to your Mise inbox as a draft pending review."
        )
    }
}

// MARK: - 5. ControlCookingTimerIntent (Pause / Resume / Status)

@available(iOS 16.0, macOS 13.0, *)
public struct ControlCookingTimerIntent: AppIntent {
    public static let title: LocalizedStringResource = "Control Cooking Timer"
    public static let description = IntentDescription("Checks, pauses, or resumes the active cooking timer in Mise.")

    @Parameter(title: "Action", default: .status)
    public var action: TimerActionAppEnum

    @Parameter(title: "Timer ID")
    public var timerID: String?

    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {
        self.action = .status
    }

    public init(action: TimerActionAppEnum, timerID: String? = nil) {
        self.action = action
        self.timerID = timerID
    }

    public static var parameterSummary: some ParameterSummary {
        Summary("\(\.$action) cooking timer") {
            \.$timerID
        }
    }

    public func perform() async throws -> some ReturnsValue<Int> & ProvidesDialog {
        let snapshot = try await store.bridge.controlCookingTimer(
            action: action.bridgeCommand,
            timerID: timerID
        )
        let formattedTime = formatRemainingTime(snapshot.remainingSeconds)
        let dialog: IntentDialog
        switch action {
        case .status:
            dialog = "\(snapshot.label) is \(snapshot.state.rawValue) with \(formattedTime) remaining."
        case .pause:
            dialog = "Paused \(snapshot.label) with \(formattedTime) remaining."
        case .resume:
            dialog = "Resumed \(snapshot.label) with \(formattedTime) remaining."
        }
        return .result(value: snapshot.remainingSeconds, dialog: dialog)
    }

    private func formatRemainingTime(_ totalSeconds: Int) -> String {
        let clamped = max(0, totalSeconds)
        let minutes = clamped / 60
        let seconds = clamped % 60
        if minutes > 0 {
            return "\(minutes)m \(seconds)s"
        }
        return "\(seconds)s"
    }
}
