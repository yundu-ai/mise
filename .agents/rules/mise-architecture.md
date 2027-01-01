---
name: mise-architecture
description: Mise 五层单向跨端架构（共享核心库、无头运行时、共享 UI 积木、独立桌面/移动壳、跨端原生生态包与内部工程工具）、跨端代码归属判定红线、模块化规范与提交前质量门禁。在修改或新增 crates/、apps/、platforms/ 或 tools/ 下任何代码时必须遵守。
---

# Mise 跨端架构与编码规范（`crates/` + `apps/` + `platforms/` + `tools/`）

## 1. 五层单向跨端架构（ADR-0010）

Mise 采用「共享核心与 UI 库（`crates/`）+ 独立端壳（`apps/`）+ 跨端原生生态适配包（`platforms/`）+ 内部工程工具（`tools/`）」的扁平 Cargo Workspace 结构。`crates/` 目录名不重复 `mise-` 前缀（包名统一为 `mise-*`），全仓严格遵守自底向上的单向依赖，严禁下层反向依赖上层，严禁端壳之间横向依赖：

```text
mise/
├── Cargo.toml                  # 虚拟 Cargo Workspace 根（仅管理 Rust 成员）
├── crates/                     # 共享纯 Rust 库（100% 跨平台、零窗口/零 OS SDK）
│   ├── core/                   # L1 mise-core: 纯领域模型、Schema 契约与三大端口 (SyncTransport / AiProvider / PlatformCapabilities)
│   ├── store/                  # L2 mise-store: 本地 SQLite 单一真源、HLC-LWW 同步引擎、异步 outbox 桥、MediaStore+GC、.mise v2
│   ├── kernel/                 # L2 mise-kernel: 无头 MiseKernelApp、类型化 Action、SemanticTree、RecipeDraft/Approval 守卫
│   ├── plugins/                # L2 mise-plugins: 沙箱插件宿主、4 类扩展点与 CookLikeHOC 官方参考插件
│   ├── runtime/                # L3 mise-runtime: 无头运行时总控（SQLite/StarterPack 引导、动作派发、计时步进、原生 JSON 桥）
│   ├── ui/                     # L4 mise-ui（已按 ADR-0014 归档移出默认 Workspace；在用 SegmentedPills 已收口至 crates/features）
│   └── features/               # L4 mise-features: 共享业务 UI 积木（theme/、controls/、media.rs、adaptive.rs、state/、views/）
├── apps/                       # 独立端壳与应用入口（彼此零横向依赖）
│   ├── desktop/                # L5 mise-desktop: 桌面工作台壳（左侧 Sidebar、工具栏、2–3 列网格、Master-Detail、WinitHost、OS Platform Slice）
│   ├── mobile/
│   │   ├── shell/              # L5 mise-mobile-shell（纯 rlib）: iPhone 底部 4-Tab + Large Title；iPad 横屏复用双栏 Master-Detail
│   │   ├── ffi/                # L5 mise-mobile-ffi（staticlib，零 winit）: 渲染桥、动态宽度、计时步进、权益同步、原生 JSON 桥
│   │   └── ios/                # L5 极薄 iOS Xcode 壳（MiseAppDelegate / MiseMobileHostController / Info.plist / build-ios.sh）
│   ├── cli/                    # L5 mise-cli: 复用 mise-runtime 的命令行与标准 MCP 2026-07-28 服务端
│   └── web/                    # 独立 pnpm/TS 官网与 Studio（与 Cargo Workspace 物理隔离）
├── platforms/
│   └── apple/MiseAppleKit/     # L5 iOS 16+ / macOS 13+ 共用本地 Swift Package（Capabilities / CloudKit / AppIntents / MiseRustBridge）
└── tools/
    └── visual-audit/           # L5 mise-visual-audit: 无头 2x Retina 双端视觉审计截图渲染器
```

### 各层职责边界

1. **第 1 层 — 纯领域模型与六边形端口层（`crates/core` / `mise-core`）**：
   - 仅依赖 `serde`、`thiserror`、`uuid`、`jsonschema` 等极简纯数据依赖，**零 SQLite、零图形/UI、零网络、零 Ironside 依赖**。
   - 承载全部领域实体与值对象（术语以 `GLOSSARY.md` 为唯一真源）以及三大平台无关端口 trait：`SyncTransport`、`AiProvider`、`PlatformCapabilities`。
2. **第 2 层 — 本地持久化、无头语义内核与插件宿主层（`crates/{store,kernel,plugins}`）**：
   - `crates/store`（`mise-store`）：本地 SQLite 单一真源（`MiseStore` + `SAVEPOINT` 原子写，ADR-0001）、字段级 HLC-LWW 增量同步引擎与先推后清 outbox（`sync/`，ADR-0004）、外部内容寻址 `MediaStore` 与可达性 GC（`media.rs`，ADR-0005）、以及 `.mise` v2 安全 ZIP 与 Markdown 双向导入导出（`bundle/`）。
   - `crates/kernel`（`mise-kernel`）：无 UI `MiseKernelApp`（`ironside_kernel::KernelApp`），承载 JSON Schema Draft 2020-12 类型化 `Action`（`actions/`）、8 大语义族 `SemanticTree`（`semantic.rs`）、多 `CookSession` 与全局 `CookingTimer` 状态机，以及 AI `RecipeDraft` / `Approval` 写入守卫（ADR-0003）。
   - `crates/plugins`（`mise-plugins`）：复用 `ironside-plugins`（静态 Rust + 可选 WASM Component Model 沙箱、default-deny、运行期撤权与自动回收），注册 4 类扩展点与 `CookLikeHOC` 官方参考插件。
3. **第 3 层 — 无头共享应用运行时总控层（`crates/runtime` / `mise-runtime`）**：
   - 位于 `mise-plugins` 与 `mise-kernel` 之上、UI 层之下，**零窗口、零图形/UI 依赖**。
   - 统一封装数据目录解析、本地 SQLite 启动与 `StarterPack` 一次播种、组装 `AgentKernel<MiseKernelApp>` + `MisePluginHost` + `PlatformCapabilities`、全部类型化人类写入命令、1s 计时器时钟步进，以及面向 Apple `AppIntents` / `CloudKitSyncTransport` 的窄 JSON 桥接协议（`dispatch_bridge_json`），由 `apps/desktop`、`apps/mobile/ffi` 与 `apps/cli` 共同复用。
4. **第 4 层 — 共享跨端 UI 积木层（`crates/features`；`crates/ui` 已归档）**：
   - `crates/ui`（`mise-ui`）：历史通用 GPU 自绘控件归档目录，按 ADR-0014 已移出默认 Workspace 构建与门禁链路；唯一业务在用的 `SegmentedPills` 已收口至 `crates/features/src/controls/`。
   - `crates/features`（`mise-features`）：单向依赖 `mise-core`、`mise-i18n`、`mise-runtime`、`mise-plugins` 与 `ironside-{core,engine,reactivity,widget}`，**严禁引入 `winit`、移动 FFI 符号或特定平台 SDK**；承载温暖编辑杂志风 Design Tokens（`theme/`）、共享触控控件（`controls/`）、统一内置菜谱纹理注册（`media.rs`）、共享多列网格与双栏 Master-Detail 自适应积木（`adaptive.rs`）、基于 `MiseRuntime` 投影的视图状态（`state/`）与纯共享业务视图（`views/`）。
5. **第 5 层 — 独立端壳、跨端原生生态适配与工程工具（`apps/` + `platforms/` + `tools/`，彼此零横向依赖）**：
   - `apps/desktop`（`mise-desktop`，库 + 二进制 `mise`）：桌面专属工作台壳（左侧常驻 Sidebar、顶部工作区工具栏、2–3 列网格与 Master-Detail 双栏切换、`WinitHost` 自动同步内置菜谱纹理）与编译期 `platform/{macos,other}.rs` Platform Slice。
   - `apps/mobile/shell`（`mise-mobile-shell`，纯 `rlib`）：移动端触控优先壳（iPhone `< 600pt` 底部 4-Tab 栏 + Large Title；iPad 横屏 `>= 600pt` 顶部胶囊导航 + 复用共享双栏 Master-Detail），零 `winit`、零 C-ABI 符号。
   - `apps/mobile/ffi`（`mise-mobile-ffi`，`staticlib`）：移动 C-ABI 桥接，仅依赖 `ironside-ui`（`bitmap` + `mobile-bridge`）、`mise-mobile-shell`、`mise-features` 与 `mise-runtime`，**严禁引入 `winit` 或任何 WebView/DOM 依赖**。
   - `apps/mobile/ios`：极薄 iOS Xcode 启动壳，消费本地 Swift Package `platforms/apple/MiseAppleKit`（iOS 16+ / macOS 13+ 共用的 `MiseAppleCapabilities`、`CloudKitSyncTransport`、`AppIntents` 与直连 SQLite 的真实 `MiseRustBridge`）。
   - `apps/cli`（`mise-cli`）：命令行与标准 MCP `2026-07-28` 服务端。
   - `tools/visual-audit`（`mise-visual-audit`）：独立无头 2x Retina 视觉审计截图渲染器。

### 跨端代码归属判定表

| 代码职责 | 唯一合法归属 | 禁止行为 |
| :--- | :--- | :--- |
| 领域实体、算法、Schema 校验、OS/同步/AI 端口 trait | `crates/core` | 禁止引入 SQLite、UI 或 OS SDK |
| SQLite、HLC-LWW 同步、LAN QR、媒体 GC、`.mise` 包 | `crates/store` | 禁止引入图形或窗口依赖 |
| `Action`、权限审批、语义树、做菜/计时状态机 | `crates/kernel` | 禁止反向依赖 `mise-plugins` 或 UI |
| 持久化启动、装配 Kernel+Plugins+Capabilities、统一写命令、1s 计时时钟、原生 JSON 桥 | `crates/runtime` | 禁止在桌面/移动/CLI 重复手写启动或绕过内核直改内存状态 |
| 业务无关通用 GPU 自绘控件 | `crates/ui` | 禁止混入食谱领域类型或移出 `crates/` |
| Design Tokens、内置菜谱图、业务内容面板、共享 `card_grid` / `master_detail_split` | `crates/features` | 禁止塞入桌面侧边栏或手机底部 Tab 栏等端外框 |
| 侧边栏、工具栏、键鼠快捷交互、`WinitHost`、桌面编译期 OS Slice | `apps/desktop` | 禁止被移动端依赖 |
| 底部 4-Tab 栏、Large Title、安全区/触控流、iPad 横屏适配、移动 `staticlib` C-ABI | `apps/mobile/{shell,ffi,ios}` | 禁止引入 `winit`、WebView/DOM 或桌面壳代码 |
| iOS 与 macOS 共用的 CloudKit、StoreKit 2、EventKit、AppIntents、Rust 桥 | `platforms/apple/MiseAppleKit` | 禁止把 Apple 双端共享 Swift 代码关死在 `apps/mobile/ios/App/` |

## 2. 文件组织、命名与模块化硬规范

文件夹名称已经确立了模块与领域的命名空间，所有 `crates/*/src/**/*.rs`、`apps/**/src/**/*.rs` 与 `tools/**/src/**/*.rs` 必须遵守以下硬性规则：

1. **生产源文件行数硬红线（严格 ≤ 500 行）**：
   - 任何手写生产源文件严禁超过 500 行；逼近 400 行或超过 500 行时，必须按「高内聚、低耦合」拆分为同功能子目录模块（例如 `sync/{mod,record,apply,state,tests}.rs`、`controller/{mod,commands,plugins}.rs`、`bridge/{mod,intents,sync}.rs`、`shell/{mod,sidebar,toolbar,tests}.rs`）。
2. **禁止 `A/A.rs` 模块套娃（零 `clippy::module_inception`）**：
   - 子目录内文件严禁与父目录同名或使用 `#[allow(clippy::module_inception)]`，且 `crates/` 下的目录名严禁重复 `mise-` 项目前缀（如 `crates/core`、`crates/runtime`、`crates/features`）。
3. **禁止重复父目录前缀或后缀**：
   - 子文件只描述当前目录上下文中的职责角色，严禁重复父目录名作为前缀或后缀：
     - 正例：`bundle/{archive,markdown,zip_io}.rs`、`sync/{record,apply,state}.rs`、`shell/{sidebar,toolbar}.rs`、`bridge/{intents,sync}.rs`
     - 反例：`bundle/mise_bundle.rs`、`sync/sync_engine.rs`、`shell/desktop_shell.rs`
4. **领域子目录收敛与禁止同前缀平铺**：
   - 同一职责的多文件必须收敛进独立子目录（`<module>/mod.rs` + 子文件），并通过 `mod.rs` 统一 `pub use` 保持对外 API 扁平稳定，禁止在父目录平铺多个同前缀文件。
5. **测试文件归位与严禁 `#[path = "..."]`**：
   - 子目录模块的单元测试统一放进该子目录内部的 `tests.rs`（在 `mod.rs` 声明 `#[cfg(test)] mod tests;`）。
   - 仅单文件模块的伴生测试命名为同级 `<file>_tests.rs`（如 `crates/core/src/recipe_tests.rs`）。
   - 全仓严禁使用 `#[path = "..."]` 属性。
6. **规则与技能单一真源**：
   - 仓库级 Agent 规则统一放在 `.agents/rules/*.md`，并通过相对路径软链接（`../../.agents/rules/<name>.md`）挂载到 `.claude/rules/`。

## 3. 核心业务不变量与框架边界红线

1. **Local-First SQLite 单一真源（ADR-0001 / ADR-0004 / ADR-0010）**：业务状态与离线合并逻辑必须沉淀在 Rust 内核与本地 SQLite，全部 UI 与原生桥写操作统一经 `mise-runtime` 派发 `AgentKernel` `Action`；严禁在 Apple 侧引入 SwiftData/CoreData 绕过 Rust 真源，同步 outbox 必须推送成功后再按 `seq` 确认清理。
2. **Copy-on-Write 独立菜谱 + 独立 `CookLog`（ADR-0002）**：社区 Fork、导入或 AI 生成的 `Recipe` 均为独立拥有副本并通过 `RecipeOrigin` 溯源；`CookLog` 只增不修改父 `Recipe`。
3. **AI 写入强制走 `RecipeDraft` / `Approval` 守卫（ADR-0003）**：任何 AI/Agent 发起的创建或修改菜谱操作必须先暂存为 `RecipeDraft` 并经人工确认或 Ironside `Approval`，禁止静默篡改正式菜谱库。
4. **内容寻址外部媒体存储（ADR-0005）**：图片二进制严禁以 BLOB 存入 SQLite；必须按 SHA-256 `MediaId` 存于外部媒体目录并做长边 `<= 2048px` 规范化与可达性安全 GC。
5. **Ironside vs. Mise 框架边界**：通用原生 OS 能力（iOS `PHPicker`/macOS 选图、防锁屏常亮、定时本地通知）长期归属 `ironside` 框架复用；`CloudKitSyncTransport`、`MiseAppleKit` 业务意图与食谱业务规则留在 `mise` 项目侧。

## 4. 提交前必跑质量门禁

```bash
# 1. 仅格式化 Mise 自有活跃 crate（避免触碰 ../ironside 路径依赖与已归档 crates/ui）
cargo fmt -p mise-core -p mise-i18n -p mise-store -p mise-kernel -p mise-plugins -p mise-runtime -p mise-features -p mise-cli -p mise-desktop -p mise-mobile-shell -p mise-mobile-ffi -p mise-visual-audit -- --check

# 2. 全工作区 Clippy 零警告与全量单元测试
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline

# 3. 结构与行数红线自检（≤ 500 行、零 module_inception、零 #[path]）
python3 -c 'import pathlib; bad=[(sum(1 for _ in p.open("rb")), str(p)) for root in ("crates","apps","tools") for p in sorted(pathlib.Path(root).glob("**/src/**/*.rs"))]; assert not [x for x in bad if x[0]>500], bad'
! grep -rn "module_inception\|#\[path" crates/ apps/ tools/

# 4. 移动桥接零 winit / 零 Web DOM / 零 WebView 依赖树审计
! cargo tree -p mise-mobile-ffi --edges normal --offline | grep -Eq "\b(winit|web-sys|wasm-bindgen|js-sys|wry)\b"

# 5. 双端构建与视觉验收（macOS + iOS Simulator + Apple Swift Package + mdsg）
cargo build -p mise-desktop --offline
bash apps/mobile/ios/build-ios.sh --sim --debug
swift build --package-path platforms/apple/MiseAppleKit
skills/mise-design/scripts/mdsg --json check
```
