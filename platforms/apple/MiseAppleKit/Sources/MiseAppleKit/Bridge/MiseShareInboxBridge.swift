// Thin Share Extension bridge forwarding external links, social text, or OCR text
// directly into Rust `MiseRuntime` (`inbox.submit`) as a pending `RecipeDraft`.

import Foundation

public struct MiseInboxSubmitReceipt: Decodable, Sendable {
    public let applied: Bool
    public let message: String?
}

private struct InboxBridgeEnvelope: Decodable {
    let ok: Bool
    let data: MiseInboxSubmitReceipt?
    let error: String?
}

/// Thin Apple Share Extension entry point forwarding shared content straight to SQLite `MiseRuntime`.
public final class MiseShareInboxBridge: Sendable {
    private let executeJson: MiseRustJsonExecutor

    public init(executeJson: @escaping MiseRustJsonExecutor) {
        self.executeJson = executeJson
    }

    public func submitSharedRecipe(
        rawPayload: String,
        sourceUrl: URL? = nil,
        sourceKind: String = "share_sheet"
    ) throws -> MiseInboxSubmitReceipt {
        var params: [String: Any] = [
            "raw_payload": rawPayload,
            "source_kind": sourceKind,
        ]
        if let sourceUrl {
            params["source_url"] = sourceUrl.absoluteString
        }
        let request: [String: Any] = ["op": "inbox.submit", "params": params]
        guard JSONSerialization.isValidJSONObject(request),
              let reqData = try? JSONSerialization.data(withJSONObject: request),
              let reqStr = String(data: reqData, encoding: .utf8)
        else {
            throw MiseRustBridgeError.encodingFailed
        }
        let rawReply = executeJson(reqStr)
        guard let replyData = rawReply.data(using: .utf8) else {
            throw MiseRustBridgeError.decodingFailed("non-utf8 reply")
        }
        let envelope = try JSONDecoder().decode(InboxBridgeEnvelope.self, from: replyData)
        if envelope.ok, let receipt = envelope.data {
            return receipt
        }
        throw MiseRustBridgeError.runtimeError(envelope.error ?? "inbox submit failed")
    }

    /// Drains all pending Share Extension items from `store` into Rust `MiseRuntime` (`inbox.submit`).
    /// Removes each queue file ONLY when `receipt.applied == true`; retains failed files for retry
    /// and prevents duplicate drafts on repeated scans.
    public func drainPendingInbox(
        from store: MisePendingInboxStore,
        removeFile: (URL) throws -> Void = { try FileManager.default.removeItem(at: $0) }
    ) -> MiseInboxDrainReport {
        store.drain(
            using: { record in
                let receipt = try self.submitSharedRecipe(
                    rawPayload: record.rawPayload,
                    sourceUrl: record.parsedSourceURL,
                    sourceKind: record.sourceKind
                )
                return receipt.applied
            },
            removeFile: removeFile
        )
    }
}
