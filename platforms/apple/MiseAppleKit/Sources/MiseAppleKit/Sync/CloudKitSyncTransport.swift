// Thin Apple CloudKit Private Database adapter implementing Mise's SyncTransport boundary (ADR-0001).
// Lives strictly on the Mise project side; core conflict resolution stays in Rust (mise-store).

import CloudKit
import Foundation
import CryptoKit

public struct MiseSyncFieldOpDTO: Codable, Sendable, Equatable {
    public let entityKind: String
    public let entityId: String
    public let parentId: String?
    public let field: String
    public let valueJson: String
    public let hlcPhysicalMs: Int64
    public let hlcLogical: UInt32
    public let hlcNodeId: String
}

public final class CloudKitSyncTransport {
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

struct CloudBatch: Decodable {
    let maxSeq: Int64
    let account: String?
    let ops: [MiseSyncFieldOpDTO]
}

struct CloudReceipt: Encodable {
    let event = "cloud-sync"
    let ok = true
    let maxSeq: Int64
    let account: String
    let ops: [MiseSyncFieldOpDTO]
}
