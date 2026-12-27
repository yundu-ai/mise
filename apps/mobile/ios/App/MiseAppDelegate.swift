import UIKit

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

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
    ) -> Bool {
        configureMiseDataDirectory()
        mise_mobile_register()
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
        window.rootViewController = IronsideViewController(registeredAppName: "mise")
        window.makeKeyAndVisible()
        self.window = window
    }
}
