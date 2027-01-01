# 0010: 无头共享运行时总控（`mise-runtime`）与桌面/移动/生态分壳架构

## 状态

已采纳 - 2026-12-28（部分由 [ADR-0014](0014-focus-apple-loop-and-prune-unused-surface.md) 修订：原 `crates/ui` 已归档移出默认 Workspace 构建链路，唯一业务在用的 `SegmentedPills` 收口至 `crates/features`）。本 ADR 延续 ADR-0001（Local-First SQLite 单一真源）、ADR-0003（`KernelApp` 与审批守卫）及 Ironside ADR-0042 / ADR-0043（运行期 `TargetPlatform` 与编译期 `Platform Slice`），正式确立 Mise 共享核心、共享业务 UI、桌面/移动独立端壳与跨端原生生态适配层的分层边界。

## 背景

在早期迭代中，原 `crates/app` 同时承担了持久化引导（`AgentKernel<MiseKernelApp>` + `MisePluginHost`）、`PlatformCapabilities` 端口定义、业务视图、桌面/移动混写导航壳与静态菜谱图片；原 `packages/ui` 以非 Rust 惯例目录独立于 `crates/`；原 `apps/desktop/src/main.rs` 持有专属帧/计时器循环却漏接内置菜谱纹理，而原 `apps/mobile/bridge` 写死 `390pt` 宽度且缺少计时器步进；同时标有 `#if os(iOS) ... #elseif os(macOS)` 的 `MiseAppleCapabilities.swift`、`CloudKitSyncTransport.swift` 与 `Intents/` 被关在 `apps/mobile/ios/App/` 目录内且停留在内存假数据。

## 决策

1. **核心端口统一沉淀到 `crates/core`**：
   - 将 `PlatformCapabilities` 与 `ScheduledNotification` 从 UI 层下沉至 `crates/core/src/capabilities.rs`，与 `SyncTransport`、`AiProvider` 并列构成纯领域六边形端口。
2. **新增独立无头装配层 `crates/runtime`（`mise-runtime`）**：
   - 因 `mise-plugins` 依赖 `mise-kernel`（禁止循环依赖），在二者之上设立纯无头运行时总控 `MiseRuntime`，统一负责数据目录解析、SQLite 打开与 `StarterPack` 一次播种、插件注册、类型化人类 `Action` 派发、`CookingTimer` 时钟步进与 OS 能力联动，以及面向 Apple `AppIntents` / `CloudKitSyncTransport` 的窄 JSON 桥接协议（`dispatch_bridge_json`）。
   - `apps/desktop`、`apps/mobile/ffi` 与 `apps/cli` 共同复用 `mise-runtime`，消除 UI 视图绕过内核直接改内存导致的双轨漂移。
3. **统一 Rust 共享库到 `crates/`，纯化 `crates/features`（`mise-features`）**：
   - 将 `packages/ui` 迁入 `crates/ui`（包名保持 `mise-ui`）。
   - 将原 `crates/app` 重构纯化为 `crates/features`（`mise-features`），仅保留 Design Tokens（`theme/`）、内置菜谱图与统一 `BitmapTextureRegistry` 构造（`media.rs`）、纯共享业务视图（`views/`）以及共享自适应布局积木（`adaptive.rs`：`card_grid` 多列网格与 `master_detail_split` 双栏分屏），不再持有桌面或移动导航外框。
4. **桌面端与移动端端壳物理分离（彼此零横向依赖）**：
   - `apps/desktop`（`mise-desktop`）：承载桌面专属工作台壳（左侧常驻 `DesktopSidebar`、顶部工作区工具栏、多列网格与 Master-Detail 双栏切换、`WinitHost` 启动与 `BitmapTextureRegistry` 自动同步）以及编译期 `platform/{macos,other}.rs` Platform Slice。
   - `apps/mobile/shell`（`mise-mobile-shell`，纯 `rlib`）：承载移动端触控优先壳（iPhone `< 600pt` Large Title + 固定 4-Tab 底部栏；iPad 横屏 `>= 600pt` 顶部胶囊导航 + 复用 `mise_features::master_detail_split` 的双栏 Master-Detail），零 `winit`、零 C-ABI 符号，支持无头测试与跨端截图审计。
   - `apps/mobile/ffi`（`mise-mobile-ffi`，`staticlib`）：替代原 `apps/mobile/bridge`，在零 `winit`/零 Web DOM 约束下导出 `mise_mobile_register`、`mise_mobile_set_viewport_width`、`mise_mobile_tick`、`mise_mobile_set_entitlement`、`mise_mobile_dispatch_bridge_json` 与 `mise_string_free`。
5. **按 OS 生态抽离 `platforms/apple/MiseAppleKit`**：
   - 将 iOS 与 macOS 共用的 `MiseAppleCapabilities.swift`、`CloudKitSyncTransport.swift`、`Intents/` 与新增真实桥接 `MiseRustBridge.swift`（`MiseRustIntentBridge` + `MiseRustSyncBridge`）迁入本地 Swift Package `platforms/apple/MiseAppleKit`（支持 `.iOS(.v16)` 与 `.macOS(.v13)`）。
   - `apps/mobile/ios` 瘦身为纯 iOS 启动壳，并在 `MiseAppDelegate` / `MiseMobileHostController` 中真实接通实时宽度回传（支持 iPad 横屏/分屏）、计时器步进、StoreKit 2 权益同步与冷启动安全的 SQLite `AppIntents`。
6. **独立内部工程工具 `tools/visual-audit`**：
   - 将原 `apps/desktop/examples/render_audit.rs` 迁出至 `tools/visual-audit`（`mise-visual-audit`），同时挂载 `DesktopApp`（1200×780 / 1040×760）与 `MobileApp`（iPhone 390×844 + iPad 横屏 1024×768）输出 2x Retina 视觉审计截图，并同步 `mdsg` 覆盖全部三处 UI crate。

## 后果

- 业务状态、插件、持久化、计时器与原生意图桥彻底收敛为单一真源，跨端行为一致且可 100% 无头测试。
- 桌面端获得真正的侧边栏、多列摄影网格与双栏 Master-Detail 工作台体验，iPad 横屏无缝复用双栏 Master-Detail，iPhone 保持原生 4-Tab 单手触控体验。
- Apple 生态原生代码不再锁死在 iOS 子目录，未来 macOS 原生 `.app` 打包及 Android / HarmonyOS 扩展可直接沿 `platforms/` 与 `apps/mobile/{android,harmonyos}` 对称接入。
