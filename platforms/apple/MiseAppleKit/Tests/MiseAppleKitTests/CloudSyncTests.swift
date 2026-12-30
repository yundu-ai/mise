import XCTest
@testable import MiseAppleKit

final class CloudSyncTests: XCTestCase {
    func testRetryAndConcurrentEdits() throws {
        let raw = #"{"maxSeq":8,"account":null,"ops":[{"entityKind":"shopping_item","entityId":"item","parentId":null,"field":"checked","valueJson":"true","hlcPhysicalMs":100,"hlcLogical":0,"hlcNodeId":"phone"}]}"#
        func decode(_ json: String) throws -> CloudBatch {
            try JSONDecoder().decode(CloudBatch.self, from: Data(json.utf8))
        }
        let batch = try decode(raw)
        let retry = try decode(raw)
        let concurrent = try decode(raw.replacingOccurrences(of: "phone", with: "mac"))
        XCTAssertEqual(try batch.ops[0].recordName(), try retry.ops[0].recordName())
        XCTAssertNotEqual(try batch.ops[0].recordName(), try concurrent.ops[0].recordName())

        let receipt = CloudReceipt(maxSeq: batch.maxSeq, account: "fixture", ops: batch.ops + concurrent.ops)
        let data = try JSONEncoder().encode(receipt)
        let json = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
        XCTAssertEqual(json["event"] as? String, "cloud-sync")
        XCTAssertEqual(json["ok"] as? Bool, true)
        let decoded = try JSONDecoder().decode(CloudBatch.self, from: data)
        XCTAssertEqual(decoded.maxSeq, 8)
        XCTAssertEqual(decoded.account, "fixture")
        XCTAssertEqual(decoded.ops, receipt.ops)
    }

    @MainActor
    func testUnavailableContainerReportsFailure() {
        let done = expectation(description: "failure callback")
        let actions = PlatformActions { message in
            let json = try? JSONSerialization.jsonObject(with: Data(message.utf8)) as? [String: Any]
            XCTAssertEqual(json?["event"] as? String, "cloud-sync")
            XCTAssertEqual(json?["ok"] as? Bool, false)
            done.fulfill()
        }
        actions.handle(["action": "cloud_sync", "batch": #"{"maxSeq":0,"ops":[]}"#])
        wait(for: [done], timeout: 5)
    }
}
