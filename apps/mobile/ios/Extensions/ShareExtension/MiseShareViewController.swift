// Thin iOS Share Extension host for 3-second external recipe capture (Xiaohongshu / WeChat / Safari / Photos).
// Atomically writes shared URLs, plain text, or Vision-OCR'd images into the shared App Group
// `PendingInbox/` queue (`group.com.mise.shared`) so the main app ingests them via Rust `inbox.submit`.

#if canImport(MiseAppleKit)
import MiseAppleKit
#endif
import UIKit
import UniformTypeIdentifiers
import Vision

public final class MiseShareViewController: UIViewController {
    private let appGroupId = MisePendingInboxStore.defaultAppGroupIdentifier
    private let finishLock = NSLock()
    private var didFinish = false

    private let statusLabel = UILabel()
    private let spinner = UIActivityIndicatorView(style: .medium)

    public override func viewDidLoad() {
        super.viewDidLoad()
        configureStatusOverlay()
        extractAndForward()
    }

    private func configureStatusOverlay() {
        view.backgroundColor = UIColor.systemBackground.withAlphaComponent(0.92)
        spinner.translatesAutoresizingMaskIntoConstraints = false
        spinner.startAnimating()

        statusLabel.translatesAutoresizingMaskIntoConstraints = false
        statusLabel.font = .preferredFont(forTextStyle: .subheadline)
        statusLabel.textColor = .secondaryLabel
        statusLabel.textAlignment = .center
        statusLabel.text = isChinesePreferred() ? "正在收录到 Mise 收件箱…" : "Saving to Mise Inbox…"

        let stack = UIStackView(arrangedSubviews: [spinner, statusLabel])
        stack.axis = .vertical
        stack.alignment = .center
        stack.spacing = 10
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            stack.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            stack.leadingAnchor.constraint(greaterThanOrEqualTo: view.leadingAnchor, constant: 24),
            stack.trailingAnchor.constraint(lessThanOrEqualTo: view.trailingAnchor, constant: -24),
        ])
    }

    private func isChinesePreferred() -> Bool {
        Locale.preferredLanguages.first?.lowercased().hasPrefix("zh") == true
    }

    private func extractAndForward() {
        guard let items = extensionContext?.inputItems as? [NSExtensionItem] else {
            finish()
            return
        }
        let providers = items.flatMap { $0.attachments ?? [] }
        let contextText = items
            .compactMap { $0.attributedContentText?.string.trimmingCharacters(in: .whitespacesAndNewlines) }
            .first(where: { !$0.isEmpty })

        // 1. Prefer web URLs (excluding local image/file URLs so Photos shares run OCR instead).
        if let urlProvider = providers.first(where: { provider in
            provider.hasItemConformingToTypeIdentifier(UTType.url.identifier)
                && !provider.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier)
                && !provider.hasItemConformingToTypeIdentifier(UTType.image.identifier)
        }) {
            loadWebURL(from: urlProvider, fallbackText: contextText, remainingProviders: providers)
            return
        }

        // 2. Handle shared images (including file-backed screenshots from Photos) with on-device Vision OCR.
        if let imgProvider = providers.first(where: {
            $0.hasItemConformingToTypeIdentifier(UTType.image.identifier)
        }) {
            imgProvider.loadItem(forTypeIdentifier: UTType.image.identifier, options: nil) { [weak self] item, _ in
                self?.ocrAndDeliver(item: item)
            }
            return
        }

        // 3. Handle plain text captures (also detecting bare http/https URLs pasted/shared as text).
        if let textProvider = providers.first(where: {
            $0.hasItemConformingToTypeIdentifier(UTType.plainText.identifier)
                || $0.hasItemConformingToTypeIdentifier(UTType.text.identifier)
        }) {
            let typeId = textProvider.hasItemConformingToTypeIdentifier(UTType.plainText.identifier)
                ? UTType.plainText.identifier
                : UTType.text.identifier
            textProvider.loadItem(forTypeIdentifier: typeId, options: nil) { [weak self] item, _ in
                guard let self else { return }
                let text = self.extractText(from: item) ?? contextText ?? ""
                self.deliverTextOrURL(text)
            }
            return
        }

        // 4. Fallback for generic URL providers (e.g. apps that tag a web URL alongside fileURL).
        if let genericUrlProvider = providers.first(where: {
            $0.hasItemConformingToTypeIdentifier(UTType.url.identifier)
        }) {
            loadWebURL(from: genericUrlProvider, fallbackText: contextText, remainingProviders: providers)
            return
        }

        if let contextText {
            deliverTextOrURL(contextText)
            return
        }

        finish()
    }

    private func loadWebURL(
        from urlProvider: NSItemProvider,
        fallbackText: String?,
        remainingProviders: [NSItemProvider]
    ) {
        urlProvider.loadItem(forTypeIdentifier: UTType.url.identifier, options: nil) { [weak self] item, _ in
            guard let self else { return }
            let url = (item as? URL) ?? (item as? String).flatMap(URL.init(string:))
            guard let url else {
                if let fallbackText {
                    self.deliverTextOrURL(fallbackText)
                } else {
                    self.finish()
                }
                return
            }

            // If a local file URL actually points to an image, run OCR instead of queuing a file:// path.
            if url.isFileURL {
                self.ocrAndDeliver(item: url as NSURL)
                return
            }

            let isWeb = ["http", "https"].contains(url.scheme?.lowercased() ?? "")
            guard isWeb else {
                self.finish()
                return
            }

            if let fallbackText, !fallbackText.isEmpty {
                self.deliver(
                    payload: fallbackText,
                    sourceUrl: url,
                    sourceKind: MisePendingInboxSourceKind.publicUrl
                )
                return
            }

            // Check if a sibling plainText attachment carries caption/title alongside the URL.
            if let siblingText = remainingProviders.first(where: {
                $0 !== urlProvider && $0.hasItemConformingToTypeIdentifier(UTType.plainText.identifier)
            }) {
                siblingText.loadItem(forTypeIdentifier: UTType.plainText.identifier, options: nil) { [weak self] textItem, _ in
                    guard let self else { return }
                    let text = self.extractText(from: textItem)
                    let payload = (text?.isEmpty == false) ? text! : url.absoluteString
                    self.deliver(
                        payload: payload,
                        sourceUrl: url,
                        sourceKind: MisePendingInboxSourceKind.publicUrl
                    )
                }
                return
            }

            self.deliver(
                payload: url.absoluteString,
                sourceUrl: url,
                sourceKind: MisePendingInboxSourceKind.publicUrl
            )
        }
    }

    private func extractText(from item: NSSecureCoding?) -> String? {
        if let text = item as? String {
            let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
            return trimmed.isEmpty ? nil : trimmed
        }
        if let attributed = item as? NSAttributedString {
            let trimmed = attributed.string.trimmingCharacters(in: .whitespacesAndNewlines)
            return trimmed.isEmpty ? nil : trimmed
        }
        if let data = item as? Data, let text = String(data: data, encoding: .utf8) {
            let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
            return trimmed.isEmpty ? nil : trimmed
        }
        return nil
    }

    private func deliverTextOrURL(_ raw: String) {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            finish()
            return
        }
        if !trimmed.contains(where: { $0.isWhitespace }),
           let url = URL(string: trimmed),
           let scheme = url.scheme?.lowercased(),
           scheme == "http" || scheme == "https" {
            deliver(
                payload: trimmed,
                sourceUrl: url,
                sourceKind: MisePendingInboxSourceKind.publicUrl
            )
            return
        }
        deliver(
            payload: trimmed,
            sourceUrl: nil,
            sourceKind: MisePendingInboxSourceKind.shareSheet
        )
    }

    private func ocrAndDeliver(item: NSSecureCoding?) {
        let image: UIImage?
        if let direct = item as? UIImage {
            image = direct
        } else if let data = item as? Data {
            image = UIImage(data: data)
        } else if let url = item as? URL, let data = try? Data(contentsOf: url) {
            image = UIImage(data: data)
        } else {
            image = nil
        }

        guard let cgImage = normalizedCGImage(from: image) else {
            finish()
            return
        }

        let request = VNRecognizeTextRequest { [weak self] req, _ in
            let lines = (req.results as? [VNRecognizedTextObservation])?
                .compactMap { $0.topCandidates(1).first?.string.trimmingCharacters(in: .whitespacesAndNewlines) }
                .filter { !$0.isEmpty } ?? []
            let text = lines.joined(separator: "\n")
            if !text.isEmpty {
                self?.deliver(
                    payload: text,
                    sourceUrl: nil,
                    sourceKind: MisePendingInboxSourceKind.photoOcr
                )
            } else {
                self?.finish()
            }
        }
        request.recognitionLevel = .accurate
        request.usesLanguageCorrection = true
        request.recognitionLanguages = ["zh-Hans", "en-US"]
        do {
            try VNImageRequestHandler(cgImage: cgImage, options: [:]).perform([request])
        } catch {
            finish()
        }
    }

    private func normalizedCGImage(from image: UIImage?) -> CGImage? {
        guard let image else { return nil }
        if image.imageOrientation == .up, let cgImage = image.cgImage {
            return cgImage
        }
        let renderer = UIGraphicsImageRenderer(size: image.size)
        let rendered = renderer.image { _ in
            image.draw(in: CGRect(origin: .zero, size: image.size))
        }
        return rendered.cgImage ?? image.cgImage
    }

    private func deliver(payload: String, sourceUrl: URL?, sourceKind: String) {
        if let store = MisePendingInboxStore(appGroupIdentifier: appGroupId) {
            _ = try? store.enqueue(
                rawPayload: payload,
                sourceUrl: sourceUrl,
                sourceKind: sourceKind
            )
        }
        finish()
    }

    private func finish() {
        finishLock.lock()
        let shouldComplete = !didFinish
        didFinish = true
        finishLock.unlock()
        guard shouldComplete else { return }

        DispatchQueue.main.async { [weak self] in
            self?.spinner.stopAnimating()
            self?.extensionContext?.completeRequest(returningItems: nil, completionHandler: nil)
        }
    }
}
