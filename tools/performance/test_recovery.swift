// Compile together with App/MiseProcessRun.swift on macOS.
import Foundation

@main
struct FirstFrameTests {
    static func main() {
        let args = ["Mise", "--mise-perf-bench", "--process-run", UUID().uuidString, "measure", "340", "1"]
        precondition(MiseProcessRun(arguments: args)?.tier == 340)
        for bad in [Array(args.dropLast()), args.map { $0 == args[3] ? "../data" : $0 },
                    args.map { $0 == "340" ? "0" : $0 }, args.map { $0 == "1" ? "-1" : $0 }] {
            precondition(MiseProcessRun(arguments: bad) == nil)
        }
        precondition(MiseProcessRun.processStart() != nil)

        var policy = FirstFrameRecovery(submitted: 10)
        precondition(!policy.shouldRetry(now: 10.01, active: true, discarded: true))
        precondition(!policy.shouldRetry(now: 10.2, active: false, discarded: true))
        precondition(policy.shouldRetry(now: 10.21, active: true, discarded: true))
        precondition(!policy.shouldRetry(now: 10.22, active: true, discarded: true))
        precondition(policy.shouldRetry(now: 10.31, active: true, discarded: true))
        precondition(policy.shouldRetry(now: 10.5, active: true, discarded: true))
        precondition(policy.shouldRetry(now: 10.9, active: true, discarded: true))
        precondition(policy.shouldRetry(now: 11.6, active: true, discarded: true))
        precondition(!policy.shouldRetry(now: 14, active: true, discarded: true))

        var waiting = FirstFrameRecovery(submitted: 20)
        precondition(!waiting.shouldRetry(now: 20.10, active: true, discarded: false))
        precondition(waiting.shouldRetry(now: 20.16, active: true, discarded: false))
    }
}
