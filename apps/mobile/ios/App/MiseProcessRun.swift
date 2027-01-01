import CryptoKit
import Foundation
import QuartzCore

/// One controlled stage per app process. The UUID addresses only this run's temporary seed copies.
struct MiseProcessRun {
    enum Stage: String { case seed, measure, finish }

    let stage: Stage
    let tier: Int
    let run: Int
    let directory: URL

    init?(arguments: [String]) {
        guard arguments.contains("--mise-perf-bench"),
              let i = arguments.firstIndex(of: "--process-run"), i + 4 < arguments.count,
              let id = UUID(uuidString: arguments[i + 1]),
              let stage = Stage(rawValue: arguments[i + 2]),
              let tier = Int(arguments[i + 3]), let run = Int(arguments[i + 4]),
              stage == .measure ? ([4, 340, 3000].contains(tier) && run >= 0) : (tier == 0 && run == 0)
        else { return nil }
        self.stage = stage
        self.tier = tier
        self.run = run
        directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("mise-process-" + id.uuidString, isDirectory: true)
    }

    // Convert the kernel's process birth timestamp to the Metal presentation clock once.
    static func processStart() -> Double? {
        var info = kinfo_proc()
        var length = MemoryLayout<kinfo_proc>.stride
        var keys = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]
        guard sysctl(&keys, 4, &info, &length, nil, 0) == 0,
              length == MemoryLayout<kinfo_proc>.stride else { return nil }
        let birth = info.kp_proc.p_un.__p_starttime
        let now = CACurrentMediaTime()
        let age = Date().timeIntervalSince1970 - (Double(birth.tv_sec) + Double(birth.tv_usec) / 1e6)
        guard age >= 0, age < 60 else { return nil }
        return now - age
    }

    @MainActor
    func execute(meta: [String: Any], seed: (URL, Int) async throws -> URL,
                 measure: (Int, Int, URL, URL, Double?) async -> [String: Any]?) async throws -> Int32 {
        let fm = FileManager.default
        let marker = directory.appendingPathComponent(".process-benchmark")
        defer { fflush(stdout) }
        if stage == .seed {
            try fm.createDirectory(at: directory, withIntermediateDirectories: false)
            do {
                try Data().write(to: marker, options: .withoutOverwriting)
                for n in [3000, 340, 4] { _ = try await seed(directory, n) }
            } catch {
                try? fm.removeItem(at: directory)
                throw error
            }
            print("MISE_PROCESS_READY")
            return 0
        }
        guard fm.fileExists(atPath: marker.path) else { return 2 }
        if stage == .finish {
            try fm.removeItem(at: directory)
            print("MISE_PROCESS_DONE")
            return 0
        }
        guard let start = Self.processStart() else {
            print("MISE_PERF_FAIL no process birth timestamp")
            return 2
        }
        let source = directory.appendingPathComponent("tier-\(tier)")
        let trial = await measure(tier, run, source, directory, start)
        var result = trial ?? ["n": tier, "run": run, "failure": "incomplete trial"]
        result["pid"] = getpid()
        result["launch_id"] = UUID().uuidString
        // Hash only after the timed interactions and RSS snapshot.
        guard let executable = Bundle.main.executableURL else { return 2 }
        let binary = try Data(contentsOf: executable, options: .mappedIfSafe)
        var header = meta
        header["sha256"] = SHA256.hash(data: binary).map { String(format: "%02x", $0) }.joined()
        header["cold_origin"] = "kernel-process-start"
        header["harness"] = "ios-process-metal-present-callback"
        for (prefix, object) in [("META", header), ("ROW", result)] {
            let data = try JSONSerialization.data(withJSONObject: object)
            print("MISE_PROCESS_" + prefix + " " + String(decoding: data, as: UTF8.self))
        }
        return 0
    }
}

/// Re-submit a blank surface with bounded backoff. The original launch clock and
/// deadline stay unchanged. Do not consume an attempt while the scene is inactive.
struct FirstFrameRecovery {
    private var lastSubmission: Double
    private var attempts = 0

    init(submitted: Double) { lastSubmission = submitted }

    mutating func shouldRetry(now: Double, active: Bool, discarded: Bool) -> Bool {
        guard active, attempts < 5 else { return false }
        let delay = 0.04 * Double(1 << attempts)
        guard now - lastSubmission >= (discarded ? delay : max(0.15, delay)) else { return false }
        attempts += 1
        lastSubmission = now
        return true
    }
}
