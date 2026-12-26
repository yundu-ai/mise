// Thin Apple CloudKit Private Database adapter implementing Mise's SyncTransport boundary (ADR-0001).
// Lives strictly on the Mise project side; core conflict resolution stays in Rust (mise-store).

import CloudKit
import Foundation

public struct MiseSyncFieldOpDTO: Codable {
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
    private let database: CKDatabase
    private let zoneID = CKRecordZone.ID(zoneName: "MisePrivateZone", ownerName: CKCurrentUserDefaultName)

    public init(containerIdentifier: String? = nil) {
        let container = containerIdentifier.map(CKContainer.init(identifier:)) ?? CKContainer.default()
        self.database = container.privateCloudDatabase
    }

    public func ensureZone() async throws {
        let zone = CKRecordZone(zoneID: zoneID)
        _ = try await database.modifyRecordZones(saving: [zone], deleting: [])
    }

    public func pushDeltas(_ ops: [MiseSyncFieldOpDTO]) async throws {
        guard !ops.isEmpty else { return }
        let records: [CKRecord] = ops.map { op in
            let recordName = "\(op.entityKind):\(op.entityId):\(op.field)"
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
        _ = try await database.modifyRecords(saving: records, deleting: [], savePolicy: .allKeys)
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
