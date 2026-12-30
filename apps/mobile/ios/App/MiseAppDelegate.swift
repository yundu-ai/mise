import SwiftUI
import PhotosUI
import UIKit
import UserNotifications
import Vision
import VisionKit

private func platformEvent(_ message: String) {
    message.withCString { mise_mobile_platform_event($0) }
}

private func executeMiseRustBridgeJson(_ request: String) -> String {
    request.withCString { cStr in
        guard let rawPtr = mise_mobile_dispatch_bridge_json(cStr) else {
            return #"{"ok":false,"error":"null bridge reply"}"#
        }
        defer { mise_string_free(rawPtr) }
        return String(cString: rawPtr)
    }
}

@main
final class MiseAppDelegate: UIResponder, UIApplicationDelegate {
    private func configureMiseDataDirectory() {
        let fm = FileManager.default
        if let appSupport = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first {
            let miseDir = appSupport.appendingPathComponent("Mise", isDirectory: true)
            try? fm.createDirectory(at: miseDir, withIntermediateDirectories: true)
            setenv("MISE_DATA_DIR", miseDir.path, 0)
        }
    }

    private func syncPreferredLocales() {
        let csv = Locale.preferredLanguages.joined(separator: ",")
        csv.withCString { cStr in
            mise_mobile_set_preferred_locales(cStr)
        }
    }

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
    ) -> Bool {
        UNUserNotificationCenter.current().delegate = self
        configureMiseDataDirectory()
        syncPreferredLocales()
        NotificationCenter.default.addObserver(
            forName: NSLocale.currentLocaleDidChangeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.syncPreferredLocales()
        }
        mise_mobile_register()

        // Wire live Rust SQLite runtime into Apple AppIntents (cold-launch safe).
        let liveIntentBridge = MiseRustIntentBridge(executeJson: { executeMiseRustBridgeJson($0) })
        if #available(iOS 16.0, *) {
            MiseIntentStore.registerDependencies(bridge: liveIntentBridge)
        } else {
            MiseIntentStore.shared.install(bridge: liveIntentBridge)
        }

        drainSharedExtensionInbox()
        return true
    }

    /// Drains any pending Share Extension captures written to the App Group container
    /// and forwards them into Rust `MiseRuntime` via `MiseShareInboxBridge`.
    func drainSharedExtensionInbox() {
        let fm = FileManager.default
        guard let container = fm.containerURL(forSecurityApplicationGroupIdentifier: "group.com.mise.shared") else {
            return
        }
        let pendingDir = container.appendingPathComponent("PendingInbox", isDirectory: true)
        guard let files = try? fm.contentsOfDirectory(at: pendingDir, includingPropertiesForKeys: nil) else {
            return
        }
        let bridge = MiseShareInboxBridge(executeJson: { executeMiseRustBridgeJson($0) })
        for file in files where file.pathExtension == "json" {
            guard let data = try? Data(contentsOf: file),
                  let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let payload = obj["raw_payload"] as? String
            else { continue }
            let urlStr = (obj["source_url"] as? String) ?? ""
            let url = urlStr.isEmpty ? nil : URL(string: urlStr)
            let kind = (obj["source_kind"] as? String) ?? "share_sheet"
            if (try? bridge.submitSharedRecipe(rawPayload: payload, sourceUrl: url, sourceKind: kind)) != nil {
                try? fm.removeItem(at: file)
            }
        }
    }

    func application(
        _ application: UIApplication,
        configurationForConnecting connectingSceneSession: UISceneSession,
        options: UIScene.ConnectionOptions
    ) -> UISceneConfiguration {
        let config = UISceneConfiguration(
            name: "Default Configuration",
            sessionRole: connectingSceneSession.role
        )
        config.delegateClass = MiseSceneDelegate.self
        return config
    }
}

extension MiseAppDelegate: UNUserNotificationCenterDelegate {
    nonisolated func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        didReceive response: UNNotificationResponse
    ) async {
        let prefix = "mise.timer."
        let id = response.notification.request.identifier
        guard response.actionIdentifier == UNNotificationDefaultActionIdentifier,
              id.hasPrefix(prefix),
              let timer = UUID(uuidString: String(id.dropFirst(prefix.count))) else { return }
        await MainActor.run {
            platformEvent(#"{"event":"timer-open","timer_id":"\#(timer.uuidString)"}"#)
        }
    }

    nonisolated func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification
    ) async -> UNNotificationPresentationOptions {
        [.banner, .sound]
    }
}

/// Thin iOS container forwarding live width changes (iPad landscape Master-Detail / Split View),
/// hosting the native Liquid Glass `MiseGlassTabBar`, and driving periodic timer ticks.
final class MiseMobileHostController: UIViewController, PHPickerViewControllerDelegate {
    private let ironsideVC = IronsideViewController(registeredAppName: "mise")
    private let capabilities = MiseAppleCapabilities()
    private lazy var actions = PlatformActions(emit: platformEvent)
    private var lastTick = ContinuousClock.now
    private var glassTabBar: MiseGlassTabBar?
    private var lastReportedWidth: CGFloat = 0
    private var tickTimer: Timer?

    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(ironsideVC)
        ironsideVC.view.frame = view.bounds
        ironsideVC.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(ironsideVC.view)
        ironsideVC.didMove(toParent: self)

        glassTabBar = MiseGlassTabBar.install(in: view) { [weak self] tabIndex in
            mise_mobile_set_screen(Int32(tabIndex))
            self?.syncTabBarState()
        }
        NotificationCenter.default.addObserver(
            forName: NSLocale.currentLocaleDidChangeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.glassTabBar?.reloadTitles()
        }
        syncTabBarState(animated: false)

        let input = ironsideVC.view.subviews.compactMap { $0 as? IronsideTextInputBridge }.first
        tickTimer = Timer.scheduledTimer(withTimeInterval: 0.25, repeats: true) { [weak self] _ in
            if let handle = input?.appHandle {
                mise_mobile_load_covers(handle)
            }
            guard let self else { return }
            let now = ContinuousClock.now
            let delta = lastTick.duration(to: now).components
            lastTick = now
            _ = mise_mobile_tick(UInt64(delta.seconds * 1000 + delta.attoseconds / 1_000_000_000_000_000))
            self.drainRustHostActions()
            self.syncTabBarState()
        }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        let width = view.bounds.width
        if width > 0 && abs(width - lastReportedWidth) >= 1.0 {
            lastReportedWidth = width
            mise_mobile_set_viewport_width(Float(width))
        }
        let safe = view.safeAreaInsets
        mise_mobile_set_safe_area(Float(safe.top), Float(safe.bottom))
        syncTabBarState(animated: false)
    }

    private func syncTabBarState(animated: Bool = true) {
        let isCompact = view.bounds.width == 0 || view.bounds.width < 600
        let activeTab = Int(mise_mobile_active_tab())
        let shouldHide = !isCompact || activeTab < 0
        glassTabBar?.setBarHidden(shouldHide, animated: animated)
        if activeTab >= 0 {
            glassTabBar?.setSelectedIndex(activeTab, animated: animated)
        }
    }

    private func drainRustHostActions() {
        while let rawPtr = mise_mobile_poll_host_action() {
            defer { mise_string_free(rawPtr) }
            guard let data = String(cString: rawPtr).data(using: .utf8),
                  let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let action = json["action"] as? String
            else { continue }

            switch action {
            case "keep_awake":
                capabilities.setScreenKeepAwake((json["enabled"] as? Bool) ?? false)
            case "haptic":
                capabilities.triggerHaptic(style: (json["style"] as? String) ?? "light")
            case "purchase_pro", "restore_purchases", "reminders", "cloud_sync":
                actions.handle(json)
            case "share":
                guard let text = json["text"] as? String, presentedViewController == nil,
                      view.window != nil else {
                    platformEvent(#"{"event":"share-error"}"#)
                    continue
                }
                let sheet = UIActivityViewController(activityItems: [text], applicationActivities: nil)
                sheet.popoverPresentationController?.sourceView = view
                sheet.popoverPresentationController?.sourceRect = CGRect(x: view.bounds.midX, y: view.bounds.midY, width: 1, height: 1)
                sheet.completionWithItemsHandler = { _, completed, _, error in
                    let event = error != nil ? "share-error" : (completed ? "share-handed-off" : "share-cancelled")
                    DispatchQueue.main.async { platformEvent(#"{"event":"\#(event)"}"#) }
                }
                present(sheet, animated: true)
            case "scan":
                showScanner()
            case "pick_media":
                presentRecipePhotoPicker()
            case "timer_schedule":
                let timerId = (json["timer_id"] as? String) ?? UUID().uuidString
                let title = (json["title"] as? String) ?? "Mise Timer"
                let secs = TimeInterval((json["fire_after_secs"] as? NSNumber)?.doubleValue ?? 60.0)
                actions.handle(json)
                #if os(iOS) && canImport(ActivityKit)
                if #available(iOS 16.2, *) {
                    Task {
                        await MiseTimerLiveActivityHost().startOrUpdate(
                            timerId: timerId,
                            recipeTitle: title,
                            label: title,
                            remainingSecs: secs,
                            isPaused: false
                        )
                    }
                }
                #endif
            case "timer_cancel":
                if let timerId = json["timer_id"] as? String {
                    actions.handle(json)
                    #if os(iOS) && canImport(ActivityKit)
                    if #available(iOS 16.2, *) {
                        Task { await MiseTimerLiveActivityHost().end(timerId: timerId) }
                    }
                    #endif
                }
            default:
                break
            }
        }
    }

    private func presentRecipePhotoPicker() {
        var config = PHPickerConfiguration(photoLibrary: .shared())
        config.filter = .images
        config.selectionLimit = 1
        let picker = PHPickerViewController(configuration: config)
        picker.delegate = self
        present(picker, animated: true)
    }

    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true)
        guard let provider = results.first?.itemProvider,
              provider.canLoadObject(ofClass: UIImage.self)
        else { return }
        provider.loadObject(ofClass: UIImage.self) { object, _ in
            guard let image = object as? UIImage, let cgImage = image.cgImage else { return }
            let request = VNRecognizeTextRequest { req, _ in
                let lines = (req.results as? [VNRecognizedTextObservation])?
                    .compactMap { $0.topCandidates(1).first?.string } ?? []
                let payload = lines.joined(separator: "\n")
                DispatchQueue.main.async {
                    guard !payload.isEmpty else { platformEvent(#"{"event":"ocr-error"}"#); return }
                    payload.withCString { cStr in
                        mise_mobile_deliver_picked_media(cStr)
                    }
                }
            }
            request.recognitionLevel = .accurate
            request.recognitionLanguages = ["zh-Hans", "en-US"]
            let handler = VNImageRequestHandler(cgImage: cgImage, options: [:])
            try? handler.perform([request])
        }
    }

    deinit {
        tickTimer?.invalidate()
    }
}

private struct MiseSurface: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> MiseMobileHostController { MiseMobileHostController() }
    func updateUIViewController(_ controller: MiseMobileHostController, context: Context) {}
}

final class MiseSceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?

    func scene(
        _ scene: UIScene,
        willConnectTo session: UISceneSession,
        options connectionOptions: UIScene.ConnectionOptions
    ) {
        guard let windowScene = scene as? UIWindowScene else { return }
        mise_mobile_register()
        let window = UIWindow(windowScene: windowScene)
        window.rootViewController = UIHostingController(rootView: MiseSurface().ignoresSafeArea())
        window.makeKeyAndVisible()
        self.window = window
    }
}

extension MiseMobileHostController: DataScannerViewControllerDelegate {
    private func showScanner() {
        guard DataScannerViewController.isSupported, DataScannerViewController.isAvailable else {
            platformEvent(#"{"event":"paired","ok":false}"#)
            return
        }
        let scanner = DataScannerViewController(recognizedDataTypes: [.barcode(symbologies: [.qr])],
                                                recognizesMultipleItems: false, isHighlightingEnabled: true)
        scanner.delegate = self
        scanner.navigationItem.leftBarButtonItem = UIBarButtonItem(barButtonSystemItem: .cancel, target: self, action: #selector(cancelScan))
        let nav = UINavigationController(rootViewController: scanner)
        nav.modalPresentationStyle = .fullScreen
        present(nav, animated: true) {
            do { try scanner.startScanning() } catch { self.cancelScan() }
        }
    }

    @objc private func cancelScan() {
        dismiss(animated: true)
        platformEvent(#"{"event":"paired","ok":false}"#)
    }

    func dataScanner(_ dataScanner: DataScannerViewController, becameUnavailableWithError error: DataScannerViewController.ScanningUnavailable) {
        cancelScan()
    }

    func dataScanner(_ scanner: DataScannerViewController, didTapOn item: RecognizedItem) {
        guard case let .barcode(code) = item, let uri = code.payloadStringValue,
              uri.hasPrefix("mise-sync://v2/"),
              let payload = try? JSONSerialization.data(withJSONObject: ["scan": uri]) else { cancelScan(); return }
        scanner.stopScanning()
        dismiss(animated: true) { platformEvent(String(decoding: payload, as: UTF8.self)) }
    }
}
