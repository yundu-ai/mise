// Thin ActivityKit Widget Extension rendering Mise's live cooking countdown on iOS Lock Screen
// and Dynamic Island (100% ad-free, driven by Rust `CookingTimer` via `MiseTimerLiveActivityHost`).

#if os(iOS) && canImport(ActivityKit) && canImport(WidgetKit)
import ActivityKit
#if canImport(MiseAppleKit)
import MiseAppleKit
#endif
import SwiftUI
import WidgetKit

@available(iOS 16.2, *)
public struct MiseTimerLiveActivityWidget: Widget {
    public init() {}

    public var body: some WidgetConfiguration {
        ActivityConfiguration(for: MiseCookingTimerAttributes.self) { context in
            HStack(spacing: 12) {
                Image(systemName: context.state.isPaused ? "pause.circle.fill" : "flame.fill")
                    .foregroundStyle(.orange)
                    .font(.title3)
                VStack(alignment: .leading, spacing: 2) {
                    Text(context.attributes.recipeTitle)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                    Text(context.state.stepLabel.isEmpty ? context.state.label : context.state.stepLabel)
                        .font(.subheadline.weight(.semibold))
                        .lineLimit(1)
                }
                Spacer(minLength: 8)
                countdownLabel(for: context.state)
                    .monospacedDigit()
                    .font(.title3.weight(.bold))
                    .frame(width: context.state.remainingSecs >= 3600 ? 90 : 62, alignment: .trailing)
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 12)
            .widgetURL(context.attributes.deepLinkURL)
        } dynamicIsland: { context in
            DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    Label(context.attributes.recipeTitle, systemImage: "flame.fill")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.orange)
                        .lineLimit(1)
                }
                DynamicIslandExpandedRegion(.trailing) {
                    countdownLabel(for: context.state)
                        .monospacedDigit()
                        .font(.headline.weight(.bold))
                        .frame(width: context.state.remainingSecs >= 3600 ? 80 : 54, alignment: .trailing)
                }
                DynamicIslandExpandedRegion(.bottom) {
                    HStack(spacing: 6) {
                        Text(context.state.stepLabel.isEmpty ? context.state.label : context.state.stepLabel)
                            .font(.subheadline)
                            .lineLimit(1)
                        Spacer(minLength: 4)
                        if context.state.isPaused {
                            Text("Paused")
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(.secondary)
                        }
                    }
                }
            } compactLeading: {
                Image(systemName: context.state.isPaused ? "pause.fill" : "timer")
                    .foregroundStyle(.orange)
            } compactTrailing: {
                countdownLabel(for: context.state)
                    .monospacedDigit()
                    .font(.system(size: 12, weight: .semibold, design: .rounded))
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
                    // A live timer otherwise expands to fill the entire trailing region.
                    .frame(width: context.state.remainingSecs >= 3600 ? 50 : 36)
            } minimal: {
                Image(systemName: context.state.isPaused ? "pause.fill" : "timer")
                    .foregroundStyle(.orange)
            }
            .widgetURL(context.attributes.deepLinkURL)
        }
    }

    @ViewBuilder
    private func countdownLabel(for state: MiseCookingTimerAttributes.ContentState) -> some View {
        let now = Date()
        if state.isPaused {
            Text(MiseTimerLiveActivityCoordinator.formatCountdown(state.remainingSecs))
                .foregroundStyle(.secondary)
        } else if state.endDate > now {
            Text(timerInterval: now...state.endDate, countsDown: true)
        } else {
            Text("00:00")
                .foregroundStyle(.orange)
        }
    }
}
#endif
