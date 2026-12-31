// WidgetBundle entry point hosting Mise's Lock Screen & Dynamic Island Live Activity timer.

#if os(iOS) && canImport(WidgetKit)
import SwiftUI
import WidgetKit

@main
struct MiseTimerWidgetBundle: WidgetBundle {
    var body: some Widget {
        if #available(iOS 16.2, *) {
            MiseTimerLiveActivityWidget()
        }
    }
}
#endif
