---
title: "Mise V2: Authoritative Recipe Contracts, Open Plugin System & AI Agent Ecosystem"
status: ready-for-agent
triage: ready-for-agent
version: V2
---

## Problem Statement

随着 Mise V1 个人闭环完成，用户在真实导入大型外部菜谱库（如 `CookLikeHOC` 的 350+ 篇菜谱与近 200 张实拍图）并长期演进个人私房库时，面临以下痛点：

- **缺乏国际权威的开放菜谱数据契约**：若每个导入器或用户自定义菜谱包各自发明私有格式，未来接入新来源或不同 AI 工具时极易出现字段漂移，不得不反复推倒重构。
- **小白用户无法零门槛制作或整理菜谱包**：不懂代码与数据库的用户希望直接把零散文字、网页或外部菜谱仓库丢给 AI Agent，就能生成规范、能直接导入 Mise 的 `.mise` **RecipeBundle**，却缺少公开的标准规范文档、机器可读 Schema 与自动校验工具。
- **App 启动仍停留在内存示例态**：桌面端与 iOS 端目前仅装载硬编码的 4 道内存示例菜谱，尚未接通真实本地 SQLite 持久化与 **StarterPack（预置菜谱包）** 机制，也无法在实际界面里体验数百道真实菜谱与合集。
- **重复导入与版权边界冲突**：直接将无开源许可证的第三方菜谱图文打进源码与公开安装包存在合规风险；同时，当外部菜谱源更新（例如新版溯源报告发布）后再次导入时，如果直接覆盖会破坏用户已调校好的私房改动，如果每次新建副本又会产生大量重复菜谱。
- **功能封闭、难以自定义与接入外部 AI Agent**：用户希望 Mise 是开放的——既能通过插件安全扩展自定义菜谱导入源、商用转家用改写器、厨房派生工具与受控原生界面卡片，又能通过标准 CLI、Skill 与 MCP 协议让外部 AI Agent 轻松协作，同时不破坏纯原生零 WebView 架构与 AI 审批安全底线。

## Solution

在严格遵循 ADR-0001 至 ADR-0007 的前提下，为 Mise 建立**「权威标准契约 + 真实持久化 StarterPack + 开放沙箱插件 + AI Agent 三件套」**的长期可扩展底座：

- **以国际权威标准为单一契约基线**：对外采用 **Schema.org `Recipe`（W3C JSON-LD）**、**ISO 8601 时长**与 **JSON Schema Draft 2020-12** 定义 **RecipeContract** 与 `.mise` **RecipeBundle** 校验规范；对内补齐标准语义（引入 **NutritionProfile** 对齐 `NutritionInformation`，扩展 **RecipeBundle** 以完整携带 **Collection**），未来仅随官方规范演进，无需推倒重来。
- **真实持久化与版权隔离的 StarterPack**：桌面端与移动端切至真实本地 SQLite 持久化与 `MiseKernelApp`；首次启动自动装载内置版权原创 **StarterPack** 并记录初始化标记（尊重用户清空操作，同时支持随时手动导入与重载）；无许可证的外部仓库（如 `CookLikeHOC`）通过导入插件在本地按需打包为 `.mise` 包，开发/自用可一键装载，正式发行版零版权隐患。
- **幂等重复导入与私房改动保护**：为导入来源建立外部标识与内容指纹——未变更跳过，上游更新且本地未改则平滑更新，上游更新但本地已被用户改过则生成 **RecipeDraft** 走人工审批，绝不静默覆盖私房配方。
- **开放的 MisePlugin 体系**：直接复用 Ironside 插件运行时（静态 Rust + **WASM Component Model / WIT 沙箱**、双层权限门控）与内核桥接，开放四类契约化扩展点：`mise.importer`（首个官方参考插件即为 `CookLikeHOC` 导入器）、`mise.transformer`（输出强制走 **RecipeDraft** 审批）、`mise.tool` 与 **3 个声明式原生 UI 槽位**（WASM 插件输出受控组件描述由原生引擎统一渲染，内置高阶 Rust 插件可选 `NativeViewIsland`）。
- **面向小白与 AI Agent 的开放套件**：交付 **`mise-cli`**（避开 `jdx/mise` 撞名）、标准 **MCP `2026-07-28`** 服务端、公开 **Skill** 以及面向 AI 投喂的公开规范文档与 JSON Schema，让不懂代码的用户把文档/Skill 丢给任意 AI 即可制作通过校验的 `.mise` 菜谱包或协作管理菜谱库。

## User Stories

### 权威食谱契约（RecipeContract）与领域模型对齐

1. As a recipe pack author, I want Mise to adopt Schema.org `Recipe` (JSON-LD) and ISO 8601 durations as its authoritative exchange contract, so that recipes I prepare follow an international standard instead of a proprietary format.
2. As a home cook, I want Mise to store and display structured NutritionProfile information (calories, protein, fat, carbohydrates, sodium, and serving basis) aligned with Schema.org `NutritionInformation`, so that imported nutritional tables are preserved cleanly.
3. As a home cook, I want Recipes to preserve standard preparation, cooking, and total durations in ISO 8601 semantics, so that timing metadata stays interoperable across tools and agents.
4. As a recipe pack author, I want machine-readable JSON Schema Draft 2020-12 contract files for both Schema.org `Recipe` exchange documents and `.mise` RecipeBundle manifests, so that any tool or AI Agent can validate packages automatically before importing.
5. As a home cook, I want `.mise` RecipeBundles to carry and restore Collections alongside Recipes, MediaAssets, and optional CookLogs, so that importing a categorized cookbook preserves its organizational structure.
6. As a home cook, I want to export any Recipe or set of Recipes as Schema.org `Recipe` JSON-LD or as a `.mise` RecipeBundle with Collections and MediaAssets intact, so that my library is never locked in.

### 幂等导入、冲突保护与 StarterPack 持久化

7. As a home cook, I want launching Mise on desktop or iOS for the first time to open a real local SQLite store and automatically load the built-in copyright-safe StarterPack, so that my edits and imports persist across restarts.
8. As a home cook, I want Mise to remember that initial StarterPack seeding has already run, so that if I intentionally delete all starter Recipes they do not reappear on the next launch.
9. As a home cook, I want a manual option to import a `.mise` RecipeBundle or reload the StarterPack at any time, so that I stay in full control of my library.
10. As a home cook, I want re-importing an unchanged Recipe from the same external source to be skipped idempotently, so that my library does not fill up with duplicates.
11. As a home cook, I want re-importing an updated Recipe from the same external source to update smoothly when I have not edited my local copy, so that upstream corrections arrive effortlessly.
12. As a home cook, I want re-importing an updated Recipe whose local copy I have customized to create a RecipeDraft for my review instead of silently overwriting my changes, so that my personal tweaks are never lost.
13. As a developer or power user, I want copyright-unlicensed external datasets such as `CookLikeHOC` to be generated as gitignored local `.mise` RecipeBundles rather than committed into the app source tree, so that I can test and use them locally without introducing distribution licensing risk.

### 开放插件体系（MisePlugin）与声明式 UI 扩展

14. As a Mise user, I want to install sandboxed WASM MisePlugins with explicit capability declarations and runtime revocation, so that third-party or AI-generated extensions cannot access unauthorized data or crash the app.
15. As a plugin author, I want a `mise.importer` extension point that converts arbitrary external sources into validated Schema.org `Recipe` data or `.mise` RecipeBundles, so that I can bring in recipes from any community or repository.
16. As a home cook, I want an official `CookLikeHOC` reference importer plugin that deterministically parses its 14 category directories into Collections, imports `配料/` base preparations as Recipes in a dedicated Collection, extracts step durations into suggested timer values, maps nutrition tables into NutritionProfile, and bundles local images into content-addressed MediaAssets, so that the entire cookbook imports losslessly and reproducibly.
17. As a plugin author, I want a `mise.transformer` extension point (such as scaling commercial batch steps down to home portions or suggesting ingredient substitutions) whose proposed changes always enter through the RecipeDraft approval workflow, so that automated transformations remain safe and reviewable.
18. As a plugin author, I want a `mise.tool` extension point that interacts with the kernel through capability-gated host services and typed Actions, so that I can build custom meal planners, shopping list generators, or exporters.
19. As a plugin author, I want to declare native UI extensions in three host-managed slots (Recipe detail extension area, library/sidebar tool tab, and active CookSession overlay widget) using a declarative component description rendered natively without WebViews, so that WASM plugins match Mise's native design system safely across platforms.
20. As an advanced built-in Rust plugin author, I want optional access to native view islands where host policy permits, while failing or unloading cleanly revokes all plugin contributions and UI mounts automatically.

### `mise-cli`、MCP `2026-07-28` 与小白零门槛 AI 套件

21. As a user or developer, I want a standalone `mise-cli` binary (avoiding PATH collision with `jdx/mise`) that validates Schema.org JSON-LD and `.mise` RecipeBundles against the official JSON Schema contracts, packs directories/plugins into `.mise` bundles, and imports/exports against a Mise store, so that recipe pack workflows are scriptable and verifiable.
22. As a non-technical user, I want a single self-contained public specification document paired with the official JSON Schema contracts and a public Mise Skill that I can hand directly to any AI Agent along with raw recipe text or links, so that the AI can build and validate a compliant `.mise` RecipeBundle for me without me understanding code or databases.
23. As an AI Agent user (Claude Desktop, Cursor, Antigravity, or custom agents), I want `mise-cli` and the desktop host to expose a standard MCP `2026-07-28` server (stdio and Streamable HTTP `/mcp`) wired directly to `MiseKernelApp`, so that external agents can search recipes, inspect the semantic tree, import validated bundles, control timers, and propose RecipeDrafts under the same capability and approval guardrails.
24. As a home cook, I want every Action exposed to plugins and external AI Agents—including newly added import, export, validation, and plugin-management Actions—to carry machine-readable JSON Schema Draft 2020-12 definitions, so that humans, plugins, and AI Agents share one trustworthy contract boundary.

## Implementation Decisions

### 1. 权威食谱契约与领域模型扩展（遵循 ADR-0006）

- **领域核心扩展（`mise-core`）**：
  - 新增 `NutritionProfile` 结构并挂载于 `Recipe`（可选字段），字段语义严格对齐 Schema.org `NutritionInformation`（含 `serving_size`、`calories_kcal`、`protein_g`、`fat_g`、`carbohydrate_g`、`sodium_mg` 等标准量纲）。
  - 为 `Recipe` 增加可选标准时长字段（`prep_duration_secs`、`cook_duration_secs`、`total_duration_secs`），在对外交换层严格序列化/解析为 ISO 8601 Duration（如 `PT15M`）。
  - 扩展 `RecipeOrigin::Imported`（或新增伴生外部谱系元数据）以携带稳定的 `source_recipe_id` 与上游内容指纹（`source_content_hash`），用于同源幂等与冲突判定；同时跟踪本地是否自上次导入后被用户修改过。
  - 升级 `RecipeBundleManifest` 至 `schema_version = 2`（保持对 `schema_version = 1` 的向后兼容读取），新增 `collections: Vec<Collection>` 字段与可选的 `bundle_meta`（包名称、版本、作者、许可证声明、来源说明）。
- **权威交换契约模块（`mise-core` / 公开契约文档）**：
  - 定义 Schema.org `Recipe`（JSON-LD）双向映射器：支持导入/导出标准 `@context: "https://schema.org"`、`@type: "Recipe"` 文档，包括 `recipeIngredient`、`recipeInstructions`（兼容 `HowToStep`、`HowToSection` 与纯文本数组）、`recipeCategory`（映射至 `Collection`）、`recipeYield`、`prepTime`/`cookTime`/`totalTime`、`nutrition`（`NutritionInformation`）与 `image`。
  - 维护版本化的机器可读 **JSON Schema Draft 2020-12** 契约文件（覆盖 Schema.org `Recipe` 交换文档与 `RecipeBundleManifest` v2），采用标准 JSON Schema 校验器执行离线校验，不手写残缺的自定义校验引擎。

### 2. 存储持久化、StarterPack 与幂等冲突语义（遵循 ADR-0001、0002、0004、0005、0006）

- **存储层演进（`mise-store`）**：
  - SQLite schema 通过无损增量迁移新增 `nutrition_json`、标准时长列、导入指纹与本地修改标记列，以及持久化应用元数据表（记录 `starter_pack_seeded` 等初始化标记），所有新字段纳入现有字段级 HLC-LWW 同步机制。
  - `.mise` **RecipeBundle** 导入器支持 `schema_version` 1 与 2，完整还原 `Collection` 并按名称去重关联至 `Recipe`；在导入单个菜谱时执行三态分支：
    1. 同源且内容指纹未变 → 跳过（幂等）；
    2. 同源、内容指纹变化且本地未被用户编辑 → 平滑更新并刷新指纹；
    3. 同源、内容指纹变化且本地已被用户编辑 → 不覆写正式 `Recipe`，转交上层生成待审批 **RecipeDraft**。
  - 提供版权原创的轻量 **StarterPack**（由确定性构建或内嵌 `.mise` 归档承载）与 `seed_starter_pack_if_needed` 原子入口；仅当 `starter_pack_seeded` 未置位时自动导入并置位标记。
- **应用壳持久化接入（`mise-app`、`mise-desktop`、`mise-mobile`）**：
  - 将桌面端与 iOS 端启动流程从纯内存演示状态切换为挂载真实本地 `MiseStore` + `AgentKernel<MiseKernelApp>`；原内存演示构造保留给无头测试与视觉回归夹具，不再作为正式应用主数据源。
  - 提供显式「导入 `.mise` 菜谱包」与「重新载入预置菜谱包」入口。

### 3. 内核契约补齐与开放插件体系（遵循 ADR-0003、0007）

- **内核动作扩展（`mise-kernel`）**：
  - 新增带 JSON Schema Draft 2020-12 的类型化 `Action`：`mise.import_recipe_bundle`、`mise.export_recipe_bundle`、`mise.import_schema_org`、`mise.export_schema_org`、`mise.validate_recipe_contract`、`mise.reload_starter_pack`、`mise.list_plugins`、`mise.invoke_plugin_tool`。
  - 所有通过导入冲突或 `mise.transformer` 产生的变更均统一路由至 `mise.propose_draft`，沿用既有 `mise_default_kernel_config()` 权限策略与人工 `Approval` 守卫。
- **插件宿主集成（新增 `mise-plugins` 或挂载于内核与 UI 桥接层）**：
  - 直接复用 `ironside-plugins`（`PluginRuntime`、静态与 WASM 沙箱、`RegistryHandle`、`CapabilityPolicy`）与 `ironside-ui` 的 `KernelPluginBridge`。
  - 正式定义 4 个契约化扩展点及其能力门控：
    - `mise.importer`：将外部目录/输入转为标准 Schema.org `Recipe` 集合或 `.mise` **RecipeBundle**；
    - `mise.transformer`：读取单份/多份 `Recipe`，输出受控 **RecipeDraft** 变更提议；
    - `mise.tool`：注册自定义动作/工具，经 `HostServices` 受控读写内核；
    - `mise.ui_slot`：向 3 个固定原生槽位（`recipe_detail_footer`、`library_sidebar_tab`、`cook_session_overlay`）注册受控声明式 UI 描述（卡片、指标、列表、绑定已授权 `Action` 的按钮），由 `mise-app` / `mise-ui` 原生 GPU 与控件引擎统一渲染；内置高阶 Rust 插件在宿主策略显式授予 `island.declare` 时可选用 `NativeViewIsland`。
  - 插件异常、超时、超内存或停用/卸载时，自动触发 `PluginRuntime` 的幂等清理，回收全部扩展点贡献与 UI 槽位挂载。
- **首个官方参考插件：`CookLikeHOC` 导入插件**：
  - 作为 `mise.importer` 参考实现落地：确定性解析 14 个品类目录 → **Collection**，`配料/` 41 篇 → 普通 **Recipe** 归入「配料」**Collection**，保留供应商/中央厨房括号标注至 `IngredientLine.note`（无数值时走非数值态），正则提取步骤中的时长至 `CookStep.suggested_duration_secs`，解析 `## 营养成分` 表格至 `NutritionProfile`，并将本地图片经长边 ≤ 2048px 规范化后打入内容寻址 **MediaAsset**。
  - 产出物默认生成为 `.gitignore` 排除的本地 `.mise` 包，不向 Mise 源码仓库提交任何无开源许可证的第三方图文。

### 4. `mise-cli`、MCP `2026-07-28` 与面向 AI 的公开套件（遵循 ADR-0007）

- **独立 CLI Crate（`mise-cli`）**：
  - 二进制名为 `mise-cli`（避开 `jdx/mise` 冲突），支持 `--json` 机器可读输出，提供核心子命令：`doctor`、`schema export`、`validate`（离线校验 Schema.org JSON-LD 与 `.mise` 包）、`pack`（从规范目录或 `mise.importer` 插件打包 `.mise`）、`import` / `export`、`plugins list|run`，以及 `mcp`（基于 `ironside-protocol` 启动标准 MCP `2026-07-28` stdio 或 Streamable HTTP `/mcp` 服务端）。
- **面向小白与 AI Agent 的公开规范与 Skill**：
  - 编写一份结构清晰、自包含的公开菜谱包规范文档（直接引用版本化 JSON Schema 与正反例），以及一个可安装的公开 **Mise Skill**（覆盖“按规范制作 `.mise` 菜谱包 → 用 `mise-cli validate` 验收”与“通过 MCP `2026-07-28` 安全协作操作 Mise”两条工作流），让不懂代码的用户直接丢给任意 AI Agent 即可完成任务。

## Testing Decisions

好测试只验证**外部可观察行为与契约一致性**，不绑定内部私有函数或表结构细节，且全部核心回归均可离线确定性运行。测试沿用以下 3 个高层接缝：

1. **核心内核与插件接缝（主接缝）**：复用现有 `mise-kernel` 单元测试先例（`AgentKernel::mount_with_config` + 临时目录 `MiseStore`），并接入 `PluginRuntime` 与 `KernelPluginBridge`。
   - 验证维度：Schema.org JSON-LD 与 `.mise` v2（含 `Collection`、`NutritionProfile`、SHA-256 媒体）双向往返；`StarterPack` 首次装载与“清空后重启不回填”；同源重复导入三态（未变跳过 / 未改平滑更新 / 已改转 `RecipeDraft` 待审批）；`mise.importer`、`mise.transformer`（强制走审批）、`mise.tool` 与声明式 `mise.ui_slot` 在静态与 WASM 沙箱中的权限拦截、资源限制与卸载回收。
2. **契约、CLI 与 MCP 黑盒接缝**：直接调用 `mise-cli` 可执行命令与 `ironside-protocol` MCP `2026-07-28` 协议端点（参照 `/http-api-contracts` 的三层验证法）。
   - 验证维度：官方 JSON Schema Draft 2020-12 文件本身的 meta-schema 合法性；合法/缺失必填字段/非法 ISO 8601 时长/路径穿越/损坏 CRC 与哈希的 `.mise` 样本校验；以真实 `CookLikeHOC` 结构夹具（含多目录、`配料/`、步骤内商用批量克重与时长、`## 营养成分` 表格、图片）跑通「`CookLikeHOC` 插件打包 → `mise-cli validate` → 导入临时库 → MCP 查询与 `RecipeDraft` 提议」全链路。
3. **应用壳与视觉验收接缝**：验证桌面/iOS 应用壳接入真实 `MiseStore` 持久化启动，并沿用现有 `mdsg check` 截图回归先例验证真实菜谱库与 3 个插件声明式 UI 槽位的原生渲染与主题一致性。

## Out of Scope

- 不在本次范围内自建云端插件商店或在线社区分发后端（保留为 V3 社区阶段能力）。
- 不将无开源许可证的 `CookLikeHOC` 图文直接提交进 Mise Git 仓库或打入公开 App Store 发行包。
- 不在核心解析器中强依赖在线 LLM 做强制重写（AI 商用转家用清洗仅作为可选 `mise.transformer` 插件或外部 Agent 工作流，核心确定性导入 100% 离线可复现）。
- 不在 MCP `2026-07-28` 之外额外维护一套独立的传统 REST HTTP 服务。
- 不在首批内置 Cooklang `.cook` 解析进核心存储层（作为后续 `mise.importer` 插件示范扩展）。

## Further Notes

- 严格遵守仓库模块化红线：所有新建与修改的生产 `.rs` 文件 `<= 500` 行、零 `A/A.rs` 套娃、零 `#[path = "..."]`、子目录测试归位 `tests.rs`。
- 每完成关键里程碑需同步评估更新 `CONTEXT.md`，保持跨 Agent / 跨 Session 上下文一致。
