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

struct MiseTimerTickClock {
    private var anchor: ContinuousClock.Instant

    init(start: ContinuousClock.Instant = .now) {
        anchor = start
    }

    mutating func takeMilliseconds(at now: ContinuousClock.Instant) -> UInt64 {
        guard now > anchor else { return 0 }
        let delta = anchor.duration(to: now).components
        let milliseconds = delta.seconds * 1_000 + delta.attoseconds / 1_000_000_000_000_000
        // Keep the fractional millisecond for the next poll.
        anchor += .milliseconds(milliseconds)
        return UInt64(milliseconds)
    }
}

public enum MiseNotificationScheduleResult: Sendable, Equatable {
    case scheduled
    case deniedFallbackToForeground
    case failedFallbackToForeground(String)
    case cancelledBeforeDelivery
}

public protocol MiseTimerNotificationScheduler: Sendable {
    func requestAuthorization() async -> Bool
    func addNotificationRequest(
        identifier: String,
        title: String,
        body: String,
        afterSeconds: TimeInterval
    ) async throws
    func removeNotifications(identifiers: [String])
}

public struct MiseSystemNotificationScheduler: MiseTimerNotificationScheduler {
    public init() {}

    public func requestAuthorization() async -> Bool {
        (try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])) == true
    }

    public func addNotificationRequest(
        identifier: String,
        title: String,
        body: String,
        afterSeconds: TimeInterval
    ) async throws {
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        content.sound = .default
        let trigger = UNTimeIntervalNotificationTrigger(
            timeInterval: max(1, afterSeconds),
            repeats: false
        )
        let request = UNNotificationRequest(
            identifier: identifier,
            content: content,
            trigger: trigger
        )
        try await UNUserNotificationCenter.current().add(request)
    }

    public func removeNotifications(identifiers: [String]) {
        let center = UNUserNotificationCenter.current()
        center.removeDeliveredNotifications(withIdentifiers: identifiers)
        center.removePendingNotificationRequests(withIdentifiers: identifiers)
    }
}

public final class MiseAppleCapabilities {
    #if os(macOS)
    private var sleepAssertionID: IOPMAssertionID = 0
    private var sleepAssertionActive = false
    #endif

    private let notificationScheduler: any MiseTimerNotificationScheduler
    private var notificationWrites: [String: Task<Void, Never>] = [:]
    private var pendingAuthorizations: [String: UUID] = [:]

    public init(
        notificationScheduler: any MiseTimerNotificationScheduler = MiseSystemNotificationScheduler()
    ) {
        self.notificationScheduler = notificationScheduler
    }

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

    @MainActor public func scheduleTimerNotification(
        timerId: String,
        title: String,
        fireAfterSecs: TimeInterval,
        onFailure: @escaping () -> Void = {}
    ) {
        scheduleTimerNotification(
            timerId: timerId,
            title: title,
            fireAfterSecs: fireAfterSecs,
            onResult: { result in
                switch result {
                case .deniedFallbackToForeground, .failedFallbackToForeground:
                    onFailure()
                case .scheduled, .cancelledBeforeDelivery:
                    break
                }
            }
        )
    }

    @MainActor public func scheduleTimerNotification(
        timerId: String,
        title: String,
        fireAfterSecs: TimeInterval,
        onResult: @escaping @MainActor (MiseNotificationScheduleResult) -> Void
    ) {
        #if SWIFT_PACKAGE
        let locBundle: Bundle = .module
        #else
        let locBundle: Bundle = .main
        #endif
        let alertTitle = NSLocalizedString("Mise Timer Complete", bundle: locBundle, comment: "Timer alert title")
        let identifier = "mise.timer.\(timerId)"
        let scheduler = notificationScheduler
        let deadline = ContinuousClock.now + .seconds(fireAfterSecs)
        let token = UUID()
        pendingAuthorizations[timerId] = token

        Task { @MainActor in
            let granted = await scheduler.requestAuthorization()
            // A previous add may still be writing the same system identifier.
            await self.notificationWrites[timerId]?.value
            defer {
                if self.pendingAuthorizations[timerId] == token {
                    self.pendingAuthorizations.removeValue(forKey: timerId)
                }
            }
            guard self.pendingAuthorizations[timerId] == token, ContinuousClock.now < deadline else {
                onResult(.cancelledBeforeDelivery)
                return
            }
            guard granted else {
                onResult(.deniedFallbackToForeground)
                return
            }
            let write = Task { @MainActor in
                defer { self.notificationWrites.removeValue(forKey: timerId) }
                let remaining = ContinuousClock.now.duration(to: deadline).components
                let seconds = Double(remaining.seconds) + Double(remaining.attoseconds) / 1e18
                guard self.pendingAuthorizations[timerId] == token, seconds > 0 else {
                    onResult(.cancelledBeforeDelivery)
                    return
                }
                do {
                    try await scheduler.addNotificationRequest(
                        identifier: identifier,
                        title: alertTitle,
                        body: title,
                        afterSeconds: max(1, seconds)
                    )
                    guard self.pendingAuthorizations[timerId] == token else {
                        scheduler.removeNotifications(identifiers: [identifier])
                        onResult(.cancelledBeforeDelivery)
                        return
                    }
                    guard ContinuousClock.now < deadline else {
                        // A late completion can precede delivery of the valid lock-screen alert.
                        onResult(.cancelledBeforeDelivery)
                        return
                    }
                    onResult(.scheduled)
                } catch {
                    if self.pendingAuthorizations[timerId] == token, ContinuousClock.now < deadline {
                        onResult(.failedFallbackToForeground(error.localizedDescription))
                    } else {
                        onResult(.cancelledBeforeDelivery)
                    }
                }
            }
            self.notificationWrites[timerId] = write
            await write.value
        }
    }

    @MainActor public func cancelTimerNotification(timerId: String) {
        pendingAuthorizations.removeValue(forKey: timerId)
        notificationScheduler.removeNotifications(identifiers: ["mise.timer.\(timerId)"])
    }

    /// Exports active `ShoppingList` lines into Apple Reminders for one-tap partner grocery runs.
    public func exportShoppingListToReminders(
        listTitle: String,
        items: [String],
        completion: @escaping (Result<Int, Error>) -> Void
    ) {
        let store = EKEventStore()
        let commit: () -> Void = {
            guard let calendar = store.defaultCalendarForNewReminders() else { completion(.failure(NSError(domain: "com.mise.reminders", code: 2))); return }
            let filter = store.predicateForIncompleteReminders(
                withDueDateStarting: nil, ending: nil, calendars: [calendar]
            )
            store.fetchReminders(matching: filter) { reminders in
                guard let reminders else {
                    completion(.failure(NSError(domain: "com.mise.reminders", code: 3)))
                    return
                }
                var existing = Set(reminders.filter { $0.notes == listTitle }.compactMap { $0.title })
                do {
                    for line in items where existing.insert(line).inserted {
                        let reminder = EKReminder(eventStore: store)
                        reminder.title = line
                        reminder.notes = listTitle
                        reminder.calendar = calendar
                        try store.save(reminder, commit: false)
                    }
                    try store.commit()
                    completion(.success(items.count))
                } catch {
                    completion(.failure(error))
                }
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
            if proProductIds.contains(tx.productID), tx.revocationDate == nil, !tx.isUpgraded, (tx.expirationDate.map { $0 > Date() } ?? true) {
                return (true, tx.ownershipType == .familyShared)
            }
        }
        return (false, false)
    }

    /// Triggers subtle native tactile feedback for checklist toggles, step changes, and timer alerts.
    public func triggerHaptic(style: String) {
        #if os(iOS)
        DispatchQueue.main.async {
            switch style {
            case "success":
                UINotificationFeedbackGenerator().notificationOccurred(.success)
            case "warning":
                UINotificationFeedbackGenerator().notificationOccurred(.warning)
            case "selection":
                UISelectionFeedbackGenerator().selectionChanged()
            default:
                UIImpactFeedbackGenerator(style: .light).impactOccurred()
            }
        }
        #endif
    }

    /// Initiates a StoreKit 2 purchase flow for an Annual or Lifetime Mise Pro product.
    @available(iOS 15.0, macOS 12.0, *)
    public func purchasePro(productId: String) async throws -> (purchased: Bool, familyShared: Bool) {
        let products = try await Product.products(for: [productId])
        guard let product = products.first else {
            return (false, false)
        }
        let result = try await product.purchase()
        switch result {
        case .success(let verification):
            if case .verified(let tx) = verification {
                await tx.finish()
                return (true, tx.ownershipType == .familyShared)
            }
            return (false, false)
        case .userCancelled, .pending:
            return (false, false)
        @unknown default:
            return (false, false)
        }
    }

    /// Restores App Store purchases and re-evaluates active Mise Pro entitlements.
    @available(iOS 15.0, macOS 12.0, *)
    public func restorePurchases(proProductIds: Set<String>) async throws -> (isPro: Bool, familyShared: Bool) {
        try await AppStore.sync()
        return await checkMiseProEntitlement(proProductIds: proProductIds)
    }
}
