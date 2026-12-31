import UIKit

/// Native iOS Liquid Glass (iOS 26+) / ultra-thin material floating capsule TabBar for Mise,
/// mirroring the pattern of Ironside's `IronsideGlassTabBar` with Mise brand tokens,
/// SF Symbols, spring selection indicator, light haptics, and dynamic zh/en titles.
final class MiseGlassTabBar: UIView {
    static func contentWidth(in host: UIView) -> Float {
        let safe = host.safeAreaInsets
        return Float(max(0, host.bounds.width - safe.left - safe.right))
    }

    struct Item {
        let index: Int
        let zhTitle: String
        let enTitle: String
        let symbol: String
        let activeSymbol: String

        func localizedTitle(isChinese: Bool) -> String {
            isChinese ? zhTitle : enTitle
        }
    }

    private static let items: [Item] = [
        Item(index: 0, zhTitle: "今天", enTitle: "Today", symbol: "clock", activeSymbol: "clock.fill"),
        Item(index: 1, zhTitle: "买菜", enTitle: "Shop", symbol: "checklist", activeSymbol: "checklist"),
        Item(index: 2, zhTitle: "菜谱", enTitle: "Recipes", symbol: "text.book.closed", activeSymbol: "text.book.closed.fill"),
        Item(index: 3, zhTitle: "收录", enTitle: "Inbox", symbol: "tray.and.arrow.down", activeSymbol: "tray.and.arrow.down.fill"),
    ]

    var onSelect: ((Int) -> Void)?

    private let effectView: UIVisualEffectView
    private let selectionPill = UIView()
    private let stack = UIStackView()
    private var buttons: [UIButton] = []
    private var selectedIndex: Int = 0
    private var isBarHidden: Bool = false
    private let haptic = UIImpactFeedbackGenerator(style: .light)

    override init(frame: CGRect) {
        if #available(iOS 26.0, *) {
            let glass = UIGlassEffect(style: .regular)
            glass.isInteractive = true
            self.effectView = UIVisualEffectView(effect: glass)
        } else {
            self.effectView = UIVisualEffectView(effect: UIBlurEffect(style: .systemUltraThinMaterial))
        }
        super.init(frame: frame)
        setupChrome()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not supported")
    }

    private static func isChinesePreferred() -> Bool {
        guard let first = Locale.preferredLanguages.first?.lowercased() else { return false }
        return first.hasPrefix("zh")
    }

    private func setupChrome() {
        backgroundColor = .clear
        layer.shadowColor = UIColor(red: 0.14, green: 0.12, blue: 0.11, alpha: 1.0).cgColor
        layer.shadowOpacity = 0.12
        layer.shadowRadius = 18
        layer.shadowOffset = CGSize(width: 0, height: 6)

        effectView.translatesAutoresizingMaskIntoConstraints = false
        effectView.layer.cornerRadius = 30
        effectView.clipsToBounds = true
        if #unavailable(iOS 26.0) {
            effectView.layer.borderWidth = 0.75
            effectView.layer.borderColor = UIColor.white.withAlphaComponent(0.45).cgColor
        }
        addSubview(effectView)

        selectionPill.layer.cornerRadius = 24
        selectionPill.isUserInteractionEnabled = false
        effectView.contentView.addSubview(selectionPill)

        stack.axis = .horizontal
        stack.alignment = .fill
        stack.distribution = .fillEqually
        stack.spacing = 2
        stack.translatesAutoresizingMaskIntoConstraints = false
        effectView.contentView.addSubview(stack)

        NSLayoutConstraint.activate([
            effectView.leadingAnchor.constraint(equalTo: leadingAnchor),
            effectView.trailingAnchor.constraint(equalTo: trailingAnchor),
            effectView.topAnchor.constraint(equalTo: topAnchor),
            effectView.bottomAnchor.constraint(equalTo: bottomAnchor),
            stack.leadingAnchor.constraint(equalTo: effectView.contentView.leadingAnchor, constant: 6),
            stack.trailingAnchor.constraint(equalTo: effectView.contentView.trailingAnchor, constant: -6),
            stack.topAnchor.constraint(equalTo: effectView.contentView.topAnchor, constant: 4),
            stack.bottomAnchor.constraint(equalTo: effectView.contentView.bottomAnchor, constant: -4),
        ])

        for item in Self.items {
            let btn = makeButton(item: item)
            buttons.append(btn)
            stack.addArrangedSubview(btn)
        }
        addInteraction(UILargeContentViewerInteraction())
        reloadTitles()
    }

    private func makeButton(item: Item) -> UIButton {
        let btn = UIButton(type: .system)
        btn.tag = item.index
        btn.showsLargeContentViewer = true
        var cfg = UIButton.Configuration.plain()
        cfg.imagePlacement = .top
        cfg.imagePadding = 2
        cfg.contentInsets = NSDirectionalEdgeInsets(top: 6, leading: 4, bottom: 6, trailing: 4)
        cfg.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { attrs in
            var next = attrs
            next.font = .systemFont(ofSize: 10.5, weight: .medium)
            return next
        }
        btn.configuration = cfg
        btn.addTarget(self, action: #selector(handleTap(_:)), for: .touchUpInside)
        return btn
    }

    func reloadTitles() {
        let isZh = Self.isChinesePreferred()
        for (idx, btn) in buttons.enumerated() {
            let item = Self.items[idx]
            var cfg = btn.configuration
            let title = item.localizedTitle(isChinese: isZh)
            cfg?.title = title
            btn.accessibilityLabel = title
            btn.largeContentTitle = title
            btn.configuration = cfg
        }
        updatePalette()
    }

    func setSelectedIndex(_ index: Int, animated: Bool) {
        guard index >= 0 && index < buttons.count, index != selectedIndex else { return }
        selectedIndex = index
        updateSelection(animated: animated)
    }

    func setBarHidden(_ hidden: Bool, animated: Bool = true) {
        guard isBarHidden != hidden else { return }
        isBarHidden = hidden
        accessibilityElementsHidden = hidden
        isUserInteractionEnabled = !hidden
        let changes = {
            self.alpha = hidden ? 0.0 : 1.0
            self.transform = hidden ? CGAffineTransform(translationX: 0, y: 28) : .identity
        }
        if animated && !UIAccessibility.isReduceMotionEnabled {
            UIView.animate(
                withDuration: 0.28,
                delay: 0,
                usingSpringWithDamping: 0.88,
                initialSpringVelocity: 0.2,
                options: [.allowUserInteraction, .beginFromCurrentState],
                animations: changes
            )
        } else {
            changes()
        }
    }

    @objc private func handleTap(_ sender: UIButton) {
        let idx = sender.tag
        guard idx >= 0 && idx < Self.items.count else { return }
        haptic.impactOccurred()
        if idx != selectedIndex {
            selectedIndex = idx
            updateSelection(animated: true)
        }
        onSelect?(idx)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        updateSelection(animated: false)
    }

    override func traitCollectionDidChange(_ previousTraitCollection: UITraitCollection?) {
        super.traitCollectionDidChange(previousTraitCollection)
        updatePalette()
    }

    private func updatePalette() {
        let dark = traitCollection.userInterfaceStyle == .dark
        let accent = dark
            ? UIColor(red: 0xEE / 255.0, green: 0x6C / 255.0, blue: 0x45 / 255.0, alpha: 1.0)
            : UIColor(red: 0xD9 / 255.0, green: 0x4E / 255.0, blue: 0x28 / 255.0, alpha: 1.0)
        let inactive = dark
            ? UIColor.white.withAlphaComponent(0.68)
            : UIColor(red: 0x3D / 255.0, green: 0x37 / 255.0, blue: 0x31 / 255.0, alpha: 0.72)

        selectionPill.backgroundColor = dark
            ? UIColor.white.withAlphaComponent(0.14)
            : UIColor(red: 0xD4 / 255.0, green: 0x52 / 255.0, blue: 0x2E / 255.0, alpha: 0.11)

        // Subtle warm-stone / graphite scrim inside the glass capsule so scrolled recipe text
        // stays softly diffused instead of muddying icon legibility.
        effectView.contentView.backgroundColor = dark
            ? UIColor(red: 0x1A / 255.0, green: 0x19 / 255.0, blue: 0x17 / 255.0, alpha: 0.56)
            : UIColor(red: 0xFB / 255.0, green: 0xFA / 255.0, blue: 0xF7 / 255.0, alpha: 0.76)

        let symCfg = UIImage.SymbolConfiguration(pointSize: 17, weight: .regular)
        for (idx, btn) in buttons.enumerated() {
            let item = Self.items[idx]
            let active = idx == selectedIndex
            var cfg = btn.configuration
            cfg?.image = UIImage(systemName: active ? item.activeSymbol : item.symbol, withConfiguration: symCfg)
            cfg?.baseForegroundColor = active ? accent : inactive
            btn.configuration = cfg
            btn.largeContentImage = cfg?.image
            if active {
                btn.accessibilityTraits.insert(.selected)
            } else {
                btn.accessibilityTraits.remove(.selected)
            }
            btn.tintColor = active ? accent : inactive
        }
    }

    private func updateSelection(animated: Bool) {
        guard selectedIndex < buttons.count else { return }
        let target = buttons[selectedIndex]
        let frameInContent = stack.convert(target.frame, to: effectView.contentView)
        guard frameInContent.width > 1 else {
            updatePalette()
            return
        }
        let apply = {
            self.selectionPill.frame = frameInContent
            self.updatePalette()
        }
        if animated && !UIAccessibility.isReduceMotionEnabled {
            UIView.animate(
                withDuration: 0.34,
                delay: 0,
                usingSpringWithDamping: 0.80,
                initialSpringVelocity: 0.35,
                options: [.allowUserInteraction, .beginFromCurrentState],
                animations: apply
            )
        } else {
            apply()
        }
    }

    static func install(in host: UIView, onSelect: @escaping (Int) -> Void) -> MiseGlassTabBar {
        let bar = MiseGlassTabBar(frame: .zero)
        bar.translatesAutoresizingMaskIntoConstraints = false
        bar.onSelect = onSelect
        host.addSubview(bar)
        NSLayoutConstraint.activate([
            bar.leadingAnchor.constraint(equalTo: host.safeAreaLayoutGuide.leadingAnchor, constant: 16),
            bar.trailingAnchor.constraint(equalTo: host.safeAreaLayoutGuide.trailingAnchor, constant: -16),
            bar.bottomAnchor.constraint(equalTo: host.safeAreaLayoutGuide.bottomAnchor, constant: -4),
            bar.heightAnchor.constraint(equalToConstant: 60),
        ])
        return bar
    }
}
