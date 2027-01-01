import Foundation
import Metal
import ObjectiveC.runtime
import QuartzCore
import UIKit

/// Controlled physical-device Release performance harness.
/// Activated ONLY when launched with `--mise-perf-bench`; completely inert on normal user launches.
enum MisePerfConfig {
    static var isEnabled: Bool {
        ProcessInfo.processInfo.arguments.contains("--mise-perf-bench")
    }

    static var trials: Int {
        let args = ProcessInfo.processInfo.arguments
        if let idx = args.firstIndex(of: "--trials"), idx + 1 < args.count,
           let value = Int(args[idx + 1]), value > 0 {
            return value
        }
        return 30
    }

    static var outputFileName: String {
        let args = ProcessInfo.processInfo.arguments
        if let idx = args.firstIndex(of: "--out"), idx + 1 < args.count {
            return args[idx + 1]
        }
        return "mise-perf-ios.jsonl"
    }

    static var gitRevision: String {
        let args = ProcessInfo.processInfo.arguments
        if let idx = args.firstIndex(of: "--git"), idx + 1 < args.count {
            return args[idx + 1]
        }
        return "unknown"
    }

    static func hardwareModel() -> String {
        var sysinfo = utsname()
        uname(&sysinfo)
        return withUnsafePointer(to: &sysinfo.machine) {
            $0.withMemoryRebound(to: CChar.self, capacity: 1) {
                String(cString: $0)
            }
        }
    }

    static func maxRssBytes() -> Int64 {
        var usage = rusage()
        if getrusage(RUSAGE_SELF, &usage) == 0 {
            return Int64(usage.ru_maxrss)
        }
        return 0
    }
}

private final class MiseMetalProbeState: @unchecked Sendable {
    static let shared = MiseMetalProbeState()
    private let lock = NSLock()
    private var installed = false
    private var currentAction = "cold"
    private var frames: [(Double, Double, Int64)] = []
    private var acquisitions: [(Double, String)] = []

    func installOnce() {
        lock.lock()
        defer { lock.unlock() }
        guard !installed else { return }
        installed = true
        guard let orig = class_getInstanceMethod(CAMetalLayer.self, #selector(CAMetalLayer.nextDrawable)),
              let swiz = class_getInstanceMethod(CAMetalLayer.self, #selector(CAMetalLayer.misePerf_nextDrawable))
        else { return }
        method_exchangeImplementations(orig, swiz)
    }

    func reset(action: String = "cold") {
        lock.lock()
        currentAction = action
        frames.removeAll(keepingCapacity: true)
        acquisitions.removeAll(keepingCapacity: true)
        lock.unlock()
    }

    func setAction(_ action: String) {
        lock.lock()
        currentAction = action
        lock.unlock()
    }

    func recordAcquire(_ acquired: Double) {
        lock.lock()
        acquisitions.append((acquired, currentAction))
        lock.unlock()
    }

    func recordPresented(acquired: Double, presented: Double, rss: Int64) {
        lock.lock()
        frames.append((acquired, presented, rss))
        lock.unlock()
    }

    func hasPresented(action: String, since start: Double) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        var actionMap: [Double: String] = [:]
        actionMap.reserveCapacity(acquisitions.count)
        for (acq, act) in acquisitions {
            actionMap[acq] = act
        }
        for (acq, shown, _) in frames {
            if acq >= start && shown >= acq && shown > 0 {
                if action == "cold" || actionMap[acq] == action {
                    return true
                }
            }
        }
        return false
    }

    func snapshot() -> (frames: [(Double, Double, Int64)], acquisitions: [(Double, String)]) {
        lock.lock()
        defer { lock.unlock() }
        return (frames, acquisitions)
    }
}

private extension CAMetalLayer {
    @objc func misePerf_nextDrawable() -> CAMetalDrawable? {
        guard let drawable = self.misePerf_nextDrawable() else { return nil }
        let acquired = CACurrentMediaTime()
        MiseMetalProbeState.shared.recordAcquire(acquired)
        drawable.addPresentedHandler { presentedDrawable in
            let rss = MisePerfConfig.maxRssBytes()
            MiseMetalProbeState.shared.recordPresented(
                acquired: acquired,
                presented: presentedDrawable.presentedTime,
                rss: rss
            )
        }
        return drawable
    }
}

private final class ScrollTickDriver: NSObject {
    private let handle: OpaquePointer
    private let physX: Float
    private let startY: Float
    private let deltaY: Float
    private var warmup = 3
    var clockStart = CACurrentMediaTime()
    private var step = 0
    private var curY: Float
    private var displayLink: CADisplayLink?
    private let onStart: (Double) -> Void
    private let onTick: (Double, String) -> Void
    private let onFinish: (Double) -> Void

    init(
        handle: OpaquePointer,
        physX: Float,
        startY: Float,
        deltaY: Float,
        onStart: @escaping (Double) -> Void,
        onTick: @escaping (Double, String) -> Void,
        onFinish: @escaping (Double) -> Void
    ) {
        self.handle = handle
        self.physX = physX
        self.startY = startY
        self.deltaY = deltaY
        self.curY = startY
        self.onStart = onStart
        self.onTick = onTick
        self.onFinish = onFinish
    }

    func start() {
        let link = CADisplayLink(target: self, selector: #selector(tick(_:)))
        if #available(iOS 15.0, *) {
            link.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 60, preferred: 60)
        }
        displayLink = link
        link.add(to: .main, forMode: .common)
    }

    @objc private func tick(_ link: CADisplayLink) {
        if warmup > 0 {
            warmup -= 1
            return
        }
        let now = CACurrentMediaTime()
        let tsMs = UInt64(max(0, now - clockStart) * 1000.0)
        if step == 0 {
            onStart(now)
            let result = ironside_app_on_touch_at(handle, 0, physX, curY, tsMs)
            if result < 0 { onTick(now, "INVALID touch") }
        }
        if step < 60 {
            let goingDown = (step % 6) < 3
            // Finger moves up (negative Y) to scroll content down, matching macOS wheel down/up.
            curY += goingDown ? -deltaY : deltaY
            let result = ironside_app_on_touch_at(handle, 1, physX, curY, tsMs)
            if result < 0 { onTick(now, "INVALID touch") }
            let changed = result == 1
            _ = ironside_app_sync_if_dirty(handle)
            _ = ironside_app_render_frame(handle)
            let dir = goingDown ? "down" : "up"
            onTick(CACurrentMediaTime(), "ACK \(dir) \(changed ? "true" : "false")")
            step += 1
        } else {
            let result = ironside_app_on_touch_at(handle, 2, physX, curY, tsMs)
            if result < 0 { onTick(now, "INVALID touch") }
            link.invalidate()
            displayLink = nil
            onFinish(CACurrentMediaTime())
        }
    }
}

@MainActor
final class MisePerfHostViewController: UIViewController {
    private var activeChild: IronsideViewController?
    private var scrollDriver: ScrollTickDriver?
    private var started = false

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        UIApplication.shared.isIdleTimerDisabled = true
        MiseMetalProbeState.shared.installOnce()
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        guard !started else { return }
        started = true
        Task { @MainActor in
            do {
                let status = try await self.runMatrix()
                exit(status)
            } catch {
                print("MISE_PERF_FAIL \(error)")
                exit(2)
            }
        }
    }

    private func seedTier(root: URL, n: Int) async throws -> URL {
        let fm = FileManager.default
        let dir = root.appendingPathComponent("tier-\(n)", isDirectory: true)
        try fm.createDirectory(at: dir, withIntermediateDirectories: true)
        let sentinel = dir.appendingPathComponent(".performance")
        try Data().write(to: sentinel, options: .withoutOverwriting)
        let count = UInt32(n)
        let seeded = await Task.detached(priority: .userInitiated) {
            dir.path.withCString { mise_mobile_perf_seed_tier($0, count) }
        }.value
        guard seeded else {
            throw NSError(domain: "MisePerf", code: 1, userInfo: [NSLocalizedDescriptionKey: "seed tier failed"])
        }
        print("MISE_PERF_SEED recipes=\(count)")
        return dir
    }

    private func mountChild() -> (IronsideViewController, OpaquePointer?) {
        let vc = IronsideViewController(registeredAppName: "mise")
        addChild(vc)
        vc.view.frame = view.bounds
        vc.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(vc.view)
        vc.didMove(toParent: self)
        vc.view.setNeedsLayout()
        vc.view.layoutIfNeeded()
        let width = MiseGlassTabBar.contentWidth(in: view)
        if width > 0 {
            mise_mobile_set_viewport_width(width)
        }
        let safe = view.safeAreaInsets
        mise_mobile_set_safe_area(Float(safe.top), Float(safe.bottom))
        activeChild = vc
        let bridge = vc.view.subviews.compactMap { $0 as? IronsideTextInputBridge }.first
        return (vc, bridge?.appHandle)
    }

    private func unmountChild() {
        guard let vc = activeChild else { return }
        (vc.view as? IronsideMetalView)?.invalidate()
        vc.willMove(toParent: nil)
        vc.view.removeFromSuperview()
        vc.removeFromParent()
        activeChild = nil
    }

    private func waitForPresented(action: String, since start: Double, handle: OpaquePointer?, timeout: Double = 8.0) async -> Bool {
        let deadline = CACurrentMediaTime() + timeout
        var lastNudge = CACurrentMediaTime()
        var recovery = FirstFrameRecovery(submitted: lastNudge)
        while CACurrentMediaTime() < deadline {
            if MiseMetalProbeState.shared.hasPresented(action: action, since: start) {
                return true
            }
            let now = CACurrentMediaTime()
            if let handle {
                var redraw = false
                if action == "cold", let metal = activeChild?.view as? IronsideMetalView {
                    let active = metal.window?.windowScene?.activationState == .foregroundActive
                    let trace = MiseMetalProbeState.shared.snapshot()
                    let discarded = !trace.frames.isEmpty && trace.frames.count == trace.acquisitions.count
                        && trace.frames.allSatisfy { $0.1 <= 0 }
                    if recovery.shouldRetry(now: now, active: active, discarded: discarded) {
                        print("MISE_PERF_LAYOUT_RETRY")
                        metal.resizeSurface(handle: handle)
                        redraw = true
                    }
                }
                if redraw || now - lastNudge > 0.15 {
                    lastNudge = now
                    _ = ironside_app_sync_if_dirty(handle)
                    _ = ironside_app_render_frame(handle)
                }
            }
            try? await Task.sleep(nanoseconds: 5_000_000)
        }
        return false
    }

    private func runScroll(handle: OpaquePointer, marks: inout [String: Double], receipts: inout [(Double, String)]) async {
        let scale = Float(view.window?.windowScene?.screen.scale ?? 3.0)
        let physX = Float(view.bounds.midX) * scale
        let startY = Float(view.bounds.height * 0.62) * scale
        let deltaY = Float(80.0) * scale

        let clockStart = marks["cold"] ?? CACurrentMediaTime()
        var capturedStart = CACurrentMediaTime()
        var capturedEnd = capturedStart
        var wheelReceipts: [(Double, String)] = []

        let metalView = activeChild?.view as? IronsideMetalView
        metalView?.setPaused(true)
        defer { metalView?.setPaused(false) }

        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            let driver = ScrollTickDriver(
                handle: handle,
                physX: physX,
                startY: startY,
                deltaY: deltaY,
                onStart: { ts in capturedStart = ts },
                onTick: { ts, msg in wheelReceipts.append((ts, msg)) },
                onFinish: { ts in
                    capturedEnd = ts
                    self.scrollDriver = nil
                    continuation.resume()
                }
            )
            driver.clockStart = clockStart
            self.scrollDriver = driver
            driver.start()
        }
        marks["scroll"] = capturedStart
        marks["end"] = capturedEnd
        receipts.append(contentsOf: wheelReceipts)
    }

    private func runTrial(n: Int, run: Int, sourceDir: URL, scratchRoot: URL, processStart: Double? = nil) async -> [String: Any]? {
        let fm = FileManager.default
        let workDir = scratchRoot.appendingPathComponent("work-\(n)-\(run)", isDirectory: true)
        try? fm.removeItem(at: workDir)
        do {
            try fm.copyItem(at: sourceDir, to: workDir)
        } catch {
            print("MISE_PERF_ERROR copy \(error)")
            return nil
        }
        defer {
            unmountChild()
            try? fm.removeItem(at: workDir)
        }

        let resetOk = workDir.path.withCString { mise_mobile_perf_reset_data_dir($0) }
        guard resetOk else { print("MISE_PERF_REASON reset_failed"); return nil }

        MiseMetalProbeState.shared.reset(action: "cold")
        var marks: [String: Double] = ["cold": processStart ?? CACurrentMediaTime()]
        var receipts: [(Double, String)] = []

        func traceRow(_ failure: String? = nil) -> [String: Any] {
            let snap = MiseMetalProbeState.shared.snapshot()
            var row: [String: Any] = [
                "n": n,
                "run": run,
                "marks": marks,
                "frames": snap.frames.map { [$0.0, $0.1, $0.2] as [Any] },
                "receipts": receipts.map { [$0.0, $0.1] as [Any] },
                "acquisitions": snap.acquisitions.map { [$0.0, $0.1] as [Any] },
            ]
            if let failure { row["failure"] = failure }
            return row
        }

        let (_, handle) = mountChild()
        guard let handle else { return traceRow("no_handle") }
        _ = ironside_app_sync_if_dirty(handle)
        _ = ironside_app_render_frame(handle)
        guard await waitForPresented(action: "cold", since: marks["cold"]!, handle: handle) else {
            let trace = MiseMetalProbeState.shared.snapshot()
            let zero = trace.frames.filter { $0.1 <= 0 }.count
            let active = view.window?.windowScene?.activationState == .foregroundActive
            print("MISE_PERF_REASON cold_timeout active=\(active) state=\(ironside_app_state(handle)) acquired=\(trace.acquisitions.count) callbacks=\(trace.frames.count) zero=\(zero)")
            return traceRow("cold_timeout")
        }

        for action in ["shop", "check", "restore"] {
            try? await Task.sleep(nanoseconds: 40_000_000)
            marks[action] = CACurrentMediaTime()
            let ok = action.withCString { mise_mobile_perf_action($0) }
            guard ok else { return traceRow("action_\(action)_failed") }
            MiseMetalProbeState.shared.setAction(action)
            receipts.append((CACurrentMediaTime(), "ACK \(action) true"))
            _ = ironside_app_sync_if_dirty(handle)
            _ = ironside_app_render_frame(handle)
            guard await waitForPresented(action: action, since: marks[action]!, handle: handle) else {
                return traceRow("\(action)_timeout")
            }
        }

        try? await Task.sleep(nanoseconds: 80_000_000)
        await runScroll(handle: handle, marks: &marks, receipts: &receipts)

        guard !receipts.contains(where: { $0.1 == "INVALID touch" }),
              receipts.contains(where: { $0.1 == "ACK down true" || $0.1 == "ACK up true" })
        else { return traceRow("invalid_scroll") }
        try? await Task.sleep(nanoseconds: 150_000_000)
        marks["input"] = CACurrentMediaTime()
        let inputOk = "input".withCString { mise_mobile_perf_action($0) }
        guard inputOk else { return traceRow("action_input_failed") }
        MiseMetalProbeState.shared.setAction("input")
        receipts.append((CACurrentMediaTime(), "ACK input true"))
        _ = ironside_app_sync_if_dirty(handle)
        _ = ironside_app_render_frame(handle)
        guard await waitForPresented(action: "input", since: marks["input"]!, handle: handle) else {
            return traceRow("input_timeout")
        }
        try? await Task.sleep(nanoseconds: 50_000_000)

        return traceRow()
    }

    private func appendJsonLine(_ dict: [String: Any], to url: URL) throws {
        let data = try JSONSerialization.data(withJSONObject: dict, options: [])
        var line = data
        line.append(0x0A)
        if FileManager.default.fileExists(atPath: url.path) {
            let handle = try FileHandle(forWritingTo: url)
            defer { try? handle.close() }
            try handle.seekToEnd()
            try handle.write(contentsOf: line)
        } else {
            try line.write(to: url, options: .atomic)
        }
    }

    private func runMatrix() async throws -> Int32 {
        let fm = FileManager.default
        defer { _ = mise_mobile_perf_reset_data_dir(nil) }
        #if DEBUG
        let profile = "debug"
        #else
        let profile = "release"
        #endif

        let maxHz = view.window?.windowScene?.screen.maximumFramesPerSecond ?? UIScreen.main.maximumFramesPerSecond
        let meta: [String: Any] = [
            "platform": "ios",
            "profile": profile,
            "harness": "ios-metal-present-callback",
            "system": "\(UIDevice.current.systemName) \(UIDevice.current.systemVersion)",
            "model": MisePerfConfig.hardwareModel(),
            "device_name": UIDevice.current.model,
            "max_hz": maxHz,
            "git": MisePerfConfig.gitRevision,
            "bundle_id": Bundle.main.bundleIdentifier ?? "unknown",
        ]
        let args = ProcessInfo.processInfo.arguments
        if args.contains("--process-run") {
            guard let process = MiseProcessRun(arguments: args) else { return 2 }
            return try await process.execute(meta: meta, seed: seedTier, measure: runTrial)
        }
        let docs = fm.urls(for: .documentDirectory, in: .userDomainMask).first!
        let name = MisePerfConfig.outputFileName
        guard name.hasPrefix("mise-"), name.hasSuffix(".jsonl"), !name.contains("/") else {
            return 2
        }
        let outUrl = docs.appendingPathComponent(name)
        guard !fm.fileExists(atPath: outUrl.path) else {
            print("MISE_PERF_FAIL output already exists")
            return 2
        }

        let scratchRoot = fm.temporaryDirectory.appendingPathComponent("mise-perf-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: scratchRoot, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: scratchRoot) }

        try appendJsonLine(meta, to: outUrl)
        print("MISE_PERF_META model=\(MisePerfConfig.hardwareModel()) system=\(UIDevice.current.systemVersion) hz=\(maxHz) profile=\(profile)")

        let trials = MisePerfConfig.trials
        for n in [3000, 340, 4] {
            guard let sourceDir = try? await seedTier(root: scratchRoot, n: n) else {
                print("MISE_PERF_FAIL seed tier \(n)")
                return 2
            }
            var completed = 0
            let attempts = trials + max(2, trials / 3)
            for attempt in 0..<attempts {
                var row = await runTrial(n: n, run: completed, sourceDir: sourceDir, scratchRoot: scratchRoot)
                    ?? ["n": n, "failure": "incomplete trial"]
                row["attempt"] = attempt
                try appendJsonLine(row, to: outUrl)
                if row["failure"] == nil {
                    completed += 1
                    print("MISE_PERF_PROGRESS n=\(n) completed=\(completed)/\(trials) attempt=\(attempt)")
                    if completed >= trials {
                        break
                    }
                } else {
                    print("MISE_PERF_RETRY n=\(n) attempt=\(attempt)")
                    if completed + attempts - attempt - 1 < trials { break }
                }
            }
            if completed < trials {
                print("MISE_PERF_FAIL incomplete tier \(n): \(completed)/\(trials)")
                return 3
            }
        }
        print("MISE_PERF_DONE \(MisePerfConfig.outputFileName)")
        fflush(stdout)
        try? await Task.sleep(nanoseconds: 200_000_000)
        return 0
    }
}

#if MISE_LAN_REHEARSAL
@MainActor
enum LanRehearsal {
    static let requested = CommandLine.arguments.contains("--mise-lan-test")

    static func run(in scene: UIWindowScene) -> UIWindow {
        let window = UIWindow(windowScene: scene)
        let controller = UIViewController()
        let label = UILabel()
        label.backgroundColor = .systemBackground
        label.textColor = .label
        label.textAlignment = .center
        label.text = "Mise · 局域网同步测试"
        controller.view = label
        window.rootViewController = controller
        window.makeKeyAndVisible()
        return window
    }

    private nonisolated static func collectExports(in directory: URL) -> Bool {
        do {
            let destination = directory.appendingPathComponent("exports")
            try FileManager.default.createDirectory(at: destination, withIntermediateDirectories: false)
            var names = Set<String>()
            while let raw = mise_mobile_poll_host_action() {
                defer { mise_string_free(raw) }
                let data = Data(String(cString: raw).utf8)
                guard let request = try JSONSerialization.jsonObject(with: data) as? [String: Any],
                      request["action"] as? String == "export_recipe",
                      let recipe = RecipeExport(request),
                      names.insert(recipe.fileName).inserted else { return false }
                let file = try TemporaryRecipeFile(recipe)
                try withExtendedLifetime(file) {
                    try FileManager.default.copyItem(at: file.url, to: destination.appendingPathComponent(recipe.fileName))
                }
            }
            return names == ["Mise.mise", "Mise.md", "Mise.jsonld"]
        } catch {
            return false
        }
    }

    private static var started = false
    static func startOnce() {
        guard !started else { return }
        started = true
        guard let index = CommandLine.arguments.firstIndex(of: "--mise-lan-test"),
              CommandLine.arguments.count == index + 3,
              let run = UUID(uuidString: CommandLine.arguments[index + 1]) else { return }
        let stage = CommandLine.arguments[index + 2]
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(run.uuidString)
        DispatchQueue.global(qos: .userInitiated).async {
            let ok = mise_lan_rehearse(directory.path, stage) && (stage != "export" || collectExports(in: directory))
            print("MISE_LAN result=\(ok)")
            fflush(stdout)
            exit(ok ? 0 : 1)
        }
    }
}
#endif
