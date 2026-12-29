<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/svg/lockup-horizontal-color-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo/svg/lockup-horizontal-color.svg" />
    <img alt="Mise" src="assets/logo/svg/lockup-horizontal-color.svg" width="220" />
  </picture>
</p>

<p align="center">
  <strong>纯原生、Local-First 的跨端私房食谱与 AI 厨师应用</strong><br />
  基于 Rust 2024 与 <a href="../ironside">Ironside</a> 引擎构建 · 零 WebView / 零 DOM · 优先支持 macOS 与 iOS
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong>
</p>

---

## 核心特性

- **Local-First 单一真源**：本地 SQLite（`SAVEPOINT` 原子写）承载全部菜谱、合集与下厨记录；字段级 HLC-LWW 增量同步与先推后清 outbox，离线编辑自动收敛无冲突副本。
- **双态食材与实时份量缩放**：结构化数值食材支持实时按目标份数缩放（`scale_ingredients`），同时完整保留“少许 / 适量”等非数值调味备注，不污染原始菜谱。
- **Copy-on-Write 溯源与独立 `CookLog`**：Fork、导入或 AI 生成的菜谱均为独立副本并通过 `RecipeOrigin` 溯源；每次下厨心得独立追加为 `CookLog` 时间线，零污染菜谱本体。
- **沉浸式做菜与全局计时托盘**：支持多道菜并行 `CookSession`、大字分步翻页（`PagedArrows`）、弧形刻度盘计时器设定（`ArcDial`）、多路并发 `CookingTimer` 与全页面常驻计时托盘。
- **AI `RecipeDraft` 安全守卫**：AI/Agent 提议的菜谱必须先暂存为 `RecipeDraft` 并经人工确认或 `Approval` 核验后方可写入私房库，禁止静默篡改正式数据。
- **便携 `.mise` 归档与内容寻址媒体**：图片按 SHA-256 存放在外部媒体目录（长边 ≤ 2048px 规范化、自动去重与可达性 GC）；支持 `.mise` ZIP（路径穿越防护 + CRC-32 校验）与 Markdown 双向导入导出。
- **温暖编辑杂志风纯原生 UI**：自适应 Light（米纸 `#F8F4EC` + 陶土橙 `#C25938`）/ Warm Charcoal Dark（炭底 `#1B1917`），GPU 自绘浏览与做菜视图 + 6 类 `.native()` 原生 OS 表单控件 + 20 个通用 `mise-ui` 控件。

---

## 仓库架构

Mise 采用「共享核心与 UI 库（`crates/`）+ 独立端壳（`apps/`）+ 跨端原生生态适配包（`platforms/`）+ 工程工具（`tools/`）」的五层单向 Workspace 结构：

| 路径 | Crate | 核心职责 |
| :--- | :--- | :--- |
| `crates/core` | `mise-core` | 纯领域模型（`Recipe`、`IngredientLine`、`CookStep`、`CookLog`、`CookSession`、`CookingTimer`、`RecipeDraft`、HLC 与三大端口 `SyncTransport`/`AiProvider`/`PlatformCapabilities`），零 SQLite / UI / 网络依赖 |
| `crates/store` | `mise-store` | 本地 SQLite 持久化（`MiseStore`）、字段级 HLC-LWW 同步引擎（`sync/`）、SHA-256 外部媒体库（`MediaStore`）、`.mise` ZIP 与 Markdown 编解码（`bundle/`） |
| `crates/kernel` | `mise-kernel` | 无 UI 语义内核（`MiseKernelApp`），提供 JSON Schema Draft 2020-12 类型化 `Action`、8 大语义族 `SemanticTree` 与 AI `Approval` 守卫 |
| `crates/plugins` | `mise-plugins` | 沙箱插件宿主（`MisePluginHost`）、4 类扩展点与官方 `CookLikeHOC` 参考导入插件 |
| `crates/runtime` | `mise-runtime` | 无头跨端运行时总控（`MiseRuntime`）：统一持久化启动、组装 Kernel + Plugins + Capabilities、类型化人类写入、1s 计时器时钟与原生 `AppIntents`/CloudKit JSON 桥 |
| `crates/ui` | `mise-ui` | 与业务无关的 GPU 自绘通用控件库（`charts` / `inputs` / `surfaces` / `overlays` 等，详见 [crates/ui/README.md](crates/ui/README.md)） |
| `crates/features` | `mise-features` | 共享跨端业务 UI 积木（Light/Dark Design Tokens、内置菜谱纹理注册表、共享多列网格与双栏 Master-Detail 自适应积木、全套业务视图） |
| `apps/desktop` | `mise-desktop` | macOS / 桌面工作台壳（左侧常驻 Sidebar、2–3 列菜谱摄影网格、Master-Detail 双栏切换、`WinitHost` + Metal GPU + AppKit `.native()` + 编译期 OS Platform Slice） |
| `apps/mobile/shell` | `mise-mobile-shell` | 移动端触控优先纯 Rust UI 壳（iPhone 底部 4-Tab + Large Title；iPad 横屏双栏 Master-Detail；零 `winit`、零 C-ABI 符号） |
| `apps/mobile/ffi` | `mise-mobile-ffi` | 移动 `staticlib` C-ABI 桥接（严格零 `winit`、零 WebView/DOM 依赖） |
| `apps/mobile/ios` & `platforms/apple/MiseAppleKit` | Xcode 工程 + SwiftPM | 极薄 iOS 启动壳 + 跨 iOS 16+ / macOS 13+ 本地 Swift Package `MiseAppleKit`（`MiseAppleCapabilities`、`CloudKitSyncTransport`、`AppIntents` 与直连 SQLite 的真实 `MiseRustBridge`） |
| `apps/cli` | `mise-cli` | 复用 `mise-runtime` 的独立 CLI 与标准 MCP `2026-07-28` 服务端 |
| `tools/visual-audit` | `mise-visual-audit` | 无头 2x Retina 视觉审计截图渲染器（覆盖桌面、iPhone、iPad 横屏） |

---

## 快速开始

### 环境要求

- Rust `1.85+`（Edition 2024，见 [rust-toolchain.toml](rust-toolchain.toml)）
- 同级目录存在本地 `../ironside` 仓库（`v0.6.0`，通过 `Cargo.toml` 路径依赖引用）
- iOS 构建需 macOS + Xcode 及 iOS Simulator 运行时

### 运行桌面端（macOS / Desktop）

```bash
# 开发模式运行（依赖 crate 已在 Cargo.toml 中开启 opt-level = 3）
cargo run -p mise-desktop --offline

# Release 模式运行（完整优化）
cargo run -p mise-desktop --release --offline
```

### 构建并运行 iOS 模拟器

```bash
# 构建 iOS Simulator 静态库与工程
bash apps/mobile/ios/build-ios.sh --sim --debug

# 可选，在本地生成 CookLikeHOC 菜谱包。源码目录和菜谱包均由 Git 忽略。
git clone --depth 1 https://github.com/Gar-b-age/CookLikeHOC.git CookLikeHOC
cargo run -p mise-cli -- plugins run cooklikehoc --source CookLikeHOC --out CookLikeHOC.mise

# 启动 iOS 模拟器。根目录存在 CookLikeHOC.mise 时自动导入模拟器的本地库。
bash apps/mobile/ios/run-sim.sh
```

---

## 视觉审计与质量门禁

### 设计系统与 2x Retina 截图验收（`mdsg`）

```bash
# 静态 Design Token 审计（检查硬编码颜色/字号/间距/圆角）
skills/mise-design/scripts/mdsg --json audit run

# 完整闭环：静态审计 + UI/端壳单测 + 无头 GPU 渲染桌面/iPhone/iPad 2x Retina 截图
skills/mise-design/scripts/mdsg --json check --out .scratch/visual-audit
```

### 提交前质量门禁

```bash
# 1. 代码格式化检查
cargo fmt -p mise-core -p mise-store -p mise-kernel -p mise-plugins -p mise-runtime -p mise-ui -p mise-features -p mise-cli -p mise-desktop -p mise-mobile-shell -p mise-mobile-ffi -p mise-visual-audit -- --check

# 2. 全工作区 Clippy 零警告与单元测试
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline

# 3. 移动桥接依赖审计（严禁引入 winit / WebView / Web DOM）
! cargo tree -p mise-mobile-ffi --edges normal --offline | grep -Eq "\b(winit|web-sys|wasm-bindgen|js-sys|wry)\b"
```

---

## 关键文档

- **项目全局上下文**：[CONTEXT.md](CONTEXT.md)
- **领域术语表**：[GLOSSARY.md](GLOSSARY.md)
- **V1 基础规格书**：[docs/specs/v1-mise-foundation.md](docs/specs/v1-mise-foundation.md)
- **架构决策记录（ADR）**：[docs/adr/](docs/adr/)
- **跨端 UI 设计规范**：[docs/designs/DESIGN.md](docs/designs/DESIGN.md)
- **通用控件库文档**：[crates/ui/README.md](crates/ui/README.md)
- **品牌标志「鲜 m」使用规范**：[assets/logo/README.md](assets/logo/README.md)

---

## License

MITNC-1.1
