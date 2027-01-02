# 0015: 独立解耦的插件架构与外部扩展产物化

- **状态**：已采纳（2027-01-02）
- **修订**：[ADR-0007](0007-open-plugin-architecture-and-agent-ecosystem.md)

## 背景

在 V2 阶段，Mise 通过 `crates/plugins`（`mise-plugins`）快速跑通了 `ironside-plugins` 集成与 4 类扩展点（`mise.importer`、`mise.transformer`、`mise.tool`、`mise.ui_slot`）。但在演进过程中暴露出以下结构性耦合问题：

1. `mise-plugins` 同时混合了「扩展点契约」「插件宿主运行时」以及「具体业务插件实现（`CookLikeHOC` 与 3 个内置示例槽位插件）」，导致插件实质上只是编译进主程序的内部模块。
2. `mise-features`、`mise-runtime` 与 `apps/cli` 直接反向依赖 `mise-plugins`，甚至硬编码了 `SAMPLE_NUTRITION_PLUGIN_ID`、`localize_sample_ui_slot` 与 `COOKLIKEHOC_CATEGORIES` 等具体插件符号。
3. 无法做到核心零插件编译，也无法让外部插件按标准包（`.mise-plugin`）独立构建、签名、发现、安装、卸载与合规验证。

## 决策

### 1. 四层物理隔离与依赖反转（DIP）

1. **纯业务扩展点契约下沉至 `mise-core::ext`**（零插件运行时依赖）：
   - 下沉 `UiSlotId`、`ButtonEmphasis`、`UiNode`、`NativeIslandHint`、`UiSlotContribution`、`ActiveUiSlotContribution`、`PluginSummary`、`PluginToolResult` 等纯值对象，以及极窄的 `ExtensionHostPort` trait 与 `NoopExtensionHost`。
2. **核心层彻底切断对 `mise-plugins` 的依赖**：
   - `mise-core` / `mise-store` / `mise-kernel`：**零插件引擎依赖**。
   - `mise-features`：**彻底移除对 `mise-plugins` 的依赖**，仅消费 `mise-core::ext` 的纯值对象渲染通用槽位；彻底删除所有具体插件 ID 与硬编码本地化分支。
   - `mise-runtime`：**彻底移除对 `mise-plugins` 的硬依赖**，通过 `Arc<Mutex<dyn ExtensionHostPort>>`（默认 `NoopExtensionHost`）解耦；仅在应用装配层（Layer 5：`apps/desktop`、`apps/mobile/ffi`、`apps/cli`）按需注入真实插件宿主。
   - `apps/cli`：移除对 `COOKLIKEHOC_*` 的硬编码，改为通过通用 `importer` 扩展点动态发现与调用，并补齐 `mise-cli plugin init|validate|pack|verify|test|list` 命令族。
3. **`crates/plugins` 纯化为 Mise 插件宿主适配层**：
   - 仅负责 `MisePluginHost`（实现 `ExtensionHostPort`）、4 类扩展点定义、目录发现（Discovery）、`KernelPluginBridge` 及多端策略门控，不再包含任何具体业务插件实现。
4. **官方插件外置为独立外部插件包（`plugins/`）**：
   - 将 `CookLikeHOC` 及 `nutrition-card`、`sidebar-tools`、`kitchen-assist` 迁出 `crates/plugins`，放入独立顶级目录 `plugins/<plugin-name>/`，拥有各自的 `plugin.toml`（SPDX + SemVer + 配置 Schema + 权限声明）、WIT 契约实现、独立打包产物（`.mise-plugin`）与合规测试。

### 2. 多端执行分级策略

| 目标平台 | 允许的插件形态 | 合规约束 |
| :--- | :--- | :--- |
| **macOS / Windows / Linux / CLI** | 声明式包 + 远端 MCP/HTTP + 本地 WASM Component + 进程外 Sidecar | Wasmtime 沙箱（Fuel/Epoch/内存上限） |
| **iOS / iPadOS** | **仅声明式包（`.mise` 等）+ 远端/局域网 MCP & OpenAPI 插件** | 严格遵守 App Store 2.5.2，零本地 JIT/动态代码执行 |
| **Android / HarmonyOS** | 声明式包 + 远端 MCP/HTTP + 受控无 JIT 解释器 | 避免应用商店动态代码下发风险 |

## 影响

- `mise-core`、`mise-store`、`mise-kernel`、`mise-runtime`、`mise-features` 可在完全不引入 `mise-plugins` 和 `wasmtime` 的情况下编译与测试。
- 增删或替换任何插件（包括 `CookLikeHOC`）无需修改核心 UI、运行时或 CLI 源码。
- 插件开发、测试、打包、验签与分发全面对齐 WebAssembly Component Model / WASI / WIT / MCP / JSON-RPC 2.0 / SemVer / SPDX 3.0 / SLSA v1.0 / CNCF TUF 权威规范。
