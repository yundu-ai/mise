// Thin ActivityKit bridge mirroring Rust `CookingTimer` state onto iOS Lock Screen & Dynamic Island.

import Foundation

#if os(iOS) && canImport(ActivityKit)
import ActivityKit

@available(iOS 16.2, *)
public struct MiseCookingTimerAttributes: ActivityAttributes {
    public struct ContentState: Codable, Hashable {
        public var label: String
        public var endDate: Date
        public var isPaused: Bool

        public init(label: String, endDate: Date, isPaused: Bool) {
            self.label = label
            self.endDate = endDate
            self.isPaused = isPaused
        }
    }

    public var timerId: String
    public var recipeTitle: String

    public init(timerId: String, recipeTitle: String) {
        self.timerId = timerId
        self.recipeTitle = recipeTitle
    }
}

@available(iOS 16.2, *)
public final class MiseTimerLiveActivityHost {
    public init() {}

    public func startOrUpdate(
        timerId: String,
        recipeTitle: String,
        label: String,
        remainingSecs: TimeInterval,
        isPaused: Bool
    ) async {
        guard ActivityAuthorizationInfo().areActivitiesEnabled else { return }
        let state = MiseCookingTimerAttributes.ContentState(
            label: label,
            endDate: Date().addingTimeInterval(max(1.0, remainingSecs)),
            isPaused: isPaused
        )
        if let existing = Activity<MiseCookingTimerAttributes>.activities.first(where: {
            $0.attributes.timerId == timerId
        }) {
            await existing.update(ActivityContent(state: state, staleDate: state.endDate))
            return
        }
        let attrs = MiseCookingTimerAttributes(timerId: timerId, recipeTitle: recipeTitle)
        _ = try? Activity<MiseCookingTimerAttributes>.request(
            attributes: attrs,
            content: ActivityContent(state: state, staleDate: state.endDate),
            pushType: nil
        )
    }

    public func end(timerId: String) async {
        for activity in Activity<MiseCookingTimerAttributes>.activities where activity.attributes.timerId == timerId {
            await activity.end(nil, dismissalPolicy: .immediate)
        }
    }
}
#endif
