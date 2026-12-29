// Thin iOS Share Extension host for 3-second external recipe capture (Xiaohongshu / WeChat / Safari).
// Forwards shared URLs, text, or Vision-OCR'd images directly to Rust `MiseRuntime` (`inbox.submit`)
// inside the shared App Group container (`group.com.mise.shared`).

import MiseAppleKit
import UIKit
import UniformTypeIdentifiers
import Vision

public final class MiseShareViewController: UIViewController {
    private let appGroupId = "group.com.mise.shared"

    public override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        extractAndForward()
    }

    private func extractAndForward() {
        guard let items = extensionContext?.inputItems as? [NSExtensionItem] else {
            finish()
            return
        }
        let providers = items.flatMap { $0.attachments ?? [] }
        if let urlProvider = providers.first(where: { $0.hasItemConformingToTypeIdentifier(UTType.url.identifier) }) {
            urlProvider.loadItem(forTypeIdentifier: UTType.url.identifier, options: nil) { [weak self] item, _ in
                if let url = item as? URL {
                    self?.deliver(payload: url.absoluteString, sourceUrl: url, sourceKind: "public_url")
                } else {
                    self?.finish()
                }
            }
            return
        }
        if let textProvider = providers.first(where: { $0.hasItemConformingToTypeIdentifier(UTType.plainText.identifier) }) {
            textProvider.loadItem(forTypeIdentifier: UTType.plainText.identifier, options: nil) { [weak self] item, _ in
                if let text = item as? String, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                    self?.deliver(payload: text, sourceUrl: nil, sourceKind: "share_sheet")
                } else {
                    self?.finish()
                }
            }
            return
        }
        if let imgProvider = providers.first(where: { $0.hasItemConformingToTypeIdentifier(UTType.image.identifier) }) {
            imgProvider.loadItem(forTypeIdentifier: UTType.image.identifier, options: nil) { [weak self] item, _ in
                self?.ocrAndDeliver(item: item)
            }
            return
        }
        finish()
    }

    private func ocrAndDeliver(item: NSSecureCoding?) {
        let image: UIImage?
        if let direct = item as? UIImage {
            image = direct
        } else if let url = item as? URL, let data = try? Data(contentsOf: url) {
            image = UIImage(data: data)
        } else {
            image = nil
        }
        guard let cgImage = image?.cgImage else {
            finish()
            return
        }
        let request = VNRecognizeTextRequest { [weak self] req, _ in
            let lines = (req.results as? [VNRecognizedTextObservation])?
                .compactMap { $0.topCandidates(1).first?.string } ?? []
            let text = lines.joined(separator: "\n")
            if !text.isEmpty {
                self?.deliver(payload: text, sourceUrl: nil, sourceKind: "photo_ocr")
            } else {
                self?.finish()
            }
        }
        request.recognitionLevel = .accurate
        request.recognitionLanguages = ["zh-Hans", "en-US"]
        try? VNImageRequestHandler(cgImage: cgImage, options: [:]).perform([request])
    }

    private func deliver(payload: String, sourceUrl: URL?, sourceKind: String) {
        if let container = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: appGroupId) {
            let pendingDir = container.appendingPathComponent("PendingInbox", isDirectory: true)
            try? FileManager.default.createDirectory(at: pendingDir, withIntermediateDirectories: true)
            let record: [String: Any] = [
                "raw_payload": payload,
                "source_url": sourceUrl?.absoluteString ?? "",
                "source_kind": sourceKind,
            ]
            if let data = try? JSONSerialization.data(withJSONObject: record) {
                let file = pendingDir.appendingPathComponent("\(UUID().uuidString).json")
                try? data.write(to: file, options: .atomic)
            }
        }
        finish()
    }

    private func finish() {
        DispatchQueue.main.async { [weak self] in
            self?.extensionContext?.completeRequest(returningItems: nil, completionHandler: nil)
        }
    }
}
