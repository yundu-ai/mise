// Thin Apple CloudKit Private Database adapter implementing Mise's SyncTransport boundary (ADR-0001),
// plus controlled-trigger & observability coordination for Ticket 12.
// Lives strictly on the Mise project side; core conflict resolution stays in Rust (mise-store).

import CloudKit
import CryptoKit
import Foundation

public struct MiseSyncFieldOpDTO: Codable, Sendable, Equatable {
    public let entityKind: String
    public let entityId: String
    public let parentId: String?
    public let field: String
    public let valueJson: String
    public let hlcPhysicalMs: Int64
    public let hlcLogical: UInt32
    public let hlcNodeId: String

    public init(
        entityKind: String,
        entityId: String,
        parentId: String?,
        field: String,
        valueJson: String,
        hlcPhysicalMs: Int64,
        hlcLogical: UInt32,
        hlcNodeId: String
    ) {
        self.entityKind = entityKind
        self.entityId = entityId
        self.parentId = parentId
        self.field = field
        self.valueJson = valueJson
        self.hlcPhysicalMs = hlcPhysicalMs
        self.hlcLogical = hlcLogical
        self.hlcNodeId = hlcNodeId
    }
}

public protocol MiseCloudSyncExchanger: Sendable {
    func exchangeBatch(_ batch: CloudBatch) async throws -> CloudReceipt
}

public final class CloudKitSyncTransport: @unchecked Sendable, MiseCloudSyncExchanger {
    private let container: CKContainer
    private let database: CKDatabase
    private let zoneID = CKRecordZone.ID(zoneName: "MisePrivateZone", ownerName: CKCurrentUserDefaultName)

    public init(containerIdentifier: String? = nil) {
        let container = containerIdentifier.map(CKContainer.init(identifier:)) ?? CKContainer.default()
        self.container = container
        self.database = container.privateCloudDatabase
    }

    public func ensureZone() async throws {
        let zone = CKRecordZone(zoneID: zoneID)
        let result = try await database.modifyRecordZones(saving: [zone], deleting: [])
        guard let saved = result.saveResults[zoneID] else { throw SyncError.incomplete }
        _ = try saved.get()
    }

    public func pushDeltas(_ ops: [MiseSyncFieldOpDTO]) async throws {
        guard !ops.isEmpty else { return }
        // An offline writer must never overwrite another device's newer HLC.
        var seen = Set<String>()
        let records: [CKRecord] = try ops.compactMap { op in
            let recordName = try op.recordName()
            guard seen.insert(recordName).inserted else { return nil }
            let recordID = CKRecord.ID(recordName: recordName, zoneID: zoneID)
            let record = CKRecord(recordType: "MiseFieldDelta", recordID: recordID)
            record["entityKind"] = op.entityKind as CKRecordValue
            record["entityId"] = op.entityId as CKRecordValue
            record["parentId"] = op.parentId as CKRecordValue?
            record["field"] = op.field as CKRecordValue
            record["valueJson"] = op.valueJson as CKRecordValue
            record["hlcPhysicalMs"] = op.hlcPhysicalMs as CKRecordValue
            record["hlcLogical"] = Int64(op.hlcLogical) as CKRecordValue
            record["hlcNodeId"] = op.hlcNodeId as CKRecordValue
            return record
        }
        for start in stride(from: 0, to: records.count, by: 100) {
            let page = Array(records[start..<min(start + 100, records.count)])
            let result = try await database.modifyRecords(saving: page, deleting: [], savePolicy: .allKeys)
            for record in page {
                guard let saved = result.saveResults[record.recordID] else { throw SyncError.incomplete }
                _ = try saved.get()
            }
        }
    }

    private enum SyncError: Error { case incomplete, accountChanged }

    private func accountID() async throws -> String {
        try await container.userRecordID().recordName
    }

    public func exchangeBatch(_ batch: CloudBatch) async throws -> CloudReceipt {
        try await exchange(batch)
    }

    // Replay the private zone from the start. Only Rust commits the merge and receipt.
    func exchange(_ batch: CloudBatch) async throws -> CloudReceipt {
        let account = try await accountID()
        guard batch.account == nil || batch.account == account else { throw SyncError.accountChanged }
        try await ensureZone()
        guard try await accountID() == account else { throw SyncError.accountChanged }
        try await pushDeltas(batch.ops)
        var token: CKServerChangeToken?
        var ops: [MiseSyncFieldOpDTO] = []
        while true {
            let page = try await database.recordZoneChanges(inZoneWith: zoneID, since: token)
            for result in page.modificationResultsByID.values {
                let record = try result.get().record
                guard record.recordType == "MiseFieldDelta" else { continue }
                let fields = record.allKeys().reduce(into: [String: Any]()) { $0[$1] = record[$1] }
                let data = try JSONSerialization.data(withJSONObject: fields)
                ops.append(try JSONDecoder().decode(MiseSyncFieldOpDTO.self, from: data))
            }
            guard page.moreComing else { break }
            token = page.changeToken
        }
        guard try await accountID() == account else { throw SyncError.accountChanged }
        return CloudReceipt(maxSeq: batch.maxSeq, account: account, ops: ops)
    }

    /// Uploads a content-addressed MediaAsset binary as a CKAsset separate from structured deltas (ADR-0005).
    public func uploadMedia(mediaId: String, fileURL: URL) async throws {
        let recordID = CKRecord.ID(recordName: "media:\(mediaId)", zoneID: zoneID)
        let record = CKRecord(recordType: "MiseMediaAsset", recordID: recordID)
        record["mediaId"] = mediaId as CKRecordValue
        record["payload"] = CKAsset(fileURL: fileURL)
        _ = try await database.save(record)
    }

    /// Lazily downloads a MediaAsset binary on demand when rendered or exported.
    public func downloadMedia(mediaId: String) async throws -> Data? {
        let recordID = CKRecord.ID(recordName: "media:\(mediaId)", zoneID: zoneID)
        do {
            let record = try await database.record(for: recordID)
            guard let asset = record["payload"] as? CKAsset, let url = asset.fileURL else {
                return nil
            }
            return try Data(contentsOf: url)
        } catch let error as CKError where error.code == .unknownItem {
            return nil
        }
    }
}

extension MiseSyncFieldOpDTO {
    func recordName() throws -> String {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        return try SHA256.hash(data: encoder.encode(self)).map { String(format: "%02x", $0) }.joined()
    }
}

public struct CloudBatch: Codable, Sendable, Equatable {
    public let maxSeq: Int64
    public let account: String?
    public let ops: [MiseSyncFieldOpDTO]

    public init(maxSeq: Int64, account: String?, ops: [MiseSyncFieldOpDTO]) {
        self.maxSeq = maxSeq
        self.account = account
        self.ops = ops
    }
}

public struct CloudReceipt: Encodable, Sendable, Equatable {
    public let event = "cloud-sync"
    public let ok = true
    public let maxSeq: Int64
    public let account: String
    public let ops: [MiseSyncFieldOpDTO]

    public init(maxSeq: Int64, account: String, ops: [MiseSyncFieldOpDTO]) {
        self.maxSeq = maxSeq
        self.account = account
        self.ops = ops
    }
}

// MARK: - Controlled Trigger & Observability Coordinator (Ticket 12)

public struct MiseCloudSyncConfiguration: Sendable, Equatable {
    public let isEnabled: Bool
    public let containerIdentifier: String?
    public let minAutoSyncInterval: TimeInterval
    public let retryBaseBackoff: TimeInterval
    public let maxRetryBackoff: TimeInterval

    public init(
        isEnabled: Bool,
        containerIdentifier: String? = nil,
        minAutoSyncInterval: TimeInterval = 30.0,
        retryBaseBackoff: TimeInterval = 15.0,
        maxRetryBackoff: TimeInterval = 300.0
    ) {
        self.isEnabled = isEnabled
        self.containerIdentifier = containerIdentifier
        self.minAutoSyncInterval = max(0, minAutoSyncInterval)
        self.retryBaseBackoff = max(0, retryBaseBackoff)
        self.maxRetryBackoff = max(retryBaseBackoff, maxRetryBackoff)
    }

    /// Resolves whether CloudKit sync is explicitly enabled.
    /// Keeps unverified CloudKit channels disabled in normal Release builds unless
    /// both `MiseCloudSyncEnabled = true` and a valid `iCloud.*` `MiseCloudContainer` are present.
    public static func resolve(
        infoDictionary: [String: Any]? = Bundle.main.infoDictionary,
        environment: [String: String] = ProcessInfo.processInfo.environment,
        isDebugBuild: Bool = _isDebugAssertConfiguration(),
        minAutoSyncInterval: TimeInterval = 30.0,
        retryBaseBackoff: TimeInterval = 15.0,
        maxRetryBackoff: TimeInterval = 300.0
    ) -> MiseCloudSyncConfiguration {
        let rawContainer = (infoDictionary?["MiseCloudContainer"] as? String)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let validContainer = (rawContainer?.hasPrefix("iCloud.") == true) ? rawContainer : nil
        let explicitPlistOptIn = (infoDictionary?["MiseCloudSyncEnabled"] as? Bool) == true
        let debugTestOptIn = isDebugBuild && environment["MISE_CLOUD_DEVICE_TEST"] == "1"
        let enabled = validContainer != nil && (explicitPlistOptIn || debugTestOptIn)
        return MiseCloudSyncConfiguration(
            isEnabled: enabled,
            containerIdentifier: validContainer,
            minAutoSyncInterval: minAutoSyncInterval,
            retryBaseBackoff: retryBaseBackoff,
            maxRetryBackoff: maxRetryBackoff
        )
    }
}

public enum MiseCloudSyncPhase: String, Codable, Sendable, Equatable {
    case disabled
    case idle
    case syncing
    case succeeded
    case failed
    case cancelled
}

public enum MiseCloudSyncTrigger: String, Sendable, Equatable {
    case launch
    case foreground
    case localWrite
    case manualRetry
}

public enum MiseCloudSyncTriggerOutcome: Sendable, Equatable {
    case skippedDisabled
    case skippedInFlight
    case skippedNoPendingChanges
    case throttled(retryAfter: TimeInterval)
    case succeeded(syncedOps: Int, remainingPending: Int)
    case cancelled
    case failed(message: String, consecutiveFailures: Int, retryAfter: TimeInterval)
}

public struct MiseCloudSyncSnapshot: Codable, Sendable, Equatable {
    public let isEnabled: Bool
    public let phase: MiseCloudSyncPhase
    public let lastSuccessAt: Date?
    public let lastAttemptAt: Date?
    public let pendingCount: Int
    public let consecutiveFailures: Int
    public let lastErrorMessage: String?
    public let nextRetryAt: Date?
    public let canRetry: Bool

    public init(
        isEnabled: Bool,
        phase: MiseCloudSyncPhase,
        lastSuccessAt: Date? = nil,
        lastAttemptAt: Date? = nil,
        pendingCount: Int = 0,
        consecutiveFailures: Int = 0,
        lastErrorMessage: String? = nil,
        nextRetryAt: Date? = nil,
        canRetry: Bool = false
    ) {
        self.isEnabled = isEnabled
        self.phase = phase
        self.lastSuccessAt = lastSuccessAt
        self.lastAttemptAt = lastAttemptAt
        self.pendingCount = max(0, pendingCount)
        self.consecutiveFailures = max(0, consecutiveFailures)
        self.lastErrorMessage = lastErrorMessage
        self.nextRetryAt = nextRetryAt
        self.canRetry = canRetry
    }
}

/// Coordinates throttled automatic CloudKit triggers (launch/foreground/localWrite),
/// immediate manual retry, and accurate observability (last success, pending count,
/// consecutive failure backoff, and retry eligibility) on top of Rust's SQLite outbox.
public actor MiseCloudSyncCoordinator {
    public let configuration: MiseCloudSyncConfiguration
    private let bridge: MiseRustSyncBridge
    private let exchangerFactory: @Sendable (String) -> any MiseCloudSyncExchanger
    private let now: @Sendable () -> Date
    private let onSnapshotChange: (@Sendable (MiseCloudSyncSnapshot) -> Void)?

    private var isSyncing = false
    private var phase: MiseCloudSyncPhase
    private var lastSuccessAt: Date?
    private var lastAttemptAt: Date?
    private var pendingCount: Int = 0
    private var consecutiveFailures: Int = 0
    private var lastErrorMessage: String?
    private var nextRetryAt: Date?
    private var lastAccount: String?

    public init(
        configuration: MiseCloudSyncConfiguration,
        bridge: MiseRustSyncBridge,
        exchanger: (any MiseCloudSyncExchanger)? = nil,
        now: @escaping @Sendable () -> Date = { Date() },
        onSnapshotChange: (@Sendable (MiseCloudSyncSnapshot) -> Void)? = nil
    ) {
        self.configuration = configuration
        self.bridge = bridge
        if let exchanger {
            self.exchangerFactory = { _ in exchanger }
        } else {
            self.exchangerFactory = { containerId in
                CloudKitSyncTransport(containerIdentifier: containerId)
            }
        }
        self.now = now
        self.onSnapshotChange = onSnapshotChange
        self.phase = configuration.isEnabled ? .idle : .disabled
    }

    public func snapshot() -> MiseCloudSyncSnapshot {
        MiseCloudSyncSnapshot(
            isEnabled: configuration.isEnabled,
            phase: phase,
            lastSuccessAt: lastSuccessAt,
            lastAttemptAt: lastAttemptAt,
            pendingCount: pendingCount,
            consecutiveFailures: consecutiveFailures,
            lastErrorMessage: lastErrorMessage,
            nextRetryAt: nextRetryAt,
            canRetry: configuration.isEnabled && !isSyncing && (phase == .failed || phase == .cancelled)
        )
    }

    @discardableResult
    public func refreshPendingCount() -> Int {
        if let count = try? bridge.pendingOutboxCount() {
            pendingCount = count
            emitSnapshot()
        }
        return pendingCount
    }

    public func recordExternalExchangeResult(
        ok: Bool,
        errorMessage: String? = nil,
        cancelled: Bool = false
    ) {
        let current = now()
        lastAttemptAt = current
        pendingCount = (try? bridge.pendingOutboxCount()) ?? pendingCount
        if ok {
            phase = .succeeded
            lastSuccessAt = current
            consecutiveFailures = 0
            lastErrorMessage = nil
            nextRetryAt = nil
        } else if cancelled {
            phase = .cancelled
            lastErrorMessage = errorMessage
        } else {
            consecutiveFailures += 1
            let backoff = computeBackoff(failures: consecutiveFailures)
            phase = .failed
            lastErrorMessage = errorMessage ?? "CloudKit sync failed"
            nextRetryAt = current.addingTimeInterval(backoff)
        }
        emitSnapshot()
    }

    @discardableResult
    public func trigger(
        _ reason: MiseCloudSyncTrigger,
        account: String? = nil
    ) async -> MiseCloudSyncTriggerOutcome {
        guard configuration.isEnabled, let containerId = configuration.containerIdentifier else {
            phase = .disabled
            emitSnapshot()
            return .skippedDisabled
        }

        if isSyncing {
            return .skippedInFlight
        }

        let currentTime = now()
        if reason != .manualRetry {
            var gateUntil: Date?
            if let lastAttemptAt, configuration.minAutoSyncInterval > 0 {
                gateUntil = lastAttemptAt.addingTimeInterval(configuration.minAutoSyncInterval)
            }
            if let nextRetryAt {
                gateUntil = gateUntil.map { max($0, nextRetryAt) } ?? nextRetryAt
            }
            if let gateUntil, currentTime < gateUntil {
                return .throttled(retryAfter: gateUntil.timeIntervalSince(currentTime))
            }
        }

        let outbox: MiseOutboxSnapshot
        do {
            outbox = try bridge.peekOutbox()
            pendingCount = outbox.ops.count
        } catch {
            consecutiveFailures += 1
            let backoff = computeBackoff(failures: consecutiveFailures)
            phase = .failed
            lastAttemptAt = currentTime
            lastErrorMessage = error.localizedDescription
            nextRetryAt = currentTime.addingTimeInterval(backoff)
            emitSnapshot()
            return .failed(
                message: error.localizedDescription,
                consecutiveFailures: consecutiveFailures,
                retryAfter: backoff
            )
        }

        if reason == .localWrite && outbox.ops.isEmpty {
            emitSnapshot()
            return .skippedNoPendingChanges
        }

        isSyncing = true
        phase = .syncing
        lastAttemptAt = currentTime
        emitSnapshot()
        defer {
            isSyncing = false
        }

        do {
            let exchanger = exchangerFactory(containerId)
            let batch = CloudBatch(
                maxSeq: outbox.maxSeq,
                account: account ?? lastAccount,
                ops: outbox.ops
            )
            let receipt = try await exchanger.exchangeBatch(batch)
            try bridge.commitCloud(
                maxSeq: receipt.maxSeq,
                account: receipt.account,
                ops: receipt.ops
            )
            lastAccount = receipt.account
            pendingCount = (try? bridge.pendingOutboxCount()) ?? 0
            lastSuccessAt = now()
            consecutiveFailures = 0
            lastErrorMessage = nil
            nextRetryAt = nil
            phase = .succeeded
            emitSnapshot()
            return .succeeded(syncedOps: receipt.ops.count, remainingPending: pendingCount)
        } catch is CancellationError {
            phase = .cancelled
            emitSnapshot()
            return .cancelled
        } catch {
            consecutiveFailures += 1
            let backoff = computeBackoff(failures: consecutiveFailures)
            phase = .failed
            lastErrorMessage = error.localizedDescription
            nextRetryAt = now().addingTimeInterval(backoff)
            pendingCount = (try? bridge.pendingOutboxCount()) ?? pendingCount
            emitSnapshot()
            return .failed(
                message: error.localizedDescription,
                consecutiveFailures: consecutiveFailures,
                retryAfter: backoff
            )
        }
    }

    private func computeBackoff(failures: Int) -> TimeInterval {
        let exponent = max(0, min(10, failures - 1))
        let raw = configuration.retryBaseBackoff * pow(2.0, Double(exponent))
        return min(configuration.maxRetryBackoff, raw)
    }

    private func emitSnapshot() {
        onSnapshotChange?(snapshot())
    }
}
