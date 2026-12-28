// Core AppEntity definitions, stable-raw-value AppEnum, batched EntityStringQueries,
// and CoreSpotlight IndexedEntity support for Mise 1.0.

import AppIntents
import Foundation

#if canImport(CoreSpotlight)
import CoreSpotlight
#endif

// MARK: - Stable Aisle AppEnum

/// Persisted by explicit raw string value — only ever append new cases; never rename raw values.
@available(iOS 16.0, macOS 13.0, *)
public enum AisleAppEnum: String, AppEnum, Sendable, Hashable, Codable {
    case produce = "produce"
    case dairy = "dairy"
    case meatSeafood = "meat_seafood"
    case pantry = "pantry"
    case bakery = "bakery"
    case frozen = "frozen"
    case spices = "spices"
    case beverages = "beverages"
    case other = "other"

    public static let typeDisplayRepresentation = TypeDisplayRepresentation(name: "Aisle")

    public static let caseDisplayRepresentations: [AisleAppEnum: DisplayRepresentation] = [
        .produce: DisplayRepresentation(title: "Produce", image: .init(systemName: "leaf")),
        .dairy: DisplayRepresentation(title: "Dairy & Eggs", image: .init(systemName: "carton")),
        .meatSeafood: DisplayRepresentation(title: "Meat & Seafood", image: .init(systemName: "fish")),
        .pantry: DisplayRepresentation(title: "Pantry", image: .init(systemName: "cabinet")),
        .bakery: DisplayRepresentation(title: "Bakery", image: .init(systemName: "birthday.cake")),
        .frozen: DisplayRepresentation(title: "Frozen", image: .init(systemName: "snowflake")),
        .spices: DisplayRepresentation(title: "Spices & Sauces", image: .init(systemName: "flame")),
        .beverages: DisplayRepresentation(title: "Beverages", image: .init(systemName: "cup.and.saucer")),
        .other: DisplayRepresentation(title: "Other", image: .init(systemName: "basket")),
    ]

    public static func from(rawValue: String) -> AisleAppEnum {
        AisleAppEnum(rawValue: rawValue) ?? .other
    }
}

// MARK: - RecipeEntity

@available(iOS 16.0, macOS 13.0, *)
public struct RecipeEntity: AppEntity, Sendable {
    public static let typeDisplayRepresentation = TypeDisplayRepresentation(name: "Recipe")
    public static let defaultQuery = RecipeEntityQuery()

    /// Stable Rust UUIDv7 string persisted across launches and synced devices.
    public let id: String

    @Property(title: "Title")
    public var title: String

    @Property(title: "Prep Minutes")
    public var prepMinutes: Int

    @Property(title: "Cook Minutes")
    public var cookMinutes: Int

    @Property(title: "Servings")
    public var servings: Int

    @Property(title: "Cuisine")
    public var cuisine: String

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

    public init(record: MiseRecipeRecord) {
        self.init(
            id: record.id,
            title: record.title,
            prepMinutes: record.prepMinutes,
            cookMinutes: record.cookMinutes,
            servings: record.servings,
            cuisine: record.cuisine
        )
    }

    public var displayRepresentation: DisplayRepresentation {
        let totalMinutes = prepMinutes + cookMinutes
        return DisplayRepresentation(
            title: "\(title)",
            subtitle: "\(totalMinutes) min · \(servings) servings",
            image: .init(systemName: "book.closed")
        )
    }
}

// MARK: - MealPlanEntryEntity

@available(iOS 16.0, macOS 13.0, *)
public struct MealPlanEntryEntity: AppEntity, Sendable {
    public static let typeDisplayRepresentation = TypeDisplayRepresentation(name: "Planned Meal")
    public static let defaultQuery = MealPlanEntryEntityQuery()

    /// Stable Rust UUIDv7 string.
    public let id: String

    @Property(title: "Recipe ID")
    public var recipeID: String

    @Property(title: "Recipe")
    public var recipeTitle: String

    @Property(title: "Meal Slot")
    public var mealSlot: String

    @Property(title: "Scheduled Date")
    public var scheduledDateISO: String

    @Property(title: "Servings")
    public var servings: Int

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

    public init(record: MiseMealPlanRecord) {
        self.init(
            id: record.id,
            recipeID: record.recipeID,
            recipeTitle: record.recipeTitle,
            mealSlot: record.mealSlot,
            scheduledDateISO: record.scheduledDateISO,
            servings: record.servings
        )
    }

    public var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(
            title: "\(recipeTitle)",
            subtitle: "\(mealSlot.capitalized) · \(scheduledDateISO)",
            image: .init(systemName: "fork.knife")
        )
    }
}

// MARK: - ShoppingItemEntity

@available(iOS 16.0, macOS 13.0, *)
public struct ShoppingItemEntity: AppEntity, Sendable {
    public static let typeDisplayRepresentation = TypeDisplayRepresentation(name: "Shopping Item")
    public static let defaultQuery = ShoppingItemEntityQuery()

    /// Stable Rust UUIDv7 string.
    public let id: String

    @Property(title: "Name")
    public var name: String

    @Property(title: "Quantity")
    public var quantityText: String

    @Property(title: "Aisle")
    public var aisle: AisleAppEnum

    @Property(title: "Checked")
    public var isChecked: Bool

    public init(
        id: String,
        name: String,
        quantityText: String,
        aisle: AisleAppEnum,
        isChecked: Bool
    ) {
        self.id = id
        self.name = name
        self.quantityText = quantityText
        self.aisle = aisle
        self.isChecked = isChecked
    }

    public init(record: MiseShoppingItemRecord) {
        self.init(
            id: record.id,
            name: record.name,
            quantityText: record.quantityText,
            aisle: AisleAppEnum.from(rawValue: record.aisleRawValue),
            isChecked: record.isChecked
        )
    }

    public var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(
            title: "\(name)",
            subtitle: "\(quantityText)",
            image: .init(systemName: isChecked ? "checkmark.circle.fill" : "circle")
        )
    }
}

// MARK: - Batched EntityStringQueries (No N+1)

@available(iOS 16.0, macOS 13.0, *)
public struct RecipeEntityQuery: EntityStringQuery, Sendable {
    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public func entities(for identifiers: [String]) async throws -> [RecipeEntity] {
        guard !identifiers.isEmpty else { return [] }
        let records = try await store.bridge.recipes(ids: identifiers)
        return records.map(RecipeEntity.init(record:))
    }

    public func entities(matching string: String) async throws -> [RecipeEntity] {
        let records = try await store.bridge.searchRecipes(matching: string, limit: 25)
        return records.map(RecipeEntity.init(record:))
    }

    public func suggestedEntities() async throws -> [RecipeEntity] {
        let records = try await store.bridge.suggestedRecipes(limit: 20)
        return records.map(RecipeEntity.init(record:))
    }
}

@available(iOS 16.0, macOS 13.0, *)
public struct MealPlanEntryEntityQuery: EntityStringQuery, Sendable {
    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public func entities(for identifiers: [String]) async throws -> [MealPlanEntryEntity] {
        guard !identifiers.isEmpty else { return [] }
        let records = try await store.bridge.mealPlanEntries(ids: identifiers)
        return records.map(MealPlanEntryEntity.init(record:))
    }

    public func entities(matching string: String) async throws -> [MealPlanEntryEntity] {
        let records = try await store.bridge.searchMealPlanEntries(matching: string, limit: 20)
        return records.map(MealPlanEntryEntity.init(record:))
    }

    public func suggestedEntities() async throws -> [MealPlanEntryEntity] {
        let records = try await store.bridge.tonightMealPlanEntries()
        return records.map(MealPlanEntryEntity.init(record:))
    }
}

@available(iOS 16.0, macOS 13.0, *)
public struct ShoppingItemEntityQuery: EntityStringQuery, Sendable {
    @Dependency(default: MiseIntentStore.shared)
    private var store: MiseIntentStore

    public init() {}

    public func entities(for identifiers: [String]) async throws -> [ShoppingItemEntity] {
        guard !identifiers.isEmpty else { return [] }
        let records = try await store.bridge.shoppingItems(ids: identifiers)
        return records.map(ShoppingItemEntity.init(record:))
    }

    public func entities(matching string: String) async throws -> [ShoppingItemEntity] {
        let records = try await store.bridge.searchShoppingItems(matching: string, limit: 30)
        return records.map(ShoppingItemEntity.init(record:))
    }

    public func suggestedEntities() async throws -> [ShoppingItemEntity] {
        let records = try await store.bridge.suggestedShoppingItems(limit: 25)
        return records.map(ShoppingItemEntity.init(record:))
    }
}

// MARK: - CoreSpotlight IndexedEntity Support (iOS 18+ / macOS 15+)

#if canImport(CoreSpotlight) && (os(iOS) || os(macOS))
@available(iOS 18.0, macOS 15.0, *)
extension RecipeEntity: IndexedEntity {
    public var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        attributes.title = title
        attributes.contentDescription = "\(cuisine) · \(prepMinutes + cookMinutes) min · \(servings) servings"
        attributes.keywords = [title, cuisine, "Mise", "Recipe"]
        return attributes
    }
}

@available(iOS 18.0, macOS 15.0, *)
extension MealPlanEntryEntity: IndexedEntity {
    public var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        attributes.title = recipeTitle
        attributes.contentDescription = "\(mealSlot.capitalized) planned for \(scheduledDateISO)"
        attributes.keywords = [recipeTitle, mealSlot, "Mise", "Meal Plan"]
        return attributes
    }
}

@available(iOS 18.0, macOS 15.0, *)
extension ShoppingItemEntity: IndexedEntity {
    public var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        attributes.title = name
        attributes.contentDescription = "\(quantityText) · \(aisle.rawValue)"
        attributes.keywords = [name, aisle.rawValue, "Mise", "Shopping List"]
        return attributes
    }
}

/// Helper for pushing and pruning Mise AppEntities in Spotlight.
@available(iOS 18.0, macOS 15.0, *)
public enum MiseSpotlightIndexer {
    public static func indexRecipes(_ recipes: [RecipeEntity]) async throws {
        guard !recipes.isEmpty else { return }
        try await CSSearchableIndex.default().indexAppEntities(recipes)
    }

    public static func deleteRecipes(ids: [String]) async throws {
        guard !ids.isEmpty else { return }
        try await CSSearchableIndex.default().deleteAppEntities(
            identifiedBy: ids,
            ofType: RecipeEntity.self
        )
    }

    public static func indexMealPlanEntries(_ entries: [MealPlanEntryEntity]) async throws {
        guard !entries.isEmpty else { return }
        try await CSSearchableIndex.default().indexAppEntities(entries)
    }

    public static func indexShoppingItems(_ items: [ShoppingItemEntity]) async throws {
        guard !items.isEmpty else { return }
        try await CSSearchableIndex.default().indexAppEntities(items)
    }
}
#endif
