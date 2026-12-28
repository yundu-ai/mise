// Thread-safe (Sendable) bridge protocol and default in-memory adapter for Mise AppIntents.
// Provides cold-launch-safe dependency injection via AppDependencyManager without fatalError traps.

import AppIntents
import Foundation

// MARK: - Domain Transfer Snapshots (Sendable)

public struct MiseRecipeRecord: Sendable, Hashable, Codable {
    public let id: String
    public let title: String
    public let prepMinutes: Int
    public let cookMinutes: Int
    public let servings: Int
    public let cuisine: String

    public init(
        id: String,
        title: String,
        prepMinutes: Int,
        cookMinutes: Int,
        servings: Int,
        cuisine: String
    ) {
        self.id = id
        self.title = title
        self.prepMinutes = prepMinutes
        self.cookMinutes = cookMinutes
        self.servings = servings
        self.cuisine = cuisine
    }
}

public struct MiseMealPlanRecord: Sendable, Hashable, Codable {
    public let id: String
    public let recipeID: String
    public let recipeTitle: String
    public let mealSlot: String
    public let scheduledDateISO: String
    public let servings: Int

    public init(
        id: String,
        recipeID: String,
        recipeTitle: String,
        mealSlot: String,
        scheduledDateISO: String,
        servings: Int
    ) {
        self.id = id
        self.recipeID = recipeID
        self.recipeTitle = recipeTitle
        self.mealSlot = mealSlot
        self.scheduledDateISO = scheduledDateISO
        self.servings = servings
    }
}

public struct MiseShoppingItemRecord: Sendable, Hashable, Codable {
    public let id: String
    public let name: String
    public let quantityText: String
    public let aisleRawValue: String
    public var isChecked: Bool

    public init(
        id: String,
        name: String,
        quantityText: String,
        aisleRawValue: String,
        isChecked: Bool
    ) {
        self.id = id
        self.name = name
        self.quantityText = quantityText
        self.aisleRawValue = aisleRawValue
        self.isChecked = isChecked
    }
}

public struct MiseRecipeDraftReceipt: Sendable, Hashable, Codable {
    public let draftID: String
    public let titlePreview: String
    public let requiresUserApproval: Bool

    public init(draftID: String, titlePreview: String, requiresUserApproval: Bool = true) {
        self.draftID = draftID
        self.titlePreview = titlePreview
        self.requiresUserApproval = requiresUserApproval
    }
}

public struct MiseCookSessionReceipt: Sendable, Hashable, Codable {
    public let sessionID: String
    public let recipeID: String
    public let recipeTitle: String
    public let totalSteps: Int

    public init(sessionID: String, recipeID: String, recipeTitle: String, totalSteps: Int) {
        self.sessionID = sessionID
        self.recipeID = recipeID
        self.recipeTitle = recipeTitle
        self.totalSteps = totalSteps
    }
}

public enum MiseTimerState: String, Sendable, Codable {
    case running = "running"
    case paused = "paused"
    case completed = "completed"
    case idle = "idle"
}

public struct MiseCookingTimerSnapshot: Sendable, Hashable, Codable {
    public let timerID: String
    public let label: String
    public let remainingSeconds: Int
    public let state: MiseTimerState

    public init(timerID: String, label: String, remainingSeconds: Int, state: MiseTimerState) {
        self.timerID = timerID
        self.label = label
        self.remainingSeconds = remainingSeconds
        self.state = state
    }
}

// MARK: - Localized Intent Errors

@available(iOS 16.0, macOS 13.0, *)
public enum MiseIntentError: Error, Sendable, CustomLocalizedStringResourceConvertible {
    case recipeNotFound(String)
    case shoppingItemNotFound(String)
    case noTonightMealPlanned
    case noActiveTimer
    case emptyInboxCapture

    public var localizedStringResource: LocalizedStringResource {
        switch self {
        case .recipeNotFound(let title):
            return "Could not find recipe \"\(title)\" in Mise."
        case .shoppingItemNotFound(let name):
            return "Could not find shopping item \"\(name)\" in Mise."
        case .noTonightMealPlanned:
            return "No meal is planned for tonight in Mise."
        case .noActiveTimer:
            return "There is no active cooking timer in Mise."
        case .emptyInboxCapture:
            return "Please provide recipe text or a URL to send to the Mise inbox."
        }
    }
}

// MARK: - Bridge Protocol

/// Thread-safe bridge between Apple AppIntents and the Mise Rust core (`mise-core`).
public protocol MiseIntentBridge: Sendable {
    // Batch entity lookups (no N+1)
    func recipes(ids: [String]) async throws -> [MiseRecipeRecord]
    func searchRecipes(matching query: String, limit: Int) async throws -> [MiseRecipeRecord]
    func suggestedRecipes(limit: Int) async throws -> [MiseRecipeRecord]

    func mealPlanEntries(ids: [String]) async throws -> [MiseMealPlanRecord]
    func searchMealPlanEntries(matching query: String, limit: Int) async throws -> [MiseMealPlanRecord]
    func tonightMealPlanEntries() async throws -> [MiseMealPlanRecord]

    func shoppingItems(ids: [String]) async throws -> [MiseShoppingItemRecord]
    func searchShoppingItems(matching query: String, limit: Int) async throws -> [MiseShoppingItemRecord]
    func suggestedShoppingItems(limit: Int) async throws -> [MiseShoppingItemRecord]

    // Atomic mutations & commands
    func setShoppingItemChecked(id: String, checked: Bool?) async throws -> (updated: MiseShoppingItemRecord, previousChecked: Bool)
    func startCookSession(recipeID: String) async throws -> MiseCookSessionReceipt
    func captureRecipeToInbox(content: String?, sourceURL: URL?) async throws -> MiseRecipeDraftReceipt
    func controlCookingTimer(action: MiseTimerCommand, timerID: String?) async throws -> MiseCookingTimerSnapshot
}

public enum MiseTimerCommand: String, Sendable, Codable {
    case status = "status"
    case pause = "pause"
    case resume = "resume"
}

// MARK: - Default In-Memory / Fallback Adapter (Actor-Isolated, Sendable)

/// Default actor-isolated store used before a live Rust FFI bridge is installed, or in previews/tests.
public actor MiseInMemoryIntentBridge: MiseIntentBridge {
    private var recipeStore: [String: MiseRecipeRecord]
    private var mealPlanStore: [String: MiseMealPlanRecord]
    private var shoppingStore: [String: MiseShoppingItemRecord]
    private var inboxDrafts: [MiseRecipeDraftReceipt] = []
    private var activeTimer: MiseCookingTimerSnapshot?

    public init(
        recipes: [MiseRecipeRecord] = MiseInMemoryIntentBridge.defaultRecipes(),
        mealPlanEntries: [MiseMealPlanRecord] = MiseInMemoryIntentBridge.defaultMealPlan(),
        shoppingItems: [MiseShoppingItemRecord] = MiseInMemoryIntentBridge.defaultShoppingItems(),
        activeTimer: MiseCookingTimerSnapshot? = MiseInMemoryIntentBridge.defaultTimer()
    ) {
        self.recipeStore = Dictionary(uniqueKeysWithValues: recipes.map { ($0.id, $0) })
        self.mealPlanStore = Dictionary(uniqueKeysWithValues: mealPlanEntries.map { ($0.id, $0) })
        self.shoppingStore = Dictionary(uniqueKeysWithValues: shoppingItems.map { ($0.id, $0) })
        self.activeTimer = activeTimer
    }

    public func recipes(ids: [String]) async throws -> [MiseRecipeRecord] {
        ids.compactMap { recipeStore[$0] }
    }

    public func searchRecipes(matching query: String, limit: Int) async throws -> [MiseRecipeRecord] {
        let needle = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let matches = recipeStore.values.filter { record in
            needle.isEmpty
                || record.title.lowercased().contains(needle)
                || record.cuisine.lowercased().contains(needle)
        }
        return Array(matches.sorted { $0.title < $1.title }.prefix(max(1, limit)))
    }

    public func suggestedRecipes(limit: Int) async throws -> [MiseRecipeRecord] {
        Array(recipeStore.values.sorted { $0.title < $1.title }.prefix(max(1, limit)))
    }

    public func mealPlanEntries(ids: [String]) async throws -> [MiseMealPlanRecord] {
        ids.compactMap { mealPlanStore[$0] }
    }

    public func searchMealPlanEntries(matching query: String, limit: Int) async throws -> [MiseMealPlanRecord] {
        let needle = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let matches = mealPlanStore.values.filter { record in
            needle.isEmpty
                || record.recipeTitle.lowercased().contains(needle)
                || record.mealSlot.lowercased().contains(needle)
        }
        return Array(matches.sorted { $0.scheduledDateISO < $1.scheduledDateISO }.prefix(max(1, limit)))
    }

    public func tonightMealPlanEntries() async throws -> [MiseMealPlanRecord] {
        let dinner = mealPlanStore.values.filter { $0.mealSlot.lowercased() == "dinner" }
        let ordered = (dinner.isEmpty ? Array(mealPlanStore.values) : dinner)
            .sorted { $0.scheduledDateISO < $1.scheduledDateISO }
        return ordered
    }

    public func shoppingItems(ids: [String]) async throws -> [MiseShoppingItemRecord] {
        ids.compactMap { shoppingStore[$0] }
    }

    public func searchShoppingItems(matching query: String, limit: Int) async throws -> [MiseShoppingItemRecord] {
        let needle = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let matches = shoppingStore.values.filter { item in
            needle.isEmpty
                || item.name.lowercased().contains(needle)
                || item.aisleRawValue.lowercased().contains(needle)
        }
        return Array(matches.sorted { $0.name < $1.name }.prefix(max(1, limit)))
    }

    public func suggestedShoppingItems(limit: Int) async throws -> [MiseShoppingItemRecord] {
        let sorted = shoppingStore.values.sorted { lhs, rhs in
            if lhs.isChecked != rhs.isChecked {
                return !lhs.isChecked
            }
            return lhs.name < rhs.name
        }
        return Array(sorted.prefix(max(1, limit)))
    }

    public func setShoppingItemChecked(
        id: String,
        checked: Bool?
    ) async throws -> (updated: MiseShoppingItemRecord, previousChecked: Bool) {
        guard var item = shoppingStore[id] else {
            throw MiseIntentError.shoppingItemNotFound(id)
        }
        let previous = item.isChecked
        item.isChecked = checked ?? !previous
        shoppingStore[id] = item
        return (updated: item, previousChecked: previous)
    }

    public func startCookSession(recipeID: String) async throws -> MiseCookSessionReceipt {
        guard let recipe = recipeStore[recipeID] else {
            throw MiseIntentError.recipeNotFound(recipeID)
        }
        return MiseCookSessionReceipt(
            sessionID: "0194f2c0-0000-7000-8000-\(UUID().uuidString.prefix(12).lowercased())",
            recipeID: recipe.id,
            recipeTitle: recipe.title,
            totalSteps: 6
        )
    }

    public func captureRecipeToInbox(content: String?, sourceURL: URL?) async throws -> MiseRecipeDraftReceipt {
        let trimmedText = content?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if trimmedText.isEmpty && sourceURL == nil {
            throw MiseIntentError.emptyInboxCapture
        }
        let previewSource = !trimmedText.isEmpty ? trimmedText : (sourceURL?.absoluteString ?? "Captured Recipe")
        let titlePreview = String(previewSource.prefix(64))
        let receipt = MiseRecipeDraftReceipt(
            draftID: "0194f2d0-0000-7000-8000-\(UUID().uuidString.prefix(12).lowercased())",
            titlePreview: titlePreview,
            requiresUserApproval: true
        )
        inboxDrafts.append(receipt)
        return receipt
    }

    public func controlCookingTimer(
        action: MiseTimerCommand,
        timerID: String?
    ) async throws -> MiseCookingTimerSnapshot {
        guard let current = activeTimer else {
            throw MiseIntentError.noActiveTimer
        }
        if let requestedID = timerID, !requestedID.isEmpty, requestedID != current.timerID {
            throw MiseIntentError.noActiveTimer
        }
        let nextState: MiseTimerState
        switch action {
        case .status:
            nextState = current.state
        case .pause:
            nextState = current.state == .running ? .paused : current.state
        case .resume:
            nextState = current.state == .paused ? .running : current.state
        }
        let updated = MiseCookingTimerSnapshot(
            timerID: current.timerID,
            label: current.label,
            remainingSeconds: current.remainingSeconds,
            state: nextState
        )
        activeTimer = updated
        return updated
    }

    // MARK: - Default Seed Data (Stable UUIDv7 Strings)

    public static func defaultRecipes() -> [MiseRecipeRecord] {
        [
            MiseRecipeRecord(
                id: "0194f100-0000-7000-8000-000000000001",
                title: "Tomato & Egg Stir-Fry",
                prepMinutes: 5,
                cookMinutes: 10,
                servings: 2,
                cuisine: "Home-Style Chinese"
            ),
            MiseRecipeRecord(
                id: "0194f100-0000-7000-8000-000000000002",
                title: "Miso Glazed Salmon",
                prepMinutes: 10,
                cookMinutes: 15,
                servings: 2,
                cuisine: "Japanese"
            ),
        ]
    }

    public static func defaultMealPlan() -> [MiseMealPlanRecord] {
        [
            MiseMealPlanRecord(
                id: "0194f200-0000-7000-8000-000000000001",
                recipeID: "0194f100-0000-7000-8000-000000000001",
                recipeTitle: "Tomato & Egg Stir-Fry",
                mealSlot: "dinner",
                scheduledDateISO: "2026-12-28",
                servings: 2
            ),
        ]
    }

    public static func defaultShoppingItems() -> [MiseShoppingItemRecord] {
        [
            MiseShoppingItemRecord(
                id: "0194f300-0000-7000-8000-000000000001",
                name: "Vine Tomatoes",
                quantityText: "4 pcs",
                aisleRawValue: "produce",
                isChecked: false
            ),
            MiseShoppingItemRecord(
                id: "0194f300-0000-7000-8000-000000000002",
                name: "Free-Range Eggs",
                quantityText: "6 pcs",
                aisleRawValue: "dairy",
                isChecked: false
            ),
        ]
    }

    public static func defaultTimer() -> MiseCookingTimerSnapshot {
        MiseCookingTimerSnapshot(
            timerID: "0194f400-0000-7000-8000-000000000001",
            label: "Simmer Broth",
            remainingSeconds: 480,
            state: .running
        )
    }
}

// MARK: - Concrete Dependency Wrapper for AppDependencyManager

/// Concrete `Sendable` wrapper registered in `AppDependencyManager.shared`.
/// Uses a lock-protected box so host apps can swap in the live Rust FFI bridge during startup
/// while intents invoked cold still fall back cleanly instead of trapping with `fatalError`.
public final class MiseIntentStore: @unchecked Sendable {
    public static let shared = MiseIntentStore()

    private let lock = NSLock()
    private var _bridge: any MiseIntentBridge

    public init(bridge: any MiseIntentBridge = MiseInMemoryIntentBridge()) {
        self._bridge = bridge
    }

    public var bridge: any MiseIntentBridge {
        lock.lock()
        defer { lock.unlock() }
        return _bridge
    }

    public func install(bridge: any MiseIntentBridge) {
        lock.lock()
        _bridge = bridge
        lock.unlock()
    }

    /// Call from `App.init()` / `application(_:didFinishLaunchingWithOptions:)` so every cold launch
    /// has `MiseIntentStore` registered in `AppDependencyManager.shared`.
    @available(iOS 16.0, macOS 13.0, *)
    public static func registerDependencies(bridge: (any MiseIntentBridge)? = nil) {
        if let bridge {
            shared.install(bridge: bridge)
        }
        AppDependencyManager.shared.add(dependency: shared)
    }
}
