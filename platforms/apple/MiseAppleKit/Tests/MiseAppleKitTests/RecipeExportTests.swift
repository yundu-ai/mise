import XCTest
@testable import MiseAppleKit

final class RecipeExportTests: XCTestCase {
    #if os(macOS)
    @MainActor
    func testMalformedRequestsReturnErrorsBeforePresentingSavePanel() async throws {
        var events: [String] = []
        let actions = PlatformActions { events.append($0) }
        for (format, data) in [("../md", "abc"), ("mise", "not base64"), ("md", ""), ("jsonld", "")] {
            actions.handle(["action": "export_recipe", "format": format, "data": data])
        }
        XCTAssertEqual(events.count, 4)
        for raw in events {
            let message = try JSONDecoder().decode([String: String].self, from: Data(raw.utf8))
            XCTAssertEqual(message, ["event": "recipe-export-error"])
        }
    }
    #endif

    func testConcurrentShareFilesKeepDistinctContentsUntilEachShareEnds() throws {
        let examples = [
            ("mise", "UEsDBA==", Data([0x50, 0x4b, 0x03, 0x04])),
            ("md", "# 葱油面", Data("# 葱油面".utf8)),
            ("jsonld", #"{"name":"汤"}"#, Data(#"{"name":"汤"}"#.utf8))
        ]
        for (format, input, expected) in examples {
            let recipe = try XCTUnwrap(RecipeExport(["format": format, "data": input]))
            let first = try TemporaryRecipeFile(recipe)
            var second: TemporaryRecipeFile? = try TemporaryRecipeFile(recipe)
            let secondURL = try XCTUnwrap(second?.url)
            XCTAssertNotEqual(first.url.deletingLastPathComponent(), secondURL.deletingLastPathComponent())
            XCTAssertEqual(secondURL.lastPathComponent, "Mise.\(format)")
            XCTAssertEqual(try Data(contentsOf: secondURL), expected)
            second = nil
            XCTAssertFalse(FileManager.default.fileExists(atPath: secondURL.deletingLastPathComponent().path))
            XCTAssertEqual(try Data(contentsOf: first.url), expected)
        }
    }
}
