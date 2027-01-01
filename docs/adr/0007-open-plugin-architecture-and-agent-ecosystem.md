# 复用 Ironside 插件体系与 MCP 协议，构建开放插件与 AI Agent 协作生态

> 修订说明：插件沙箱、4 类扩展点与 MCP `2026-07-28` 底座架构继续有效；按 [ADR-0014](0014-focus-apple-loop-and-prune-unused-surface.md)，在 10 户家庭两周试用达成留存门槛前，冻结 WASM 插件与 MCP 新能力扩展。

为了让用户能够按需扩展 Mise 功能（自定义食谱导入源、商用转家用改写器、周计划/采购工具与自定义界面卡片）并让任意外部 AI Agent 轻松接入，我们决定直接复用 `ironside-plugins`（静态 Rust + **WASM Component Model / WIT 沙箱**、`CapabilityPolicy` 双层权限门控）与 `KernelPluginBridge`，围绕 `MiseKernelApp` 开放四类契约化扩展点：`mise.importer`、`mise.transformer`、`mise.tool` 以及 **3 个声明式原生 UI 槽位**（菜谱详情页扩展区、侧边栏/工具页签、烹饪模式浮层小组件）。

同时，通过 `ironside-protocol` 暴露标准 **MCP `2026-07-28`**，并交付 **`mise-cli` + MCP + 公开 Skill + 公开规范文档** 完整套件：外部插件与 AI Agent 的所有写操作均经过 `MiseKernelApp` 统一管线，菜谱改写与冲突更新强制走 **RecipeDraft** / `Approval` 守卫；`CookLikeHOC` 仓库导入器本身作为第一个官方 `mise.importer` 参考插件落地，用以端到端验证插件体系。

## Considered Options

- **仅在 Mise 内硬编码特定菜谱源与功能**：开发最快，但每增加一个导入源或厨房工具都需要修改主程序并重新编译分发，违背开放可扩展定位。
- **允许外部插件通过 WebView/HTML 渲染自定义 UI**：生态门槛看似更低，但违背 Mise 与 Ironside 零 WebView/DOM 的纯原生跨端渲染红线，且引入额外的内存、启动延迟与安全面；改为让 WASM 插件输出受控的声明式组件描述，由 Mise 原生引擎按统一设计系统渲染（内置高阶 Rust 插件可选用 `NativeViewIsland`）。
- **将 CLI 命名为 `mise` 或在 MCP 之外再维护独立 REST HTTP 服务**：`mise` 会与主流工具版本管理器 `jdx/mise` 在终端 `PATH` 中冲突；独立 REST 服务则会与 Ironside 原生 MCP `2026-07-28` 协议栈形成双套维护负担。

## Consequences

- 普通用户无需懂代码，即可借助公开 Skill 与 `mise-cli` 让 AI Agent 代为制作合法的 `.mise` 菜谱包、开发沙箱化 WASM 插件，或通过 MCP 直接协作管理菜谱库与计时器。
- 所有插件声明式 UI 与能力调用均受 `CapabilityPolicy` 和 `SandboxLimits` 约束，插件异常或超时会被隔离回收，不影响主应用与核心菜谱库稳定。
- `mise-kernel` 需补齐导入、导出、契约校验与插件注册相关的类型化 `Action`（全量附带 JSON Schema Draft 2020-12），使人类 UI、插件与外部 AI Agent 共享同一套契约边界。
