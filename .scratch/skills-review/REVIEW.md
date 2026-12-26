# 15 个 Apple 平台 Skill 适用性评估（Mise，2026-12-26）

> 评估依据（均为实测，非推测）：
> - `apps/mobile/ios/App/` 下只有 3 个 Swift 文件共 184 行，import 仅有 `UIKit` / `AppKit` / `CloudKit` / `PhotosUI` / `UserNotifications` / `Foundation`；
>   **没有任何 SwiftUI、App Intents、FoundationModels、XCTest / Swift Testing 代码**。
> - iOS 部署目标 `IPHONEOS_DEPLOYMENT_TARGET = 16.0`；本机 Xcode 27.3。
> - UI 是 Rust + Ironside 的 GPU 自绘（Metal），系统原生控件经 Ironside `.native()` 桥接；
>   业务逻辑与状态机 100% 在 Rust 侧，Swift 侧只有 3 个薄适配器。
> - 仓库没有 `.entitlements` 文件；没有 C / ObjC 源文件（只有 1 个桥接头文件 `MiseBridge.h`）。
> - V2 规划：可插拔 `AiProvider`，其中一项是苹果 FoundationModels（见 `CONTEXT.md`）。

## 结论一览

| Skill | 现在能用 | 何时用 | 结论 |
|---|---|---|---|
| `device-interaction` | ✅ 立刻 | 本次真机联调 | **用**。唯一直接命中的 skill |
| `xctrace` | ✅ 立刻 | 性能分析时 | **用**。平台无关，Instruments 对 Metal / Rust 符号同样有效 |
| `audit-xcode-security-settings` | ⚠️ 部分 | 现在可做审计 | **只审计，暂不改**。能审 `MiseApp.xcodeproj` 的编译警告与静态分析项；Enhanced Security 针对 C/C++/ObjC/Swift，本工程 Swift 很少，收益有限 |
| `app-resizability` | ❌ | 仅当 Swift 壳需要适配窗口时 | 不适用。布局响应式在 Rust 侧（`LayoutMetrics` / `WindowSizeClass`）已实现；`MiseAppDelegate.swift` 只有 42 行。**但要记住 iOS 27 会忽略 `UIRequiresFullScreen`**，真机上要验证 |
| `macos-touch-gestures` | ❌ | 给 macOS 壳加触屏时 | 不适用。桌面壳是 `WinitHost` + Metal，触摸路由在 Ironside / winit 侧，不是 AppKit 视图 |
| `modernize-tests` | ❌ | 仓库出现 XCTest 时 | 不适用。仓库零 Swift 测试；Rust 测试走 `cargo test` |
| `swiftui-specialist` | ❌ | 写 SwiftUI 代码时 | 不适用。零 SwiftUI |
| `swiftui-whats-new-27` | ❌ | 同上 | 不适用。零 SwiftUI |
| `building-document-based-swiftui-applications` | ❌ | 用 SwiftUI 做文档型 App 时 | 不适用。`.mise` 包的读写在 Rust `crates/store/bundle/`，与 SwiftUI `DocumentGroup` 无关 |
| `app-intents-specialist` | ❌ | V2 做 Siri / 快捷指令时 | 暂不适用。零 App Intents |
| `app-intents-whats-new-27` | ❌ | 同上，且部署目标 ≥ 26/27 | 暂不适用 |
| `siri-app-integration` | ❌ | 同上，且需 iOS 27.3 | 暂不适用。部署目标 16.0，API 全部要 `@available` 门控 |
| `siri-evaluations` | ❌ | 已有 App Intents 后 | 暂不适用 |
| `foundation-models-specialist` | ❌ | **V2 接入 `AiProvider` 时** | 现在不适用，但这是 15 个里**最值得预留**的一个：V2 计划里的苹果 FoundationModels 正对应它 |
| `adopt-c-bounds-safety` | ❌ | 出现 C 源码时 | 不适用。仅 C 代码；仓库无 `.c` |

## 给后续 Agent 的行动清单

1. **现在**：真机验证走 `device-interaction`；遇到卡顿或掉帧走 `xctrace`。
2. **现在（可选）**：对 `MiseApp.xcodeproj` 跑一次 `audit-xcode-security-settings` 的只读审计，把发现记进本文件。
3. **V2 开工时**：先读 `foundation-models-specialist` 的 `references/apple-models.md`（可用性检查、端侧 vs Private Cloud Compute），
   再决定 `AiProvider` 的苹果实现。
4. **V2 若要做 Siri / 快捷指令**：`app-intents-specialist` + `app-intents-whats-new-27` + `siri-app-integration` 三个一起读，
   注意部署目标 16.0 意味着几乎所有新 API 都要 `@available` 门控，或把部署目标抬到 27.3。
5. **红线提醒**：以上 skill 都不能改变架构边界 —— 业务状态与合并逻辑留在 Rust，Apple 侧只做薄适配器
   （`.agents/rules/mise-architecture.md` 第 3 节）。不要因为某个 skill 推荐 SwiftUI / SwiftData 就把逻辑搬到 Swift。
