import Foundation
import StoreKit
#if os(macOS)
import AppKit
#endif

struct RecipeExport: Sendable {
    let fileName: String
    let bytes: Data

    init?(_ request: [String: Any]) {
        guard let format = request["format"] as? String,
              let data = request["data"] as? String, !data.isEmpty else { return nil }
        switch format {
        case "mise":
            guard let decoded = Data(base64Encoded: data), !decoded.isEmpty else { return nil }
            bytes = decoded
        case "md", "jsonld":
            bytes = Data(data.utf8)
        default: return nil
        }
        fileName = "Mise.\(format)"
    }
}

/// The share completion handler keeps its own directory alive while the system reads the file.
final class TemporaryRecipeFile: Sendable {
    let url: URL

    init(_ recipe: RecipeExport) throws {
        let manager = FileManager.default
        let directory = manager.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try manager.createDirectory(at: directory, withIntermediateDirectories: false)
        url = directory.appendingPathComponent(recipe.fileName)
        do {
            try recipe.bytes.write(to: url, options: .atomic)
        } catch {
            try? manager.removeItem(at: directory)
            throw error
        }
    }

    deinit { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
}

/// SDK calls only. Rust owns navigation, recipe state and all persistence.
@MainActor
public final class PlatformActions {
    private let capabilities: MiseAppleCapabilities
    private let annual = "com.mise.pro.annual"
    private let lifetime = "com.mise.pro.lifetime"
    private var ids: Set<String> { [annual, lifetime] }
    private var observer: Task<Void, Never>?
    private let emit: (String) -> Void
    private let onTimerNotificationResult: (@MainActor (String, MiseNotificationScheduleResult) -> Void)?
    private let onCloudSyncResult: (@MainActor (Bool, String?) -> Void)?

    public init(
        capabilities: MiseAppleCapabilities = MiseAppleCapabilities(),
        onTimerNotificationResult: (@MainActor (String, MiseNotificationScheduleResult) -> Void)? = nil,
        onCloudSyncResult: (@MainActor (Bool, String?) -> Void)? = nil,
        emit: @escaping (String) -> Void
    ) {
        self.capabilities = capabilities
        self.onTimerNotificationResult = onTimerNotificationResult
        self.onCloudSyncResult = onCloudSyncResult
        self.emit = emit
    }
    deinit { observer?.cancel() }

    private func send(_ payload: [String: Any]) {
        guard let data = try? JSONSerialization.data(withJSONObject: payload) else { return }
        emit(String(decoding: data, as: UTF8.self))
    }

    private func refresh(_ event: String) async {
        let result = await capabilities.checkMiseProEntitlement(proProductIds: ids)
        send(["event": event, "pro": result.isPro, "family": result.familyShared])
    }

    private func loadCatalog() async {
        await refresh("entitlement")
        do {
            let products = try await Product.products(for: ids)
            var result: [String: Any] = ["event": "catalog"]
            for product in products {
                if product.id == lifetime && product.type == .nonConsumable {
                    result["lifetime"] = product.displayPrice
                }
                guard product.id == annual, let sub = product.subscription,
                      sub.subscriptionPeriod.unit == .year, sub.subscriptionPeriod.value == 1 else { continue }
                result["annual"] = product.displayPrice
                if let intro = sub.introductoryOffer, intro.paymentMode == .freeTrial,
                   await sub.isEligibleForIntroOffer {
                    let formatter = DateComponentsFormatter()
                    formatter.unitsStyle = .full
                    let count = intro.period.value * intro.periodCount
                    var components = DateComponents()
                    switch intro.period.unit {
                    case .day: components.day = count
                    case .week: components.weekOfMonth = count
                    case .month: components.month = count
                    case .year: components.year = count
                    @unknown default: continue
                    }
                    if let duration = formatter.string(from: components) {
                        result["trial"] = duration + " · " + intro.displayPrice
                    }
                }
            }
            send(result)
        } catch { send(["event": "catalog"]) }
    }

    public func handle(_ request: [String: Any]) {
        switch request["action"] as? String {
        case "cloud_sync":
            Task {
                guard let raw = request["batch"] as? String,
                      let batch = try? JSONDecoder().decode(CloudBatch.self, from: Data(raw.utf8)),
                      let identifier = Bundle.main.object(forInfoDictionaryKey: "MiseCloudContainer") as? String,
                      identifier.hasPrefix("iCloud.") else {
                    self.onCloudSyncResult?(false, "CloudKit container unavailable")
                    send(["event": "cloud-sync", "ok": false])
                    return
                }
                do {
                    let transport = CloudKitSyncTransport(containerIdentifier: identifier)
                    let receipt = try await transport.exchange(batch)
                    self.onCloudSyncResult?(true, nil)
                    emit(String(decoding: try JSONEncoder().encode(receipt), as: UTF8.self))
                } catch {
                    self.onCloudSyncResult?(false, error.localizedDescription)
                    send(["event": "cloud-sync", "ok": false])
                }
            }
        case "catalog":
            if observer == nil {
                observer = Task { [weak self] in
                    for await update in Transaction.updates {
                        guard let self else { return }
                        if case .verified(let tx) = update, self.ids.contains(tx.productID) {
                            await self.refresh("entitlement")
                            await tx.finish()
                        }
                    }
                }
            }
            Task { await loadCatalog() }
        case "purchase_pro":
            guard let id = request["product_id"] as? String, ids.contains(id) else { return }
            Task {
                do {
                    _ = try await capabilities.purchasePro(productId: id)
                    await refresh("purchase")
                    await loadCatalog()
                } catch { send(["event": "store-error"]) }
            }
        case "restore_purchases":
            Task {
                do {
                    _ = try await capabilities.restorePurchases(proProductIds: ids)
                    await refresh("restore")
                } catch { send(["event": "store-error"]) }
            }
        case "reminders":
            guard let title = request["title"] as? String, let items = request["items"] as? [String],
                  !items.isEmpty else { send(["event": "reminders", "ok": false]); return }
            capabilities.exportShoppingListToReminders(listTitle: title, items: items) { result in
                DispatchQueue.main.async {
                    switch result {
                    case .success(let count):
                        self.send(["event": "reminders", "ok": count == items.count])
                    case .failure(let error):
                        let failure = error as NSError
                        let denied = failure.domain == "com.mise.reminders" && failure.code == 1
                        self.send(["event": "reminders", "ok": false, "denied": denied])
                    }
                }
            }
        case "keep_awake":
            capabilities.setScreenKeepAwake(request["enabled"] as? Bool ?? false)
        case "timer_schedule":
            guard let id = request["timer_id"] as? String, let title = request["title"] as? String,
                  let seconds = (request["fire_after_secs"] as? NSNumber)?.doubleValue ?? (request["fire_after_secs"] as? Double)
            else { return }
            capabilities.scheduleTimerNotification(timerId: id, title: title, fireAfterSecs: seconds) { [weak self] result in
                guard let self else { return }
                self.onTimerNotificationResult?(id, result)
                switch result {
                case .deniedFallbackToForeground:
                    self.send([
                        "event": "notification-error",
                        "timer_id": id,
                        "denied": true,
                        "foreground_active": true,
                    ])
                case .failedFallbackToForeground(let reason):
                    self.send([
                        "event": "notification-error",
                        "timer_id": id,
                        "denied": false,
                        "foreground_active": true,
                        "reason": reason,
                    ])
                case .scheduled, .cancelledBeforeDelivery:
                    break
                }
            }
        case "timer_cancel":
            if let id = request["timer_id"] as? String { capabilities.cancelTimerNotification(timerId: id) }
        #if os(macOS)
        case "export_recipe":
            guard let recipe = RecipeExport(request) else {
                send(["event": "recipe-export-error"])
                return
            }
            let panel = NSSavePanel()
            panel.nameFieldStringValue = recipe.fileName
            panel.begin { result in
                guard result == .OK, let url = panel.url else {
                    self.send(["event": result == .cancel ? "recipe-export-cancelled" : "recipe-export-error"])
                    return
                }
                Task {
                    let saved = await Task.detached(priority: .userInitiated) {
                        (try? recipe.bytes.write(to: url, options: .atomic)) != nil
                    }.value
                    self.send(["event": saved ? "recipe-exported" : "recipe-export-error"])
                }
            }
        case "share":
            if let text = request["text"] as? String {
                NSPasteboard.general.clearContents()
                let copied = NSPasteboard.general.setString(text, forType: .string)
                send(["event": copied ? "copied" : "share-error"])
            }
        #endif
        default: break
        }
    }
}

#if os(macOS) && !SWIFT_PACKAGE
@MainActor private var desktopActions: PlatformActions?

@_cdecl("mise_apple_request")
public func miseAppleRequest(_ raw: UnsafePointer<CChar>, callback: @escaping @convention(c) (UnsafePointer<CChar>) -> Void) {
    let string = String(cString: raw)
    DispatchQueue.main.async {
        if desktopActions == nil {
            desktopActions = PlatformActions { message in message.withCString(callback) }
        }
        if let obj = try? JSONSerialization.jsonObject(with: Data(string.utf8)) as? [String: Any] {
            desktopActions?.handle(obj)
        }
    }
}
#endif
