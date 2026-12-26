// Thin Apple OS capability bridge for Mise (keep-awake, scheduled timer notifications, photo picker).
// Note: Per project architecture boundary, these generic OS capabilities are designed to be upstreamed
// into the Ironside framework (`ironside-platform` / `platform-shells/ios`) as reusable platform APIs.

import Foundation
import UserNotifications

#if os(iOS)
import PhotosUI
import UIKit
#elseif os(macOS)
import AppKit
import IOKit.pwr_mgt
#endif

public final class MiseAppleCapabilities {
    #if os(macOS)
    private var sleepAssertionID: IOPMAssertionID = 0
    private var sleepAssertionActive = false
    #endif

    public init() {}

    public func setScreenKeepAwake(_ enabled: Bool) {
        #if os(iOS)
        DispatchQueue.main.async {
            UIApplication.shared.isIdleTimerDisabled = enabled
        }
        #elseif os(macOS)
        if enabled && !sleepAssertionActive {
            let reason = "Mise active CookSession" as CFString
            let result = IOPMAssertionCreateWithName(
                kIOPMAssertionTypeNoDisplaySleep as CFString,
                IOPMAssertionLevel(kIOPMAssertionLevelOn),
                reason,
                &sleepAssertionID
            )
            sleepAssertionActive = (result == kIOReturnSuccess)
        } else if !enabled && sleepAssertionActive {
            IOPMAssertionRelease(sleepAssertionID)
            sleepAssertionActive = false
        }
        #endif
    }

    public func scheduleTimerNotification(timerId: String, title: String, fireAfterSecs: TimeInterval) {
        let content = UNMutableNotificationContent()
        content.title = "Mise Timer Complete"
        content.body = title
        content.sound = .default

        let trigger = UNTimeIntervalNotificationTrigger(
            timeInterval: max(1.0, fireAfterSecs),
            repeats: false
        )
        let request = UNNotificationRequest(
            identifier: "mise.timer.\(timerId)",
            content: content,
            trigger: trigger
        )
        UNUserNotificationCenter.current().add(request)
    }

    public func cancelTimerNotification(timerId: String) {
        UNUserNotificationCenter.current().removePendingNotificationRequests(
            withIdentifiers: ["mise.timer.\(timerId)"]
        )
    }
}
