import ActivityKit
import SwiftUI
import PhotosUI
import UIKit
import UserNotifications
import Vision
import VisionKit

private enum TimerProbe {
    static let enabled = ProcessInfo.processInfo.arguments.contains("--mise-timer-test")
    static var isolated: Bool { enabled || MisePerfConfig.isEnabled }

    static func report(_ value: String) {
        guard enabled else { return }
        print("MISE_TIMER_TEST", value)
        fflush(stdout)
    }
}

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

@MainActor
private enum MisePendingPlatformEvents {
    private static weak var input: IronsideTextInputBridge?
    private static var queued: [String] = []
    private static var router = MiseTimerNotificationRouter()

    static func openNotification(identifier: String, deliveredAt: Date) {
        guard !MisePerfConfig.isEnabled,
              let link = router.open(identifier: identifier, deliveredAt: deliveredAt) else { return }
        enqueueOrDeliver(link.platformEventJson())
    }

    static func attach(_ bridge: IronsideTextInputBridge?) {
        input = bridge
        flush()
    }

    static func enqueueOrDeliver(_ eventJson: String) {
        guard !MisePerfConfig.isEnabled else { return }
        queued.append(eventJson)
        flush()
    }

    static func flush() {
        guard !queued.isEmpty, let handle = input?.appHandle,
              ironside_app_state(handle) == 2 else { return }
        let items = queued
        queued.removeAll()
        for item in items {
            platformEvent(item)
            if TimerProbe.enabled {
                TimerProbe.report("returned=\(mise_mobile_perf_action("timer-opened"))")
            }
        }
    }
}

@main
final class MiseAppDelegate: UIResponder, UIApplicationDelegate {
    static let sharedInboxStore = MisePendingInboxStore(
        appGroupIdentifier: MisePendingInboxStore.defaultAppGroupIdentifier
    )
    static let sharedInboxBridge = MiseShareInboxBridge(
        executeJson: { executeMiseRustBridgeJson($0) }
    )
    static let sharedCloudSyncCoordinator = MiseCloudSyncCoordinator(
        configuration: MiseCloudSyncConfiguration.resolve(),
        bridge: MiseRustSyncBridge(executeJson: { executeMiseRustBridgeJson($0) })
    )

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
        #if MISE_LAN_REHEARSAL
        if LanRehearsal.requested { return true }
        #endif
        UNUserNotificationCenter.current().delegate = self
        if TimerProbe.isolated {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            do { try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true) }
            catch { return false }
            guard setenv("MISE_DATA_DIR", root.path, 1) == 0 else { return false }
            if TimerProbe.enabled {
                guard !MisePerfConfig.isEnabled,
                      FileManager.default.createFile(atPath: root.appendingPathComponent(".performance").path, contents: Data()),
                      mise_mobile_perf_reset_data_dir(root.path) else { return false }
            }
        } else {
            configureMiseDataDirectory()
        }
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

        if !TimerProbe.isolated {
            Self.drainSharedExtensionInbox()
            Self.triggerControlledCloudSync(.launch)
        }
        return true
    }

    func applicationWillEnterForeground(_ application: UIApplication) {
        #if MISE_LAN_REHEARSAL
        if LanRehearsal.requested { return }
        #endif
        guard !TimerProbe.isolated else { return }
        Self.drainSharedExtensionInbox()
        Self.triggerControlledCloudSync(.foreground)
    }

    /// Drains any pending Share Extension captures written to the App Group container
    /// (`PendingInbox/`) and forwards them into Rust `MiseRuntime` via `MiseShareInboxBridge`.
    /// Files are deleted only after confirmed `applied == true`, retained on failure for retry,
    /// and deduplicated across repeated launch/foreground scans.
    @discardableResult
    static func drainSharedExtensionInbox() -> MiseInboxDrainReport {
        guard let store = sharedInboxStore else {
            return MiseInboxDrainReport()
        }
        return sharedInboxBridge.drainPendingInbox(from: store)
    }

    /// Triggers CloudKit sync with throttle protection ONLY when explicitly enabled.
    /// In normal builds without opt-in configuration, this returns `.skippedDisabled` immediately.
    static func triggerControlledCloudSync(_ reason: MiseCloudSyncTrigger) {
        Task {
            _ = await sharedCloudSyncCoordinator.trigger(reason)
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
        guard response.actionIdentifier == UNNotificationDefaultActionIdentifier else { return }
        let identifier = response.notification.request.identifier
        let date = response.notification.date
        await MisePendingPlatformEvents.openNotification(identifier: identifier, deliveredAt: date)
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
    private let timerCoordinator: MiseTimerLiveActivityCoordinator = {
        #if os(iOS) && canImport(ActivityKit)
        if #available(iOS 16.2, *) {
            return MiseTimerLiveActivityCoordinator(backend: MiseActivityKitBackend())
        }
        #endif
        return MiseTimerLiveActivityCoordinator()
    }()
    private lazy var actions = PlatformActions(
        capabilities: capabilities,
        onTimerNotificationResult: { [weak self] timerId, result in
            guard let self else { return }
            TimerProbe.report("notification=\(result)")
            let fallback: MiseTimerNotificationFallbackState
            switch result {
            case .scheduled:
                fallback = .authorized
            case .deniedFallbackToForeground:
                fallback = .deniedForegroundOnly(reason: "User denied notification permission")
            case .failedFallbackToForeground(let reason):
                fallback = .failedForegroundOnly(reason: reason)
            case .cancelledBeforeDelivery:
                return
            }
            Task {
                await self.timerCoordinator.recordNotificationOutcome(
                    timerId: timerId,
                    state: fallback
                )
            }
        },
        onCloudSyncResult: { ok, errorMessage in
            Task {
                await MiseAppDelegate.sharedCloudSyncCoordinator.recordExternalExchangeResult(
                    ok: ok,
                    errorMessage: errorMessage
                )
            }
        },
        emit: platformEvent
    )
    private var tickClock = MiseTimerTickClock()
    private var glassTabBar: MiseGlassTabBar?
    private var lastReportedWidth: Float = 0
    private var tickTimer: Timer?
    private var pendingTimerProbe = TimerProbe.enabled

    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(ironsideVC)
        ironsideVC.view.frame = view.bounds
        ironsideVC.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(ironsideVC.view)
        ironsideVC.didMove(toParent: self)
        let input = ironsideVC.view.subviews.compactMap { $0 as? IronsideTextInputBridge }.first
        MisePendingPlatformEvents.attach(input)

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

        NotificationCenter.default.addObserver(
            self, selector: #selector(sceneResuming(_:)),
            name: UIScene.willEnterForegroundNotification, object: nil
        )
        tickTimer = Timer.scheduledTimer(withTimeInterval: 0.25, repeats: true) { [weak self] _ in
            // viewDidLoad schedules this timer on the main run loop.
            MainActor.assumeIsolated {
                guard let self else { return }
                self.advanceTimers()
                if let handle = input?.appHandle {
                    if self.pendingTimerProbe && ironside_app_state(handle) == 2 {
                        self.pendingTimerProbe = false
                        TimerProbe.report("started=\(mise_mobile_perf_action("timer-test"))")
                    }
                    mise_mobile_load_covers(handle)
                }
                MisePendingPlatformEvents.flush()
                self.drainRustHostActions()
                self.syncTabBarState()
            }
        }
    }

    @objc private func sceneResuming(_ notification: Notification) {
        guard let scene = notification.object as? UIWindowScene,
              scene === viewIfLoaded?.window?.windowScene else { return }
        advanceTimers()
    }

    private func advanceTimers() {
        let elapsed = tickClock.takeMilliseconds(at: .now)
        if elapsed > 0 { _ = mise_mobile_tick(elapsed) }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        let width = MiseGlassTabBar.contentWidth(in: view)
        if width > 0 && width != lastReportedWidth {
            lastReportedWidth = width
            mise_mobile_set_viewport_width(width)
        }
        let safe = view.safeAreaInsets
        mise_mobile_set_safe_area(Float(safe.top), Float(safe.bottom))
        syncTabBarState(animated: false)
    }

    private func syncTabBarState(animated: Bool = true) {
        let isCompact = MiseGlassTabBar.contentWidth(in: view) < 600
        let activeTab = Int(mise_mobile_active_tab())
        let shouldHide = !isCompact || activeTab < 0
        glassTabBar?.setBarHidden(shouldHide, animated: animated)
        if activeTab >= 0 {
            glassTabBar?.setSelectedIndex(activeTab, animated: animated)
        }
    }

    private func shareSheet(for item: Any) -> UIActivityViewController {
        let sheet = UIActivityViewController(activityItems: [item], applicationActivities: nil)
        sheet.popoverPresentationController?.sourceView = view
        sheet.popoverPresentationController?.sourceRect = CGRect(x: view.bounds.midX, y: view.bounds.midY, width: 1, height: 1)
        return sheet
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
            case "recipe_export_error":
                platformEvent(#"{"event":"recipe-export-error"}"#)
            case "export_recipe":
                guard let recipe = RecipeExport(json) else {
                    platformEvent(#"{"event":"recipe-export-error"}"#)
                    continue
                }
                Task {
                    let file = await Task.detached(priority: .userInitiated) {
                        try? TemporaryRecipeFile(recipe)
                    }.value
                    guard let file, presentedViewController == nil, view.window != nil else {
                        platformEvent(#"{"event":"recipe-export-error"}"#)
                        return
                    }
                    let sheet = shareSheet(for: file.url)
                    sheet.completionWithItemsHandler = { [file] _, completed, _, error in
                        withExtendedLifetime(file) {}
                        let event = error != nil ? "recipe-export-error" : (completed ? "recipe-exported" : "recipe-export-cancelled")
                        DispatchQueue.main.async { platformEvent(#"{"event":"\#(event)"}"#) }
                    }
                    present(sheet, animated: true)
                }
            case "share":
                guard let text = json["text"] as? String, presentedViewController == nil,
                      view.window != nil else {
                    platformEvent(#"{"event":"share-error"}"#)
                    continue
                }
                let sheet = shareSheet(for: text)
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
                let rawTitle = (json["title"] as? String) ?? "Mise Timer"
                let secs = TimeInterval((json["fire_after_secs"] as? NSNumber)?.doubleValue ?? 60.0)
                let isPaused = (json["is_paused"] as? Bool) ?? false
                let recipeId = json["recipe_id"] as? String
                let stepIndex = (json["step_index"] as? NSNumber)?.intValue
                let display = MiseTimerLiveActivityCoordinator.resolveDisplayFields(
                    rawTitle: rawTitle,
                    explicitRecipeTitle: json["recipe_title"] as? String,
                    explicitStepLabel: json["step_label"] as? String
                )
                if !isPaused {
                    actions.handle(json)
                }
                let coordinator = timerCoordinator
                Task {
                    let tracked = await coordinator.startOrUpdate(
                        timerId: timerId,
                        recipeId: recipeId,
                        recipeTitle: display.recipeTitle,
                        stepIndex: stepIndex,
                        stepLabel: display.stepLabel,
                        label: display.label,
                        remainingSecs: secs,
                        isPaused: isPaused
                    )
                    TimerProbe.report("live=\(tracked.liveActivityActive) step=\(stepIndex ?? -1)")
                    if TimerProbe.enabled, #available(iOS 16.2, *) {
                        try? await Task.sleep(for: .seconds(secs + 2))
                        func stillActive() -> Bool {
                            Activity<MiseCookingTimerAttributes>.activities.contains {
                                $0.attributes.timerId == timerId && ($0.activityState == .active || $0.activityState == .stale)
                            }
                        }
                        TimerProbe.report("visibleAfterDeadline=\(stillActive())")
                        try? await Task.sleep(for: .seconds(2))
                        TimerProbe.report("visibleAfterCleanup=\(stillActive())")
                    }
                }
            case "timer_cancel":
                if let timerId = json["timer_id"] as? String {
                    actions.handle(json)
                    let coordinator = timerCoordinator
                    Task { await coordinator.cancel(timerId: timerId) }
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
        #if MISE_LAN_REHEARSAL
        if LanRehearsal.requested {
            window = LanRehearsal.run(in: windowScene)
            return
        }
        #endif
        mise_mobile_register()
        let window = UIWindow(windowScene: windowScene)
        if MisePerfConfig.isEnabled {
            window.rootViewController = MisePerfHostViewController()
        } else {
            window.rootViewController = UIHostingController(rootView: MiseSurface().ignoresSafeArea())
        }
        window.makeKeyAndVisible()
        self.window = window
        if let response = connectionOptions.notificationResponse,
           response.actionIdentifier == UNNotificationDefaultActionIdentifier {
            MisePendingPlatformEvents.openNotification(
                identifier: response.notification.request.identifier,
                deliveredAt: response.notification.date
            )
        }
        handleIncomingURLContexts(connectionOptions.urlContexts)
    }

    func sceneDidBecomeActive(_ scene: UIScene) {
        #if MISE_LAN_REHEARSAL
        if LanRehearsal.requested {
            LanRehearsal.startOnce()
            return
        }
        #endif
        guard !MisePerfConfig.isEnabled else { return }
        if #available(iOS 16.2, *) {
            Task {
                await MiseActivityKitBackend.dismissExpired()
                if TimerProbe.enabled {
                    try? await Task.sleep(for: .seconds(1))
                    let activities = Activity<MiseCookingTimerAttributes>.activities
                    TimerProbe.report("afterActivation count=\(activities.count)")
                    for activity in activities {
                        let remaining = Int(activity.content.state.endDate.timeIntervalSinceNow)
                        TimerProbe.report("state=\(activity.activityState) remaining=\(remaining)")
                    }
                }
            }
        }
    }

    func sceneWillEnterForeground(_ scene: UIScene) {
        #if MISE_LAN_REHEARSAL
        if LanRehearsal.requested { return }
        #endif
        guard !TimerProbe.isolated else { return }
        MiseAppDelegate.drainSharedExtensionInbox()
        MiseAppDelegate.triggerControlledCloudSync(.foreground)
    }

    func scene(_ scene: UIScene, openURLContexts URLContexts: Set<UIOpenURLContext>) {
        handleIncomingURLContexts(URLContexts)
    }

    private func handleIncomingURLContexts(_ contexts: Set<UIOpenURLContext>) {
        for context in contexts {
            if let deepLink = MiseTimerDeepLink.parse(context.url) {
                MisePendingPlatformEvents.enqueueOrDeliver(deepLink.platformEventJson())
            }
        }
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
