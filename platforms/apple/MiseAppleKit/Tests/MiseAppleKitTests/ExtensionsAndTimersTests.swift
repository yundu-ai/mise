import Foundation
import XCTest
@testable import MiseAppleKit

private actor MockLiveActivityBackend: MiseTimerLiveActivityBackend {
    private let enabled: Bool
    private(set) var upserted: [String: MiseTimerActivityState] = [:]
    private(set) var ended: [String] = []

    init(enabled: Bool = true) {
        self.enabled = enabled
    }

    nonisolated func areActivitiesEnabled() -> Bool {
        enabled
    }

    private var beforeStart: (@Sendable () async -> Void)?

    func onNextStart(_ action: @escaping @Sendable () async -> Void) {
        beforeStart = action
    }

    func upsertActivity(
        descriptor: MiseTimerActivityDescriptor,
        state: MiseTimerActivityState
    ) async throws {
        let action = beforeStart
        beforeStart = nil
        await action?()
        upserted[descriptor.timerId] = state
    }

    func endActivity(timerId: String) async {
        upserted.removeValue(forKey: timerId)
        ended.append(timerId)
    }

    func activeCount() -> Int {
        upserted.count
    }

    func endedIds() -> [String] {
        ended
    }
}

final class ExtensionsAndTimersTests: XCTestCase {
    func testShareRetainsSourceAcrossUnavailableContainerAndWriteFailure() throws {
        let record = MisePendingInboxRecord(
            rawPayload: "鱼丸汤", sourceUrl: "https://example.com/soup",
            sourceKind: MisePendingInboxSourceKind.publicUrl
        )
        XCTAssertThrowsError(try record.save(to: nil)) { error in
            XCTAssertEqual(error as? MisePendingInboxError, .unavailableContainer)
        }
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        try Data().write(to: dir)
        let store = MisePendingInboxStore(directoryURL: dir)
        XCTAssertThrowsError(try record.save(to: store))
        XCTAssertEqual(record.pasteText, "鱼丸汤\nhttps://example.com/soup")
        try FileManager.default.removeItem(at: dir)
        try record.save(to: store)
        try record.save(to: store)
        XCTAssertEqual(store.pendingCount(), 1)
        XCTAssertEqual(try store.readRecord(at: XCTUnwrap(store.pendingFiles().first)), record)
    }

    func testPendingInboxIngestsUrlTextAndOcrWithCleanupRetryAndDedup() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("mise-pending-inbox-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        let store = MisePendingInboxStore(directoryURL: dir)
        let urlFile = try store.enqueue(
            rawPayload: "https://example.com/recipes/noodles",
            sourceUrl: URL(string: "https://example.com/recipes/noodles"),
            sourceKind: MisePendingInboxSourceKind.publicUrl,
            id: "rec-url"
        )
        let textFile = try store.enqueue(
            rawPayload: "姜葱捞面\n面条 200g\n1. 煮面拌葱油",
            sourceKind: MisePendingInboxSourceKind.shareSheet,
            id: "rec-text"
        )
        let ocrFile = try store.enqueue(
            rawPayload: "番茄炒蛋\n鸡蛋 3个\n番茄 2个",
            sourceKind: MisePendingInboxSourceKind.photoOcr,
            id: "rec-ocr"
        )
        XCTAssertEqual(store.pendingCount(), 3)
        XCTAssertTrue(FileManager.default.fileExists(atPath: urlFile.path))
        XCTAssertTrue(FileManager.default.fileExists(atPath: textFile.path))
        XCTAssertTrue(FileManager.default.fileExists(atPath: ocrFile.path))

        // First drain: fail OCR item so it is retained for retry; URL & text succeed and are deleted.
        var submitted: [String] = []
        let first = store.drain { record in
            submitted.append("\(record.sourceKind):\(record.id)")
            return record.id != "rec-ocr"
        }
        XCTAssertEqual(first.ingested, 2)
        XCTAssertEqual(first.retainedForRetry, 1)
        XCTAssertEqual(first.skippedDuplicates, 0)
        XCTAssertEqual(store.pendingCount(), 1)
        XCTAssertFalse(FileManager.default.fileExists(atPath: urlFile.path))
        XCTAssertFalse(FileManager.default.fileExists(atPath: textFile.path))
        XCTAssertTrue(FileManager.default.fileExists(atPath: ocrFile.path))

        // Re-enqueue same ID as an already-ingested record to verify duplicate suppression on re-scan.
        try store.enqueue(
            rawPayload: "https://example.com/recipes/noodles",
            sourceUrl: URL(string: "https://example.com/recipes/noodles"),
            sourceKind: MisePendingInboxSourceKind.publicUrl,
            id: "rec-url"
        )

        // Second drain: OCR succeeds on retry, duplicate URL record is skipped and cleaned up.
        let second = store.drain { record in
            submitted.append("retry:\(record.id)")
            return true
        }
        XCTAssertEqual(second.ingested, 1)
        XCTAssertEqual(second.retainedForRetry, 0)
        XCTAssertEqual(second.skippedDuplicates, 1)
        XCTAssertEqual(store.pendingCount(), 0)
        XCTAssertTrue(submitted.contains("retry:rec-ocr"))
        XCTAssertFalse(submitted.contains("retry:rec-url"))
    }

    func testCancellationDuringStartDoesNotRestoreLiveActivity() async {
        for cancelAll in [false, true] {
            let backend = MockLiveActivityBackend()
            let coordinator = MiseTimerLiveActivityCoordinator(backend: backend)
            await backend.onNextStart {
                if cancelAll {
                    await coordinator.endAll()
                } else {
                    await coordinator.cancel(timerId: "soup")
                }
            }
            let result = await coordinator.startOrUpdate(
                timerId: "soup", recipeTitle: "汤", label: "煮沸",
                remainingSecs: 60, isPaused: false
            )
            let tracked = await coordinator.timer(id: "soup")
            let active = await backend.activeCount()
            XCTAssertFalse(result.liveActivityActive)
            XCTAssertNil(tracked)
            XCTAssertEqual(active, 0)
        }
    }

    func testConcurrentTimersDeepLinksAndNotificationDeniedFallback() async {
        let backend = MockLiveActivityBackend(enabled: true)
        let coordinator = MiseTimerLiveActivityCoordinator(backend: backend)

        let t1 = await coordinator.startOrUpdate(
            timerId: "timer-soup",
            recipeId: "recipe-beef",
            recipeTitle: "清炖白萝卜牛腩",
            stepIndex: 1,
            stepLabel: "小火慢炖",
            label: "小火慢炖",
            remainingSecs: 900,
            isPaused: false
        )
        let t2 = await coordinator.startOrUpdate(
            timerId: "timer-oil",
            recipeId: "recipe-noodles",
            recipeTitle: "姜葱捞面",
            stepIndex: 0,
            stepLabel: "小火熬葱油",
            label: "小火熬葱油",
            remainingSecs: 300,
            isPaused: false
        )

        XCTAssertTrue(t1.liveActivityActive)
        XCTAssertTrue(t2.liveActivityActive)
        let activeCount = await backend.activeCount()
        XCTAssertEqual(activeCount, 2)

        // Verify deep-link URL round-trip and platform event JSON payload.
        let parsed = MiseTimerDeepLink.parse(t1.descriptor.deepLinkURL)
        XCTAssertEqual(parsed?.timerId, "timer-soup")
        XCTAssertEqual(parsed?.recipeId, "recipe-beef")
        XCTAssertEqual(parsed?.stepIndex, 1)
        XCTAssertEqual(parsed?.stepLabel, "小火慢炖")
        XCTAssertTrue(parsed?.platformEventJson().contains("\"event\":\"timer-open\"") == true)

        // Simulate notification permission denied: foreground timers remain tracked and flagged.
        await coordinator.recordNotificationOutcome(
            timerId: "timer-oil",
            state: .deniedForegroundOnly(reason: "notifications_denied")
        )
        let restricted = await coordinator.isBackgroundAlertsRestricted()
        XCTAssertTrue(restricted)
        let oilState = await coordinator.timer(id: "timer-oil")
        XCTAssertEqual(oilState?.backgroundAlertsRestricted, true)

        // Cancelling one timer leaves the other concurrent timer intact.
        await coordinator.cancel(timerId: "timer-oil")
        let remaining = await coordinator.allActiveTimers()
        XCTAssertEqual(remaining.map(\.descriptor.timerId), ["timer-soup"])
        let endedIds = await backend.endedIds()
        XCTAssertEqual(endedIds, ["timer-oil"])
    }
}
