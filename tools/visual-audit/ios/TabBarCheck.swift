import UIKit

@main
final class TabBarCheck: UIResponder, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     configurationForConnecting session: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let configuration = UISceneConfiguration(name: nil, sessionRole: session.role)
        configuration.delegateClass = CheckScene.self
        return configuration
    }
}

final class CheckScene: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
               options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let host = UIViewController()
        host.additionalSafeAreaInsets = UIEdgeInsets(top: 0, left: 37, bottom: 0, right: 11)
        let window = UIWindow(windowScene: scene)
        self.window = window
        window.rootViewController = host
        host.view.backgroundColor = .systemBackground
        var tapped: Int?
        let bar = MiseGlassTabBar.install(in: host.view) { tapped = $0 }
        window.makeKeyAndVisible()
        DispatchQueue.main.asyncAfter(deadline: .now() + 1) {
            host.view.layoutIfNeeded()
            let safe = host.view.safeAreaLayoutGuide.layoutFrame
            let buttons = bar.subviews.flatMap { ($0 as? UIVisualEffectView)?.contentView.subviews ?? [] }
                .compactMap { $0 as? UIStackView }.flatMap { $0.arrangedSubviews }.compactMap { $0 as? UIButton }
            var failures = [String]()
            let probe = WidthProbe()
            for width: CGFloat in [599, 599.75, 600, 600.25, 601] {
                probe.bounds.size.width = width + 48
                if MiseGlassTabBar.contentWidth(in: probe) != Float(width) { failures.append("width") }
            }
            if abs(bar.frame.minX - safe.minX - 16) > 0.5 || abs(safe.maxX - bar.frame.maxX - 16) > 0.5 {
                failures.append("safe area")
            }
            if buttons.count != 4 || buttons.contains(where: { $0.bounds.width < 44 || $0.bounds.height < 44 }) {
                failures.append("touch targets")
            }
            if buttons.contains(where: { !$0.showsLargeContentViewer || ($0.accessibilityLabel ?? "").isEmpty || $0.largeContentTitle != $0.accessibilityLabel }) {
                failures.append("accessible titles")
            }
            buttons.last?.sendActions(for: .touchUpInside)
            if tapped != 3 || buttons.last?.accessibilityTraits.contains(.selected) != true {
                failures.append("tap")
            }
            for index in [0, 2, 1, 3] {
                bar.setSelectedIndex(index, animated: false)
                let selected = buttons.filter { $0.accessibilityTraits.contains(.selected) }
                if selected.map({ $0.tag }) != [index] { failures.append("selection \(index)") }
            }
            bar.setBarHidden(true, animated: false)
            if bar.isUserInteractionEnabled || !bar.accessibilityElementsHidden { failures.append("hidden tabs") }
            bar.setBarHidden(false, animated: false)
            if bar.accessibilityElementsHidden { failures.append("visible tabs") }
            print("MISE_TAB_CHECK", failures.isEmpty ? "PASS" : failures.joined(separator: ", "))
            fflush(stdout)
            exit(failures.isEmpty ? 0 : 1)
        }
    }
}

private final class WidthProbe: UIView {
    override var safeAreaInsets: UIEdgeInsets {
        UIEdgeInsets(top: 0, left: 37, bottom: 0, right: 11)
    }
}
