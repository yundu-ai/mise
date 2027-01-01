import XCTest
@testable import MiseAppleKit

private final class DelayedNotifications: MiseTimerNotificationScheduler, @unchecked Sendable {
    let entered = XCTestExpectation(description: "first request entered")
    let release = AsyncStream<Void>.makeStream()
    private let lock = NSLock()
    private var pending: [String: String] = [:]

    private var removedDelivered = false
    var didRemoveDelivered: Bool { lock.withLock { removedDelivered } }
    let failWrite: Bool
    let waitForDenial: Bool

    init(waitForDenial: Bool = false, failWrite: Bool = false) {
        self.failWrite = failWrite
        self.waitForDenial = waitForDenial
    }

    func requestAuthorization() async -> Bool {
        guard waitForDenial else { return true }
        entered.fulfill()
        for await _ in release.stream { break }
        return false
    }

    func addNotificationRequest(
        identifier: String, title: String, body: String, afterSeconds: TimeInterval
    ) async throws {
        if body == "old" {
            entered.fulfill()
            for await _ in release.stream { break }
        }
        if failWrite { throw CocoaError(.fileWriteUnknown) }
        lock.withLock { pending[identifier] = body }
    }

    func removeNotifications(identifiers: [String]) {
        lock.withLock {
            removedDelivered = true
            for id in identifiers { pending.removeValue(forKey: id) }
        }
    }

    func body(_ id: String) -> String? {
        lock.withLock { pending["mise.timer." + id] }
    }
}

final class TimerNotificationTests: XCTestCase {
    @MainActor
    func testExpiryDuringAuthorizationOrWriteSuppressesLateOutcome() async throws {
        for scheduler in [
            DelayedNotifications(waitForDenial: true),
            DelayedNotifications(),
            DelayedNotifications(failWrite: true)
        ] {
            let capabilities = MiseAppleCapabilities(notificationScheduler: scheduler)
            let finished = expectation(description: "expired")
            capabilities.scheduleTimerNotification(timerId: "A", title: "old", fireAfterSecs: 0.1, onResult: {
                XCTAssertEqual($0, .cancelledBeforeDelivery)
                finished.fulfill()
            })
            await fulfillment(of: [scheduler.entered], timeout: 2)
            try await Task.sleep(for: .milliseconds(110))
            scheduler.release.continuation.finish()
            await fulfillment(of: [finished], timeout: 2)
            let expected = scheduler.waitForDenial || scheduler.failWrite ? nil : "old"
            XCTAssertEqual(scheduler.body("A"), expected)
            XCTAssertFalse(scheduler.didRemoveDelivered)
        }
    }

    @MainActor
    func testCancelDuringAuthorizationOrWriteDiscardsLateOutcome() async {
        for waitForDenial in [true, false] {
            let scheduler = DelayedNotifications(waitForDenial: waitForDenial)
            let capabilities = MiseAppleCapabilities(notificationScheduler: scheduler)
            let finished = expectation(description: "cancelled")
            capabilities.scheduleTimerNotification(timerId: "A", title: "old", fireAfterSecs: 90, onResult: {
                XCTAssertEqual($0, .cancelledBeforeDelivery)
                finished.fulfill()
            })
            await fulfillment(of: [scheduler.entered], timeout: 2)
            capabilities.cancelTimerNotification(timerId: "A")
            scheduler.release.continuation.finish()
            await fulfillment(of: [finished], timeout: 2)
            XCTAssertNil(scheduler.body("A"))
        }
    }

    @MainActor
    func testReplacingAnInFlightNotificationKeepsOnlyNewDeadline() async {
        let scheduler = DelayedNotifications()
        let capabilities = MiseAppleCapabilities(notificationScheduler: scheduler)
        let finished = expectation(description: "both outcomes")
        finished.expectedFulfillmentCount = 2
        capabilities.scheduleTimerNotification(timerId: "A", title: "old", fireAfterSecs: 120, onResult: {
            XCTAssertEqual($0, .cancelledBeforeDelivery)
            finished.fulfill()
        })
        await fulfillment(of: [scheduler.entered], timeout: 2)
        capabilities.scheduleTimerNotification(timerId: "A", title: "new", fireAfterSecs: 300, onResult: {
            XCTAssertEqual($0, .scheduled)
            finished.fulfill()
        })
        let other = expectation(description: "independent timer")
        capabilities.scheduleTimerNotification(timerId: "B", title: "other", fireAfterSecs: 90, onResult: {
            XCTAssertEqual($0, .scheduled)
            other.fulfill()
        })
        await fulfillment(of: [other], timeout: 2)
        scheduler.release.continuation.finish()
        await fulfillment(of: [finished], timeout: 2)
        XCTAssertEqual(scheduler.body("A"), "new")
        XCTAssertEqual(scheduler.body("B"), "other")
    }
}

extension TimerNotificationTests {
    func testSceneAndDelegateDeliverTheSameAlertOnlyOnce() throws {
        var router = MiseTimerNotificationRouter()
        let first = UUID()
        let second = UUID()
        let date = Date(timeIntervalSince1970: 100)
        XCTAssertNil(router.open(identifier: "other.\(first)", deliveredAt: date))
        XCTAssertNil(router.open(identifier: "mise.timer.bad", deliveredAt: date))
        let id = "mise.timer.\(first.uuidString.lowercased())"
        let link = try XCTUnwrap(router.open(identifier: id, deliveredAt: date))
        XCTAssertEqual(link.timerId, first.uuidString)
        XCTAssertEqual(link.platformEventPayload()["event"] as? String, "timer-open")
        XCTAssertNotNil(router.open(identifier: "mise.timer.\(second)", deliveredAt: date))
        XCTAssertNil(router.open(identifier: id, deliveredAt: date))
        XCTAssertNotNil(router.open(identifier: id, deliveredAt: date.addingTimeInterval(60)))
    }
}

extension TimerNotificationTests {
    func testActivityEndsWithoutAnExplicitStopOrForegroundCallback() async throws {
        let backend = ExpiryBackend()
        let coordinator = MiseTimerLiveActivityCoordinator(backend: backend)
        await coordinator.startOrUpdate(
            timerId: "done", recipeTitle: "汤", label: "煮沸",
            remainingSecs: 1, isPaused: false, now: Date().addingTimeInterval(-2)
        )
        for _ in 0..<100 {
            if await backend.ended == ["done"] { return }
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTFail("Activity remained visible past its deadline")
    }

    func testFailedActivityCreationStillSchedulesExpiry() async throws {
        let coordinator = MiseTimerLiveActivityCoordinator(backend: ExpiryBackend(failCreation: true))
        let timer = await coordinator.startOrUpdate(
            timerId: "done", recipeTitle: "汤", label: "煮沸",
            remainingSecs: 1, isPaused: false, now: Date().addingTimeInterval(-2)
        )
        XCTAssertFalse(timer.liveActivityActive)
        for _ in 0..<100 {
            if await coordinator.allActiveTimers().isEmpty { return }
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTFail("Fallback timer remained tracked past its deadline")
    }

    func testExpiryClearsFallbackWithoutLiveActivityAndKeepsPausedTimer() async {
        let coordinator = MiseTimerLiveActivityCoordinator()
        let now = Date()
        for id in ["due", "paused"] {
            await coordinator.startOrUpdate(
                timerId: id, recipeTitle: id, label: id,
                remainingSecs: 60, isPaused: id == "paused", now: now
            )
            await coordinator.recordNotificationOutcome(
                timerId: id, state: .deniedForegroundOnly(reason: "notifications_denied")
            )
        }
        await coordinator.expireDue(at: now.addingTimeInterval(60))
        let remaining = await coordinator.allActiveTimers()
        let expired = await coordinator.notificationState(for: "due")
        let paused = await coordinator.notificationState(for: "paused")
        XCTAssertEqual(remaining.map(\.descriptor.timerId), ["paused"])
        XCTAssertNil(expired)
        XCTAssertNotNil(paused)
        await coordinator.endAll()
    }

    func testExpiryEndsOnlyDueLiveActivitiesAndKeepsUpdatedDeadlines() async {
        let backend = ExpiryBackend()
        let coordinator = MiseTimerLiveActivityCoordinator(backend: backend)
        let now = Date()
        for (id, seconds, paused) in [("soup", 1, false), ("tea", 2, false),
                                      ("paused", 1, true), ("tea", 60, false)] {
            await coordinator.startOrUpdate(
                timerId: id, recipeTitle: id, label: id,
                remainingSecs: Double(seconds), isPaused: paused, now: now
            )
        }
        await coordinator.expireDue(at: now.addingTimeInterval(2))
        await coordinator.expireDue(at: now.addingTimeInterval(3))
        let remaining = await coordinator.allActiveTimers()
        let ended = await backend.ended
        XCTAssertEqual(ended, ["soup"])
        XCTAssertEqual(Set(remaining.map(\.descriptor.timerId)), ["tea", "paused"])
        await coordinator.endAll()
    }
}

private actor ExpiryBackend: MiseTimerLiveActivityBackend {
    private let failCreation: Bool
    init(failCreation: Bool = false) { self.failCreation = failCreation }

    private(set) var ended: [String] = []
    nonisolated func areActivitiesEnabled() -> Bool { true }
    func upsertActivity(descriptor: MiseTimerActivityDescriptor, state: MiseTimerActivityState) async throws {
        if failCreation { throw CocoaError(.featureUnsupported) }
    }
    func endActivity(timerId: String) async { ended.append(timerId) }
}

extension TimerNotificationTests {
    func testTickClockCarriesSubMillisecondTimeAcrossSleepAndImmediatePoll() {
        let start = ContinuousClock.now
        var clock = MiseTimerTickClock(start: start)
        var total: UInt64 = 0
        for i in 1...4_000 {
            total += clock.takeMilliseconds(at: start + .microseconds(249_750 * i))
        }
        XCTAssertEqual(total, 999_000)
        let resumed = start + .seconds(1_060)
        XCTAssertEqual(clock.takeMilliseconds(at: resumed), 61_000)
        XCTAssertEqual(clock.takeMilliseconds(at: resumed), 0)
        XCTAssertEqual(clock.takeMilliseconds(at: resumed + .milliseconds(250)), 250)
    }
}
