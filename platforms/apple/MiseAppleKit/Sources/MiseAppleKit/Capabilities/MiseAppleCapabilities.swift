// Thin Apple OS capability bridge for Mise (keep-awake, scheduled timer notifications, photo picker).
// Note: Per project architecture boundary, these generic OS capabilities are designed to be upstreamed
// into the Ironside framework (`ironside-platform` / `platform-shells/ios`) as reusable platform APIs.

import EventKit
import Foundation
import StoreKit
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
        content.title = NSLocalizedString("Mise Timer Complete", bundle: .module, comment: "Timer alert title")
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

    /// Exports active `ShoppingList` lines into Apple Reminders for one-tap partner grocery runs.
    public func exportShoppingListToReminders(
        listTitle: String,
        items: [String],
        completion: @escaping (Result<Int, Error>) -> Void
    ) {
        let store = EKEventStore()
        let commit: () -> Void = {
            let calendar = store.defaultCalendarForNewReminders()
            var saved = 0
            for line in items {
                let reminder = EKReminder(eventStore: store)
                reminder.title = line
                reminder.notes = listTitle
                reminder.calendar = calendar
                do {
                    try store.save(reminder, commit: false)
                    saved += 1
                } catch {
                    completion(.failure(error))
                    return
                }
            }
            do {
                try store.commit()
                completion(.success(saved))
            } catch {
                completion(.failure(error))
            }
        }
        if #available(iOS 17.0, macOS 14.0, *) {
            store.requestFullAccessToReminders { granted, error in
                if let error { completion(.failure(error)); return }
                guard granted else {
                    completion(.failure(NSError(domain: "com.mise.reminders", code: 1)))
                    return
                }
                commit()
            }
        } else {
            store.requestAccess(to: .reminder) { granted, error in
                if let error { completion(.failure(error)); return }
                guard granted else {
                    completion(.failure(NSError(domain: "com.mise.reminders", code: 1)))
                    return
                }
                commit()
            }
        }
    }

    /// Evaluates active StoreKit 2 entitlements (including Apple Family Sharing) for Mise Pro.
    @available(iOS 15.0, macOS 12.0, *)
    public func checkMiseProEntitlement(proProductIds: Set<String>) async -> (isPro: Bool, familyShared: Bool) {
        for await result in Transaction.currentEntitlements {
            guard case .verified(let tx) = result else { continue }
            if proProductIds.contains(tx.productID), tx.revocationDate == nil {
                return (true, tx.ownershipType == .familyShared)
            }
        }
        return (false, false)
    }
}
