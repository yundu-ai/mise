// Shared App Group queue (`PendingInbox/`) connecting the iOS Share Extension
// to the main Mise app with atomic writes, serialized draining, retry retention,
// and duplicate-submission protection. Only imports Foundation so the Share
// Extension target stays lightweight.

import Foundation

public enum MisePendingInboxSourceKind {
    public static let publicUrl = "public_url"
    public static let shareSheet = "share_sheet"
    public static let photoOcr = "photo_ocr"
    public static let textPaste = "text_paste"
}

public enum MisePendingInboxError: Error, Sendable, Equatable {
    case emptyPayload
    case unavailableContainer
}

public struct MisePendingInboxRecord: Codable, Sendable, Equatable {
    public let id: String
    public let rawPayload: String
    public let sourceUrl: String?
    public let sourceKind: String
    public let createdAtMs: Int64

    enum CodingKeys: String, CodingKey {
        case id
        case rawPayload = "raw_payload"
        case sourceUrl = "source_url"
        case sourceKind = "source_kind"
        case createdAtMs = "created_at_ms"
    }

    public init(
        id: String = UUID().uuidString,
        rawPayload: String,
        sourceUrl: String? = nil,
        sourceKind: String = MisePendingInboxSourceKind.shareSheet,
        createdAtMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000.0)
    ) {
        self.id = id
        self.rawPayload = rawPayload
        let trimmedUrl = sourceUrl?.trimmingCharacters(in: .whitespacesAndNewlines)
        self.sourceUrl = (trimmedUrl?.isEmpty == false) ? trimmedUrl : nil
        self.sourceKind = sourceKind.isEmpty ? MisePendingInboxSourceKind.shareSheet : sourceKind
        self.createdAtMs = createdAtMs
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let rawPayload = try container.decode(String.self, forKey: .rawPayload)
        let decodedId = try container.decodeIfPresent(String.self, forKey: .id) ?? ""
        let decodedUrl = try container.decodeIfPresent(String.self, forKey: .sourceUrl)
        let decodedKind = try container.decodeIfPresent(String.self, forKey: .sourceKind)
            ?? MisePendingInboxSourceKind.shareSheet
        let decodedCreatedAt = try container.decodeIfPresent(Int64.self, forKey: .createdAtMs) ?? 0
        self.init(
            id: decodedId,
            rawPayload: rawPayload,
            sourceUrl: decodedUrl,
            sourceKind: decodedKind,
            createdAtMs: decodedCreatedAt
        )
    }

    public var pasteText: String {
        guard let sourceUrl, !rawPayload.contains(sourceUrl) else { return rawPayload }
        return rawPayload + "\n" + sourceUrl
    }

    public func save(to store: MisePendingInboxStore?) throws {
        guard let store else { throw MisePendingInboxError.unavailableContainer }
        _ = try store.write(self)
    }

    public var parsedSourceURL: URL? {
        guard let sourceUrl, !sourceUrl.isEmpty else { return nil }
        return URL(string: sourceUrl)
    }

    func withFallbackId(_ fallbackId: String) -> MisePendingInboxRecord {
        if !id.isEmpty {
            return self
        }
        return MisePendingInboxRecord(
            id: fallbackId,
            rawPayload: rawPayload,
            sourceUrl: sourceUrl,
            sourceKind: sourceKind,
            createdAtMs: createdAtMs
        )
    }
}

public struct MiseInboxDrainReport: Sendable, Equatable {
    public let ingested: Int
    public let retainedForRetry: Int
    public let skippedDuplicates: Int
    public let invalidFiles: Int

    public init(
        ingested: Int = 0,
        retainedForRetry: Int = 0,
        skippedDuplicates: Int = 0,
        invalidFiles: Int = 0
    ) {
        self.ingested = ingested
        self.retainedForRetry = retainedForRetry
        self.skippedDuplicates = skippedDuplicates
        self.invalidFiles = invalidFiles
    }
}

/// File-backed PendingInbox queue stored under `<AppGroup>/PendingInbox`.
/// Safe to share across launch/foreground drains: serializes scanning, removes
/// queue files only after confirmed submission, retains files on failure for
/// retry, and suppresses duplicate ingestion if the same record is scanned twice.
public final class MisePendingInboxStore: @unchecked Sendable {
    public static let defaultAppGroupIdentifier = "group.com.mise.shared"
    public static let pendingDirectoryName = "PendingInbox"

    public let directoryURL: URL
    private let lock = NSLock()
    private var ingestedRecordIDs: Set<String> = []

    public init(directoryURL: URL) {
        self.directoryURL = directoryURL
    }

    public convenience init?(
        appGroupIdentifier: String = MisePendingInboxStore.defaultAppGroupIdentifier,
        fileManager: FileManager = .default
    ) {
        guard let container = fileManager.containerURL(
            forSecurityApplicationGroupIdentifier: appGroupIdentifier
        ) else {
            return nil
        }
        self.init(
            directoryURL: container.appendingPathComponent(
                Self.pendingDirectoryName,
                isDirectory: true
            )
        )
    }

    @discardableResult
    public func enqueue(
        rawPayload: String,
        sourceUrl: URL? = nil,
        sourceKind: String = MisePendingInboxSourceKind.shareSheet,
        id: String = UUID().uuidString,
        now: Date = Date()
    ) throws -> URL {
        let trimmed = rawPayload.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw MisePendingInboxError.emptyPayload
        }
        let createdAtMs = Int64(now.timeIntervalSince1970 * 1000.0)
        let record = MisePendingInboxRecord(
            id: id,
            rawPayload: trimmed,
            sourceUrl: sourceUrl?.absoluteString,
            sourceKind: sourceKind,
            createdAtMs: createdAtMs
        )
        return try write(record)
    }

    fileprivate func write(_ record: MisePendingInboxRecord) throws -> URL {
        guard !record.rawPayload.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw MisePendingInboxError.emptyPayload
        }
        try FileManager.default.createDirectory(at: directoryURL, withIntermediateDirectories: true)
        let createdAtMs = record.createdAtMs
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let data = try encoder.encode(record)
        let safeId = record.id.replacingOccurrences(of: "/", with: "_")
        let fileURL = directoryURL.appendingPathComponent("\(createdAtMs)-\(safeId).json")
        try data.write(to: fileURL, options: .atomic)
        return fileURL
    }

    public func pendingFiles() -> [URL] {
        let fm = FileManager.default
        guard let items = try? fm.contentsOfDirectory(
            at: directoryURL,
            includingPropertiesForKeys: nil,
            options: [.skipsHiddenFiles]
        ) else {
            return []
        }
        return items
            .filter { $0.pathExtension.lowercased() == "json" }
            .sorted { $0.lastPathComponent < $1.lastPathComponent }
    }

    public func pendingCount() -> Int {
        pendingFiles().count
    }

    public func readRecord(at fileURL: URL) throws -> MisePendingInboxRecord {
        let data = try Data(contentsOf: fileURL)
        let decoded = try JSONDecoder().decode(MisePendingInboxRecord.self, from: data)
        let fallbackId = fileURL.deletingPathExtension().lastPathComponent
        return decoded.withFallbackId(fallbackId)
    }

    /// Drains all pending JSON capture files in FIFO order.
    /// - Parameter submitter: Returns `true` ONLY when the runtime confirmed the item was applied.
    /// - Parameter removeFile: Injectable file removal closure (defaults to `FileManager.default.removeItem`).
    public func drain(
        using submitter: (MisePendingInboxRecord) throws -> Bool,
        removeFile: (URL) throws -> Void = { try FileManager.default.removeItem(at: $0) }
    ) -> MiseInboxDrainReport {
        lock.lock()
        defer { lock.unlock() }

        var ingested = 0
        var retainedForRetry = 0
        var skippedDuplicates = 0
        var invalidFiles = 0

        for file in pendingFiles() {
            guard let record = try? readRecord(at: file),
                  !record.rawPayload.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            else {
                invalidFiles += 1
                continue
            }

            if ingestedRecordIDs.contains(record.id) {
                try? removeFile(file)
                skippedDuplicates += 1
                continue
            }

            do {
                let applied = try submitter(record)
                if applied {
                    ingestedRecordIDs.insert(record.id)
                    try? removeFile(file)
                    ingested += 1
                } else {
                    retainedForRetry += 1
                }
            } catch {
                retainedForRetry += 1
            }
        }

        return MiseInboxDrainReport(
            ingested: ingested,
            retainedForRetry: retainedForRetry,
            skippedDuplicates: skippedDuplicates,
            invalidFiles: invalidFiles
        )
    }
}
