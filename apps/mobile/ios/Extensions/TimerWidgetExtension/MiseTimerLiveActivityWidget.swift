// Thin ActivityKit Widget Extension rendering Mise's live cooking countdown on iOS Lock Screen
// and Dynamic Island (100% ad-free, driven by Rust `CookingTimer` via `MiseTimerLiveActivityHost`).

#if os(iOS) && canImport(ActivityKit) && canImport(WidgetKit)
import ActivityKit
import MiseAppleKit
import SwiftUI
import WidgetKit

@available(iOS 16.2, *)
public struct MiseTimerLiveActivityWidget: Widget {
    public init() {}

    public var body: some WidgetConfiguration {
        ActivityConfiguration(for: MiseCookingTimerAttributes.self) { context in
            HStack(spacing: 12) {
                Image(systemName: "flame.fill")
                    .foregroundStyle(.orange)
                VStack(alignment: .leading, spacing: 2) {
                    Text(context.attributes.recipeTitle)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text(context.state.label)
                        .font(.subheadline.weight(.semibold))
                }
                Spacer()
                Text(timerInterval: Date()...context.state.endDate, countsDown: true)
                    .monospacedDigit()
                    .font(.title3.weight(.bold))
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 12)
        } dynamicIsland: { context in
            DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    Label(context.attributes.recipeTitle, systemImage: "flame.fill")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.orange)
                }
                DynamicIslandExpandedRegion(.trailing) {
                    Text(timerInterval: Date()...context.state.endDate, countsDown: true)
                        .monospacedDigit()
                        .font(.headline.weight(.bold))
                }
                DynamicIslandExpandedRegion(.bottom) {
                    Text(context.state.label)
                        .font(.subheadline)
                        .lineLimit(1)
                }
            } compactLeading: {
                Image(systemName: "timer")
                    .foregroundStyle(.orange)
            } compactTrailing: {
                Text(timerInterval: Date()...context.state.endDate, countsDown: true)
                    .monospacedDigit()
                    .font(.caption2.weight(.semibold))
            } minimal: {
                Image(systemName: "timer")
                    .foregroundStyle(.orange)
            }
        }
    }
}
#endif
