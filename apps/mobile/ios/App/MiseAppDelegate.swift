import UIKit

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
    private let capabilities = MiseAppleCapabilities()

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
        let liveIntentBridge = MiseRustIntentBridge(executeJson: executeMiseRustBridgeJson)
        if #available(iOS 16.0, *) {
            MiseIntentStore.registerDependencies(bridge: liveIntentBridge)
        } else {
            MiseIntentStore.shared.install(bridge: liveIntentBridge)
        }

        // Sync verified StoreKit 2 Pro / Family Sharing entitlement into Rust runtime.
        Task {
            let status = await capabilities.checkMiseProEntitlement(
                proProductIds: ["com.mise.pro.annual", "com.mise.pro.lifetime"]
            )
            await MainActor.run {
                mise_mobile_set_entitlement(status.isPro, status.familyShared)
            }
        }
        return true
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

/// Thin iOS container forwarding live width changes (iPad landscape Master-Detail / Split View)
/// and periodic cooking timer ticks into `mise-mobile-ffi`.
final class MiseMobileHostController: UIViewController {
    private let ironsideVC = IronsideViewController(registeredAppName: "mise")
    private var lastReportedWidth: CGFloat = 0
    private var tickTimer: Timer?

    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(ironsideVC)
        ironsideVC.view.frame = view.bounds
        ironsideVC.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(ironsideVC.view)
        ironsideVC.didMove(toParent: self)

        tickTimer = Timer.scheduledTimer(withTimeInterval: 0.25, repeats: true) { _ in
            _ = mise_mobile_tick(250)
        }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        let width = view.bounds.width
        if width > 0 && abs(width - lastReportedWidth) >= 1.0 {
            lastReportedWidth = width
            mise_mobile_set_viewport_width(Float(width))
        }
    }

    deinit {
        tickTimer?.invalidate()
    }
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
        window.rootViewController = MiseMobileHostController()
        window.makeKeyAndVisible()
        self.window = window
    }
}
