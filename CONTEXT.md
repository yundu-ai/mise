# Mise 项目全局上下文（CONTEXT.md）

> 本文档是 **Mise** 跨 Agent / 跨 Session 的统一入场上下文（基于本地路径依赖的 Ironside `v0.6.0`，Rust Edition 2024，`rust-version = 1.85`）。

---

## 1. 项目定位与架构红线

- **产品定位**：面向个人私房库 + 公开社区 + AI 厨师的跨端原生食谱 App，按 **V1（个人闭环 + iCloud）→ V2（权威契约 + 开放插件 + AI Agent 生态 + 周计划/采购）→ V3（社区广场 + 评论后端）** 递进。
- **优先平台**：iOS / macOS，核心业务逻辑 100% 平台无关，后续可扩展 Windows / Linux / Android / HarmonyOS。
- **零 WebView / DOM**：严格遵循 Ironside 纯原生渲染路线，编辑表单走 Ironside 统一 `.native()` 6 类原生控件，浏览、沉浸式做菜态与声明式插件 UI 槽位走 GPU 自绘。
- **文件组织红线**：全仓手写 `.rs` 生产文件严格 `<= 500` 行、零 `A/A.rs` 模块套娃、零 `#[path = "..."]`、子目录单测归位 `tests.rs`、回复全程使用简体中文。

---

## 2. 共享核心库 + 平台与应用壳（`crates/` + `packages/` + `apps/`）

| 路径 / Crate | 核心职责 |
| :--- | :--- |
| `crates/core` (`mise-core`) | 纯领域模型（`Recipe`, `NutritionProfile`, `RecipeOrigin`, `IngredientLine`, `CookStep`, `Collection`, `CookLog`, `MediaAsset`, `CookSession`, `CookingTimer`, `RecipeDraft`, `Visibility`, `RecipeBundleManifest` v1/v2）、ISO 8601 时长、双态份量缩放、分数索引、HLC 与 `SyncTransport` trait、以及 Schema.org `Recipe` JSON-LD 双向映射与离线 JSON Schema Draft 2020-12 校验（单一真源嵌入 `docs/schemas/`） |
| `crates/store` (`mise-store`) | 本地 SQLite 单一真源（`MiseStore` + v1→v2 无损增量迁移）、字段级 HLC-LWW 增量同步引擎（`sync/`）、内容寻址外部媒体存储与可达性 GC（`MediaStore`）、安全 `.mise` v1/v2 `RecipeBundle`（UTI `com.mise.recipe-bundle`，含路径/CRC-32/SHA-256 落库前校验与同源三态幂等/冲突转 `RecipeDraft`）、版权原创内置 `StarterPack`（一次装载、尊重用户删空与按需重载）与 Markdown 双向导入导出 |
| `crates/kernel` (`mise-kernel`) | 无 UI `MiseKernelApp`（实现 `ironside_kernel::KernelApp`），承载全部状态机、JSON Schema Draft 2020-12 类型化 `Action`（含 `mise.validate_recipe_contract`、`mise.import_schema_org`、`mise.export_schema_org`、`mise.import_recipe_bundle`、`mise.export_recipe_bundle`、`mise.reload_starter_pack`、`mise.list_plugins`、`mise.invoke_plugin_tool`）、8 大语义族 `SemanticTree`、多 `CookSession` + 全局 `CookingTimer` 托盘，以及 `RecipeDraft` / `Approval` AI 写入守卫 |
| `crates/plugins` (`mise-plugins`) | 复用 `ironside-plugins`（静态 Rust + 可选 `wasm-sandbox` Wasmtime Component Model / WIT 沙箱、默认拒绝 `CapabilityPolicy`、运行期撤权与异常/卸载自动幂等回收）与 `KernelPluginBridge`；注册 4 类契约化扩展点（`mise.importer`、`mise.transformer` 强制走 `RecipeDraft`、`mise.tool`、`mise.ui_slot` 3 个原生槽位），并交付官方 `CookLikeHOC` 参考导入插件（14 品类/`配料/`/品牌括号备注/时长正则/营养表/≤2048px 图片）与 3 个内置示例槽位插件 |
| `crates/app` (`mise-app`) | 温暖编辑杂志风 UI 壳（Light / Warm Charcoal Dark 自适应）、真实本地 SQLite + `AgentKernel<MiseKernelApp>` + `MisePluginHost` 持久化启动引导、GPU 自绘浏览/详情/做菜/草稿审阅视图、手动导入 `.mise` 与重载 `StarterPack` 入口、3 个零 WebView 声明式插件槽位（`recipe_detail_footer` / `library_sidebar_tab` / `cook_session_overlay` + 可选 `island.declare` 原生岛）、统一 6 类 `.native()` 编辑表单与全局常驻计时托盘 |
| `packages/ui` (`mise-ui`) | 与业务无关的公共通用 GPU 自绘控件库（20 个控件、65 项单测） |
| `apps/cli` (`mise-cli`) | 独立命令行工具（避开 `jdx/mise` 冲突）：`doctor`、`schema export`、`validate`、`pack`、`import`、`export`、`plugins list|run` 与标准 **MCP `2026-07-28`** 服务端（`mise-cli mcp` 支持 stdio 与 Streamable HTTP `/mcp`，直连 `MiseKernelApp` 并在 `RecipeDraft` 审批守卫下协作） |
| `apps/desktop` (`mise-desktop`) | macOS / 桌面原生启动入口（`WinitHost` + Metal GPU + AppKit `.native()`，默认打开真实本地 SQLite 持久化与首次 `StarterPack` 装载）：`cargo run -p mise-desktop` |
| `apps/mobile/bridge` & `apps/mobile/ios` | 移动 `staticlib` C-ABI 桥接（零 `winit`/零 Web DOM，接入真实本地 SQLite 与 `MISE_DATA_DIR` 沙盒路径）+ iOS Xcode 工程（`MiseApp.xcodeproj` + `build-ios.sh` + `run-sim.sh` + CloudKit/OS Swift 适配器） |

---

## 3. 当前实施进度

- **V1 基础闭环（Tickets 01–09）**：已完成并验收，覆盖离线 SQLite CRUD、双态份量缩放、CoW Fork、只增 `CookLog`、SHA-256 `MediaStore` + GC、多 `CookSession` + 并发 `CookingTimer`、字段级 HLC-LWW 同步、AI `RecipeDraft` 审批守卫与温暖编辑杂志风双端 UI 壳。
- **V2 权威契约、开放插件与 Agent 生态（Issues 01–08，已全量落地验收）**：
  - `01` Schema.org `Recipe` (W3C JSON-LD) 双向映射、`NutritionProfile`、ISO 8601 Duration、版本化 JSON Schema Draft 2020-12 契约（`docs/schemas/recipe.schema.json`）与内核动作。
  - `02` `.mise` `RecipeBundleManifest` v2（`docs/schemas/bundle-manifest.v2.schema.json`，向后兼容 v1）、SQLite 无损迁移 + HLC-LWW 同步字段、安全 ZIP 落库前校验、同源三态幂等与冲突转 `RecipeDraft`。
  - `03` 版权原创 `.mise` v2 `StarterPack`、`app_meta["starter_pack_seeded"]` 一次装载（清空后重启不回填）、桌面与 iOS 真实 SQLite 持久化启动与 UI 导入/重载入口。
  - `04` `mise-plugins` 接入 `ironside-plugins`（静态 + WASM Component Model 沙箱、default-deny、运行期撤权、故障/卸载自动幂等回收）与 `KernelPluginBridge`，注册 `mise.importer` / `mise.transformer` / `mise.tool` 及内核 `mise.list_plugins` / `mise.invoke_plugin_tool`。
  - `05` 官方 `CookLikeHOC` 参考 `mise.importer` 插件（14 顶层品类 → `Collection`、`配料/` → 「配料」`Collection`、保留括号备注与非数值态、正则时长提取、`## 营养成分` 表格、≤2048px 图片规范化）与 `.gitignore` 版权隔离。
  - `06` `mise.ui_slot` 3 个原生槽位（`recipe_detail_footer` / `library_sidebar_tab` / `cook_session_overlay`）零 WebView 声明式渲染、受控动作派发、可选 `island.declare` 原生岛与 `mdsg check` Light/Dark 双端视觉验收。
  - `07` 独立 `mise-cli` 工具链与标准 **MCP `2026-07-28`** 服务端（stdio 与 Streamable HTTP `/mcp`）。
  - `08` 面向小白与 AI 的公开菜谱包规范文档（`docs/specs/recipe-bundle-public-spec.md`）、公开 `mise-recipes` Skill（`skills/mise-recipes/SKILL.md`，已软链至 `.agents/skills` / `.claude/skills`）及正反例零漂移自动化测试。

- **后续待办**：
  - 将 `apps/mobile/ios/App/MiseAppleCapabilities.swift` 中的通用原生能力（`PHPicker`、防锁屏常亮、定时本地通知）回馈至 `ironside` 框架并在真机 Xcode 工程联调。
  - V2 AI 厨师增强：接入可插拔 `AiProvider`（BYOK OpenAI 兼容 / 本地 Ollama / 苹果 FoundationModels）、周计划与采购清单。

---

## 4. 关键文档、公开入口与质量门禁

- 术语表：[GLOSSARY.md](file:///Users/cyrus/codes/hubs/mise/GLOSSARY.md)
- 架构决策：[docs/adr/](file:///Users/cyrus/codes/hubs/mise/docs/adr)（`0001`–`0007`）
- 规格书：[V1](file:///Users/cyrus/codes/hubs/mise/docs/specs/v1-mise-foundation.md) · [V2](file:///Users/cyrus/codes/hubs/mise/docs/specs/v2-recipe-contracts-plugins-and-agents.md) · [公开菜谱包规范](file:///Users/cyrus/codes/hubs/mise/docs/specs/recipe-bundle-public-spec.md)
- 权威 JSON Schema（Draft 2020-12 单一真源）：`docs/schemas/recipe.schema.json`、`docs/schemas/bundle-manifest.v2.schema.json`（配套正反例位于 `docs/examples/contracts/`）
- 公开 Skills（均已软链至 `.agents/skills` 与 `.claude/skills`）：
  - UI 设计与视觉验收：[skills/mise-design/SKILL.md](file:///Users/cyrus/codes/hubs/mise/skills/mise-design/SKILL.md)（CLI：`skills/mise-design/scripts/mdsg --json check`）
  - 菜谱包制作与 MCP `2026-07-28` 协作：[skills/mise-recipes/SKILL.md](file:///Users/cyrus/codes/hubs/mise/skills/mise-recipes/SKILL.md)（CLI：`mise-cli`）
- 品牌标志「鲜 m」：[assets/logo/README.md](file:///Users/cyrus/codes/hubs/mise/assets/logo/README.md)
- 设计规范：[DESIGN.md](file:///Users/cyrus/codes/hubs/mise/docs/designs/DESIGN.md)
- 质量门禁：
  ```bash
  cargo fmt -p mise-core -p mise-store -p mise-kernel -p mise-plugins -p mise-app -p mise-cli -p mise-desktop -p mise-mobile-bridge -- --check
  cargo clippy --workspace --all-targets --offline -- -D warnings
  cargo test --workspace --offline
  ```
- 构建档位：根 `Cargo.toml` 设了 `[profile.dev.package."*"] opt-level = 3`，dev 构建也优化依赖（ironside / taffy / cosmic-text / harfrust），保证真机点击响应零卡顿；mise 自身 crate 仍为 `opt-level = 0`，增量编译不受影响。
