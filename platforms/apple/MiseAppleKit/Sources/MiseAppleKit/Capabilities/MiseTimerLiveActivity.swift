// ActivityKit & cross-platform coordinator mirroring Rust `CookingTimer` state
// onto iOS Lock Screen & Dynamic Island with multi-timer isolation, deep-link
// routing (`mise://timer/<id>`), and notification-denied foreground fallback state.

import Foundation

// MARK: - Deep-Link Routing (`mise://timer/<timerId>?recipe=...&step=...`)

/// The scene connection and notification delegate can report the same delivery.
struct MiseTimerNotificationRouter {
    private var recent: [(id: UUID, date: Date)] = []

    mutating func open(identifier: String, deliveredAt: Date) -> MiseTimerDeepLink? {
        let prefix = "mise.timer."
        guard identifier.hasPrefix(prefix),
              let id = UUID(uuidString: String(identifier.dropFirst(prefix.count))),
              !recent.contains(where: { $0.id == id && $0.date == deliveredAt }) else { return nil }
        recent.append((id, deliveredAt))
        if recent.count > 32 { recent.removeFirst() }
        return MiseTimerDeepLink(timerId: id.uuidString)
    }
}

public struct MiseTimerDeepLink: Sendable, Equatable {
    public static let scheme = "mise"
    public static let host = "timer"

    public let timerId: String
    public let recipeId: String?
    public let stepIndex: Int?
    public let stepLabel: String?

    public init(
        timerId: String,
        recipeId: String? = nil,
        stepIndex: Int? = nil,
        stepLabel: String? = nil
    ) {
        self.timerId = timerId
        let trimmedRecipe = recipeId?.trimmingCharacters(in: .whitespacesAndNewlines)
        self.recipeId = (trimmedRecipe?.isEmpty == false) ? trimmedRecipe : nil
        self.stepIndex = stepIndex
        let trimmedStep = stepLabel?.trimmingCharacters(in: .whitespacesAndNewlines)
        self.stepLabel = (trimmedStep?.isEmpty == false) ? trimmedStep : nil
    }

    public var url: URL {
        var components = URLComponents()
        components.scheme = Self.scheme
        components.host = Self.host
        components.path = "/\(timerId)"
        var queryItems: [URLQueryItem] = []
        if let recipeId {
            queryItems.append(URLQueryItem(name: "recipe", value: recipeId))
        }
        if let stepIndex {
            queryItems.append(URLQueryItem(name: "step", value: String(stepIndex)))
        }
        if let stepLabel {
            queryItems.append(URLQueryItem(name: "step_label", value: stepLabel))
        }
        if !queryItems.isEmpty {
            components.queryItems = queryItems
        }
        return components.url ?? URL(string: "mise://timer/\(timerId)")!
    }

    public static func parse(_ url: URL) -> MiseTimerDeepLink? {
        guard let components = URLComponents(url: url, resolvingAgainstBaseURL: false),
              components.scheme?.lowercased() == Self.scheme,
              components.host?.lowercased() == Self.host
        else {
            return nil
        }
        let pathId = components.path
            .trimmingCharacters(in: CharacterSet(charactersIn: "/"))
            .trimmingCharacters(in: .whitespacesAndNewlines)
        guard !pathId.isEmpty else { return nil }

        let items = components.queryItems ?? []
        let recipeId = items.first(where: { $0.name == "recipe" })?.value
        let stepIndex = items.first(where: { $0.name == "step" })?.value.flatMap(Int.init)
        let stepLabel = items.first(where: { $0.name == "step_label" })?.value
        return MiseTimerDeepLink(
            timerId: pathId,
            recipeId: recipeId,
            stepIndex: stepIndex,
            stepLabel: stepLabel
        )
    }

    public func platformEventPayload() -> [String: Any] {
        var payload: [String: Any] = [
            "event": "timer-open",
            "timer_id": timerId,
        ]
        if let recipeId {
            payload["recipe_id"] = recipeId
        }
        if let stepIndex {
            payload["step_index"] = stepIndex
        }
        if let stepLabel {
            payload["step_label"] = stepLabel
        }
        return payload
    }

    public func platformEventJson() -> String {
        guard let data = try? JSONSerialization.data(
            withJSONObject: platformEventPayload(),
            options: [.sortedKeys]
        ),
            let text = String(data: data, encoding: .utf8)
        else {
            return #"{"event":"timer-open","timer_id":"\#(timerId)"}"#
        }
        return text
    }
}

// MARK: - Platform-Agnostic Live Activity State & Coordinator

public struct MiseTimerActivityDescriptor: Sendable, Equatable {
    public let timerId: String
    public let recipeId: String?
    public let recipeTitle: String
    public let stepIndex: Int?
    public let stepLabel: String
    public let deepLinkURL: URL

    public init(
        timerId: String,
        recipeId: String? = nil,
        recipeTitle: String,
        stepIndex: Int? = nil,
        stepLabel: String
    ) {
        self.timerId = timerId
        self.recipeId = recipeId
        self.recipeTitle = recipeTitle
        self.stepIndex = stepIndex
        self.stepLabel = stepLabel
        self.deepLinkURL = MiseTimerDeepLink(
            timerId: timerId,
            recipeId: recipeId,
            stepIndex: stepIndex,
            stepLabel: stepLabel
        ).url
    }
}

public struct MiseTimerActivityState: Codable, Hashable, Sendable {
    public let label: String
    public let stepLabel: String
    public let endDate: Date
    public let remainingSecs: TimeInterval
    public let isPaused: Bool

    public init(
        label: String,
        stepLabel: String,
        endDate: Date,
        remainingSecs: TimeInterval,
        isPaused: Bool
    ) {
        self.label = label
        self.stepLabel = stepLabel
        self.endDate = endDate
        self.remainingSecs = max(0, remainingSecs)
        self.isPaused = isPaused
    }
}

public enum MiseTimerNotificationFallbackState: Sendable, Equatable {
    case authorized
    case deniedForegroundOnly(reason: String)
    case failedForegroundOnly(reason: String)

    public var isBackgroundRestricted: Bool {
        switch self {
        case .authorized: return false
        case .deniedForegroundOnly, .failedForegroundOnly: return true
        }
    }
}

public struct MiseTrackedTimerActivity: Sendable, Equatable {
    public let descriptor: MiseTimerActivityDescriptor
    public let state: MiseTimerActivityState
    public let liveActivityActive: Bool
    public let backgroundAlertsRestricted: Bool

    public init(
        descriptor: MiseTimerActivityDescriptor,
        state: MiseTimerActivityState,
        liveActivityActive: Bool,
        backgroundAlertsRestricted: Bool
    ) {
        self.descriptor = descriptor
        self.state = state
        self.liveActivityActive = liveActivityActive
        self.backgroundAlertsRestricted = backgroundAlertsRestricted
    }
}

public protocol MiseTimerLiveActivityBackend: Sendable {
    func areActivitiesEnabled() -> Bool
    func upsertActivity(
        descriptor: MiseTimerActivityDescriptor,
        state: MiseTimerActivityState
    ) async throws
    func endActivity(timerId: String) async
}

public struct MiseNoopTimerLiveActivityBackend: MiseTimerLiveActivityBackend {
    public init() {}
    public func areActivitiesEnabled() -> Bool { false }
    public func upsertActivity(
        descriptor: MiseTimerActivityDescriptor,
        state: MiseTimerActivityState
    ) async throws {}
    public func endActivity(timerId: String) async {}
}

/// Manages concurrent `CookingTimer` Live Activities by `timerId`, preserving
/// distinct recipe/step metadata, deep-link URLs, and foreground fallback state
/// whenever system notification permission is denied.
public actor MiseTimerLiveActivityCoordinator {
    private let backend: any MiseTimerLiveActivityBackend
    private var expiryTask: Task<Void, Never>?
    private var pendingStarts: [String: UUID] = [:]
    private var tracked: [String: MiseTrackedTimerActivity] = [:]
    private var notificationStates: [String: MiseTimerNotificationFallbackState] = [:]
    private var backgroundAlertsRestricted = false

    public init(backend: any MiseTimerLiveActivityBackend = MiseNoopTimerLiveActivityBackend()) {
        self.backend = backend
    }

    @discardableResult
    public func startOrUpdate(
        timerId: String,
        recipeId: String? = nil,
        recipeTitle: String,
        stepIndex: Int? = nil,
        stepLabel: String? = nil,
        label: String,
        remainingSecs: TimeInterval,
        isPaused: Bool,
        now: Date = Date()
    ) async -> MiseTrackedTimerActivity {
        let resolvedStep = (stepLabel?.trimmingCharacters(in: .whitespacesAndNewlines)).flatMap {
            $0.isEmpty ? nil : $0
        } ?? label
        let clampedSecs = max(1.0, remainingSecs)
        let descriptor = MiseTimerActivityDescriptor(
            timerId: timerId,
            recipeId: recipeId,
            recipeTitle: recipeTitle,
            stepIndex: stepIndex,
            stepLabel: resolvedStep
        )
        let state = MiseTimerActivityState(
            label: label,
            stepLabel: resolvedStep,
            endDate: now.addingTimeInterval(clampedSecs),
            remainingSecs: clampedSecs,
            isPaused: isPaused
        )

        let request = UUID()
        pendingStarts[timerId] = request
        var liveActive = false
        if backend.areActivitiesEnabled() {
            do {
                try await backend.upsertActivity(descriptor: descriptor, state: state)
                liveActive = true
            } catch {
                liveActive = false
            }
        }

        // The actor can receive a cancellation or a newer start while ActivityKit is suspended.
        let current = pendingStarts[timerId] == request
        if current {
            pendingStarts.removeValue(forKey: timerId)
        } else if liveActive && pendingStarts[timerId] == nil && tracked[timerId] == nil {
            await backend.endActivity(timerId: timerId)
        }
        let restricted = notificationStates[timerId]?.isBackgroundRestricted ?? backgroundAlertsRestricted
        let snapshot = MiseTrackedTimerActivity(
            descriptor: descriptor,
            state: state,
            liveActivityActive: current && liveActive,
            backgroundAlertsRestricted: restricted
        )
        if current {
            tracked[timerId] = snapshot
            scheduleExpiry()
        }
        return snapshot
    }

    private func scheduleExpiry() {
        expiryTask?.cancel()
        expiryTask = nil
        guard let deadline = tracked.values.lazy.filter({
            $0.liveActivityActive && !$0.state.isPaused && self.pendingStarts[$0.descriptor.timerId] == nil
        }).map({ $0.state.endDate }).min() else { return }
        expiryTask = Task { [weak self] in
            do { try await Task.sleep(for: .seconds(max(0, deadline.timeIntervalSinceNow))) }
            catch { return }
            guard !Task.isCancelled else { return }
            await self?.expireDue(at: Date())
        }
    }

    func expireDue(at now: Date) async {
        let ids = tracked.compactMap { id, timer in
            timer.liveActivityActive && !timer.state.isPaused && timer.state.endDate <= now
                && pendingStarts[id] == nil ? id : nil
        }
        for id in ids {
            guard let timer = tracked[id], !timer.state.isPaused, timer.state.endDate <= now,
                  pendingStarts[id] == nil else { continue }
            tracked.removeValue(forKey: id)
            notificationStates.removeValue(forKey: id)
            await backend.endActivity(timerId: id)
        }
        scheduleExpiry()
    }

    public func end(timerId: String) async {
        pendingStarts.removeValue(forKey: timerId)
        tracked.removeValue(forKey: timerId)
        notificationStates.removeValue(forKey: timerId)
        scheduleExpiry()
        await backend.endActivity(timerId: timerId)
    }

    public func cancel(timerId: String) async {
        await end(timerId: timerId)
    }

    public func endAll() async {
        let ids = Set(tracked.keys).union(pendingStarts.keys)
        pendingStarts.removeAll()
        tracked.removeAll()
        scheduleExpiry()
        notificationStates.removeAll()
        for id in ids {
            await backend.endActivity(timerId: id)
        }
    }

    public func recordNotificationOutcome(
        timerId: String,
        state: MiseTimerNotificationFallbackState
    ) {
        notificationStates[timerId] = state
        backgroundAlertsRestricted = state.isBackgroundRestricted
        if let existing = tracked[timerId] {
            tracked[timerId] = MiseTrackedTimerActivity(
                descriptor: existing.descriptor,
                state: existing.state,
                liveActivityActive: existing.liveActivityActive,
                backgroundAlertsRestricted: state.isBackgroundRestricted
            )
        }
    }

    public func timer(id: String) -> MiseTrackedTimerActivity? {
        tracked[id]
    }

    public func allActiveTimers() -> [MiseTrackedTimerActivity] {
        tracked.values.sorted { lhs, rhs in
            if lhs.state.endDate != rhs.state.endDate {
                return lhs.state.endDate < rhs.state.endDate
            }
            return lhs.descriptor.timerId < rhs.descriptor.timerId
        }
    }

    public func isBackgroundAlertsRestricted() -> Bool {
        backgroundAlertsRestricted
    }

    public func notificationState(for timerId: String) -> MiseTimerNotificationFallbackState? {
        notificationStates[timerId]
    }

    public static func resolveDisplayFields(
        rawTitle: String,
        explicitRecipeTitle: String? = nil,
        explicitStepLabel: String? = nil
    ) -> (recipeTitle: String, stepLabel: String, label: String) {
        let trimmedRaw = rawTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        let explicitRecipe = explicitRecipeTitle?.trimmingCharacters(in: .whitespacesAndNewlines)
        let explicitStep = explicitStepLabel?.trimmingCharacters(in: .whitespacesAndNewlines)

        if let recipe = explicitRecipe, !recipe.isEmpty {
            let step = (explicitStep?.isEmpty == false) ? explicitStep! : (trimmedRaw.isEmpty ? recipe : trimmedRaw)
            return (recipeTitle: recipe, stepLabel: step, label: trimmedRaw.isEmpty ? step : trimmedRaw)
        }

        // Support composite titles like "Tomato & Egg · Simmer Broth" from Rust notifications.
        for separator in [" · ", " - ", " — "] {
            let parts = trimmedRaw.components(separatedBy: separator)
            if parts.count >= 2 {
                let recipe = parts[0].trimmingCharacters(in: .whitespacesAndNewlines)
                let step = parts.dropFirst().joined(separator: separator).trimmingCharacters(in: .whitespacesAndNewlines)
                if !recipe.isEmpty && !step.isEmpty {
                    let finalStep = (explicitStep?.isEmpty == false) ? explicitStep! : step
                    return (recipeTitle: recipe, stepLabel: finalStep, label: finalStep)
                }
            }
        }

        let fallbackLabel = trimmedRaw.isEmpty ? "Mise Timer" : trimmedRaw
        let finalStep = (explicitStep?.isEmpty == false) ? explicitStep! : fallbackLabel
        return (recipeTitle: "Mise", stepLabel: finalStep, label: fallbackLabel)
    }

    public static func formatCountdown(_ seconds: TimeInterval) -> String {
        let total = max(0, Int(seconds.rounded(.up)))
        let hours = total / 3600
        let minutes = (total % 3600) / 60
        let secs = total % 60
        if hours > 0 {
            return String(format: "%d:%02d:%02d", hours, minutes, secs)
        }
        return String(format: "%02d:%02d", minutes, secs)
    }
}

// MARK: - iOS 16.2+ ActivityKit Attributes & Live Backend

#if os(iOS) && canImport(ActivityKit)
import ActivityKit

@available(iOS 16.2, *)
public struct MiseCookingTimerAttributes: ActivityAttributes {
    public struct ContentState: Codable, Hashable {
        public var label: String
        public var stepLabel: String
        public var endDate: Date
        public var remainingSecs: TimeInterval
        public var isPaused: Bool

        public init(
            label: String,
            stepLabel: String? = nil,
            endDate: Date,
            remainingSecs: TimeInterval = 0,
            isPaused: Bool
        ) {
            self.label = label
            self.stepLabel = stepLabel ?? label
            self.endDate = endDate
            self.remainingSecs = max(0, remainingSecs)
            self.isPaused = isPaused
        }
    }

    public var timerId: String
    public var recipeId: String?
    public var recipeTitle: String
    public var stepIndex: Int?
    public var stepLabel: String
    public var deepLinkURL: URL

    public init(
        timerId: String,
        recipeId: String? = nil,
        recipeTitle: String,
        stepIndex: Int? = nil,
        stepLabel: String = "",
        deepLinkURL: URL? = nil
    ) {
        self.timerId = timerId
        self.recipeId = recipeId
        self.recipeTitle = recipeTitle
        self.stepIndex = stepIndex
        self.stepLabel = stepLabel
        self.deepLinkURL = deepLinkURL ?? MiseTimerDeepLink(
            timerId: timerId,
            recipeId: recipeId,
            stepIndex: stepIndex,
            stepLabel: stepLabel.isEmpty ? nil : stepLabel
        ).url
    }
}

@available(iOS 16.2, *)
public struct MiseActivityKitBackend: MiseTimerLiveActivityBackend {
    public init() {}

    /// A previous process may have been suspended or killed before its deadline.
    public static func dismissExpired(at now: Date = Date()) async {
        for activity in Activity<MiseCookingTimerAttributes>.activities {
            let state = activity.content.state
            if !state.isPaused && (state.endDate <= now || activity.activityState == .stale) {
                await activity.end(nil, dismissalPolicy: .immediate)
            }
        }
    }

    public func areActivitiesEnabled() -> Bool {
        ActivityAuthorizationInfo().areActivitiesEnabled
    }

    public func upsertActivity(
        descriptor: MiseTimerActivityDescriptor,
        state: MiseTimerActivityState
    ) async throws {
        let contentState = MiseCookingTimerAttributes.ContentState(
            label: state.label,
            stepLabel: state.stepLabel,
            endDate: state.endDate,
            remainingSecs: state.remainingSecs,
            isPaused: state.isPaused
        )
        let staleDate = state.isPaused ? nil : state.endDate
        let content = ActivityContent(state: contentState, staleDate: staleDate)

        if let existing = Activity<MiseCookingTimerAttributes>.activities.first(where: {
            $0.attributes.timerId == descriptor.timerId
        }) {
            await existing.update(content)
            return
        }

        let attrs = MiseCookingTimerAttributes(
            timerId: descriptor.timerId,
            recipeId: descriptor.recipeId,
            recipeTitle: descriptor.recipeTitle,
            stepIndex: descriptor.stepIndex,
            stepLabel: descriptor.stepLabel,
            deepLinkURL: descriptor.deepLinkURL
        )
        _ = try Activity<MiseCookingTimerAttributes>.request(
            attributes: attrs,
            content: content,
            pushType: nil
        )
    }

    public func endActivity(timerId: String) async {
        for activity in Activity<MiseCookingTimerAttributes>.activities
        where activity.attributes.timerId == timerId {
            await activity.end(nil, dismissalPolicy: .immediate)
        }
    }
}

@available(iOS 16.2, *)
public final class MiseTimerLiveActivityHost: Sendable {
    public let coordinator: MiseTimerLiveActivityCoordinator

    public init(coordinator: MiseTimerLiveActivityCoordinator = MiseTimerLiveActivityCoordinator(backend: MiseActivityKitBackend())) {
        self.coordinator = coordinator
    }

    @discardableResult
    public func startOrUpdate(
        timerId: String,
        recipeId: String? = nil,
        recipeTitle: String,
        stepIndex: Int? = nil,
        stepLabel: String? = nil,
        label: String,
        remainingSecs: TimeInterval,
        isPaused: Bool
    ) async -> MiseTrackedTimerActivity {
        await coordinator.startOrUpdate(
            timerId: timerId,
            recipeId: recipeId,
            recipeTitle: recipeTitle,
            stepIndex: stepIndex,
            stepLabel: stepLabel,
            label: label,
            remainingSecs: remainingSecs,
            isPaused: isPaused
        )
    }

    public func end(timerId: String) async {
        await coordinator.end(timerId: timerId)
    }

    public func cancel(timerId: String) async {
        await coordinator.cancel(timerId: timerId)
    }

    public func recordNotificationFallback(
        timerId: String,
        state: MiseTimerNotificationFallbackState
    ) async {
        await coordinator.recordNotificationOutcome(timerId: timerId, state: state)
    }
}
#endif
