// Live Rust FFI bridge connecting Apple AppIntents and CloudKitSyncTransport directly
// to Mise's single-source-of-truth SQLite `MiseRuntime` via the JSON C-ABI seam.

import Foundation

public typealias MiseRustJsonExecutor = @Sendable (String) -> String

private struct BridgeEnvelope<T: Decodable>: Decodable {
    let ok: Bool
    let data: T?
    let error: String?
}

private struct ToggleShoppingReply: Decodable {
    let updated: MiseShoppingItemRecord
    let previousChecked: Bool
}

public struct MiseOutboxSnapshot: Decodable, Sendable, Equatable {
    public let maxSeq: Int64
    public let ops: [MiseSyncFieldOpDTO]

    public init(maxSeq: Int64, ops: [MiseSyncFieldOpDTO]) {
        self.maxSeq = maxSeq
        self.ops = ops
    }
}

private struct ApplyRemoteReply: Decodable {
    let applied: Int
}

private struct GenericBridgeAck: Decodable {
    let ok: Bool
    let error: String?
}

public enum MiseRustBridgeError: Error, Sendable {
    case encodingFailed
    case decodingFailed(String)
    case runtimeError(String)
}

/// Live `MiseIntentBridge` backed by Rust SQLite `MiseRuntime` (replaces `MiseInMemoryIntentBridge`).
public final class MiseRustIntentBridge: MiseIntentBridge, Sendable {
    private let executeJson: MiseRustJsonExecutor

    public init(executeJson: @escaping MiseRustJsonExecutor) {
        self.executeJson = executeJson
    }

    private func invoke<T: Decodable>(op: String, params: [String: Any] = [:]) throws -> T {
        let payload: [String: Any] = ["op": op, "params": params]
        guard JSONSerialization.isValidJSONObject(payload),
              let reqData = try? JSONSerialization.data(withJSONObject: payload),
              let reqString = String(data: reqData, encoding: .utf8)
        else {
            throw MiseRustBridgeError.encodingFailed
        }
        let rawReply = executeJson(reqString)
        guard let replyData = rawReply.data(using: .utf8) else {
            throw MiseRustBridgeError.decodingFailed("non-utf8 reply")
        }
        let envelope = try JSONDecoder().decode(BridgeEnvelope<T>.self, from: replyData)
        if envelope.ok, let data = envelope.data {
            return data
        }
        throw MiseRustBridgeError.runtimeError(envelope.error ?? "unknown runtime error")
    }

    public func recipes(ids: [String]) async throws -> [MiseRecipeRecord] {
        try invoke(op: "intents.recipes_by_ids", params: ["ids": ids])
    }

    public func searchRecipes(matching query: String, limit: Int) async throws -> [MiseRecipeRecord] {
        try invoke(op: "intents.search_recipes", params: ["query": query, "limit": limit])
    }

    public func suggestedRecipes(limit: Int) async throws -> [MiseRecipeRecord] {
        try invoke(op: "intents.suggested_recipes", params: ["limit": limit])
    }

    public func mealPlanEntries(ids: [String]) async throws -> [MiseMealPlanRecord] {
        try invoke(op: "intents.meal_plan_by_ids", params: ["ids": ids])
    }

    public func searchMealPlanEntries(matching query: String, limit: Int) async throws -> [MiseMealPlanRecord] {
        try invoke(op: "intents.search_meal_plan", params: ["query": query, "limit": limit])
    }

    public func tonightMealPlanEntries() async throws -> [MiseMealPlanRecord] {
        try invoke(op: "intents.tonight_meal_plan")
    }

    public func shoppingItems(ids: [String]) async throws -> [MiseShoppingItemRecord] {
        try invoke(op: "intents.shopping_by_ids", params: ["ids": ids])
    }

    public func searchShoppingItems(matching query: String, limit: Int) async throws -> [MiseShoppingItemRecord] {
        try invoke(op: "intents.search_shopping", params: ["query": query, "limit": limit])
    }

    public func suggestedShoppingItems(limit: Int) async throws -> [MiseShoppingItemRecord] {
        try invoke(op: "intents.suggested_shopping", params: ["limit": limit])
    }

    public func setShoppingItemChecked(
        id: String,
        checked: Bool?
    ) async throws -> (updated: MiseShoppingItemRecord, previousChecked: Bool) {
        var params: [String: Any] = ["id": id]
        if let checked {
            params["checked"] = checked
        }
        let reply: ToggleShoppingReply = try invoke(op: "intents.toggle_shopping_item", params: params)
        return (updated: reply.updated, previousChecked: reply.previousChecked)
    }

    public func startCookSession(recipeID: String) async throws -> MiseCookSessionReceipt {
        try invoke(op: "intents.start_cook_session", params: ["recipeID": recipeID])
    }

    public func captureRecipeToInbox(content: String?, sourceURL: URL?) async throws -> MiseRecipeDraftReceipt {
        var params: [String: Any] = [:]
        if let content {
            params["content"] = content
        }
        if let sourceURL {
            params["sourceURL"] = sourceURL.absoluteString
        }
        return try invoke(op: "intents.capture_to_inbox", params: params)
    }

    public func controlCookingTimer(
        action: MiseTimerCommand,
        timerID: String?
    ) async throws -> MiseCookingTimerSnapshot {
        var params: [String: Any] = ["action": action.rawValue]
        if let timerID {
            params["timerID"] = timerID
        }
        return try invoke(op: "intents.control_timer", params: params)
    }
}

/// Bridges `CloudKitSyncTransport` to Rust's HLC-LWW outbox while upholding push-first-ack-later (ADR-0004).
public final class MiseRustSyncBridge: Sendable {
    private let executeJson: MiseRustJsonExecutor

    public init(executeJson: @escaping MiseRustJsonExecutor) {
        self.executeJson = executeJson
    }

    /// Reads the current pending SQLite sync outbox without clearing it.
    public func peekOutbox() throws -> MiseOutboxSnapshot {
        let peekReq = #"{"op":"sync.peek_outbox","params":{}}"#
        guard let peekData = executeJson(peekReq).data(using: .utf8) else {
            throw MiseRustBridgeError.decodingFailed("invalid outbox reply")
        }
        let env = try JSONDecoder().decode(BridgeEnvelope<MiseOutboxSnapshot>.self, from: peekData)
        guard env.ok, let payload = env.data else {
            throw MiseRustBridgeError.runtimeError(env.error ?? "peek_outbox failed")
        }
        return payload
    }

    /// Returns the number of pending unacknowledged local mutations in Rust's SQLite outbox.
    public func pendingOutboxCount() throws -> Int {
        try peekOutbox().ops.count
    }

    /// Acknowledges outbox entries up to `maxSeq` after remote delivery is confirmed.
    public func ackOutbox(maxSeq: Int64) throws {
        let ackReq = "{\"op\":\"sync.ack_outbox\",\"params\":{\"maxSeq\":\(maxSeq)}}"
        guard let ackData = executeJson(ackReq).data(using: .utf8) else {
            throw MiseRustBridgeError.decodingFailed("invalid ack_outbox reply")
        }
        let env = try JSONDecoder().decode(GenericBridgeAck.self, from: ackData)
        guard env.ok else {
            throw MiseRustBridgeError.runtimeError(env.error ?? "ack_outbox failed")
        }
    }

    /// Atomically commits a CloudKit exchange receipt (acknowledging up to `maxSeq`,
    /// merging remote HLC-LWW deltas, and recording `CLOUD_ACCOUNT` / `CLOUD_TIME`) inside Rust SQLite.
    public func commitCloud(maxSeq: Int64, account: String, ops: [MiseSyncFieldOpDTO]) throws {
        let opsData = try JSONEncoder().encode(ops)
        let opsObject = try JSONSerialization.jsonObject(with: opsData)
        let payload: [String: Any] = [
            "op": "sync.commit_cloud",
            "params": [
                "maxSeq": maxSeq,
                "account": account,
                "ops": opsObject,
            ],
        ]
        guard JSONSerialization.isValidJSONObject(payload),
              let reqData = try? JSONSerialization.data(withJSONObject: payload),
              let reqStr = String(data: reqData, encoding: .utf8)
        else {
            throw MiseRustBridgeError.encodingFailed
        }
        guard let replyData = executeJson(reqStr).data(using: .utf8) else {
            throw MiseRustBridgeError.decodingFailed("invalid commit_cloud reply")
        }
        let env = try JSONDecoder().decode(GenericBridgeAck.self, from: replyData)
        guard env.ok else {
            throw MiseRustBridgeError.runtimeError(env.error ?? "commit_cloud failed")
        }
    }

    /// Pushes all pending Rust SQLite outbox deltas to CloudKit and acknowledges only after CloudKit confirms.
    public func pushPendingOutbox(using transport: CloudKitSyncTransport) async throws -> Int {
        let payload = try peekOutbox()
        guard !payload.ops.isEmpty else { return 0 }

        try await transport.ensureZone()
        try await transport.pushDeltas(payload.ops)
        try ackOutbox(maxSeq: payload.maxSeq)
        return payload.ops.count
    }

    /// Feeds pulled CloudKit deltas into Rust for deterministic field-level HLC-LWW merge.
    public func applyRemoteDeltas(_ ops: [MiseSyncFieldOpDTO]) throws -> Int {
        guard !ops.isEmpty else { return 0 }
        let opsData = try JSONEncoder().encode(ops)
        let opsJson = String(data: opsData, encoding: .utf8) ?? "[]"
        let req = "{\"op\":\"sync.apply_remote_ops\",\"params\":{\"ops\":\(opsJson)}}"
        guard let replyData = executeJson(req).data(using: .utf8) else {
            throw MiseRustBridgeError.decodingFailed("invalid apply_remote_ops reply")
        }
        let env = try JSONDecoder().decode(BridgeEnvelope<ApplyRemoteReply>.self, from: replyData)
        guard env.ok, let payload = env.data else {
            throw MiseRustBridgeError.runtimeError(env.error ?? "apply_remote_ops failed")
        }
        return payload.applied
    }
}
