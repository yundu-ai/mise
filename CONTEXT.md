# Mise 项目全局上下文（CONTEXT.md）

> 本文档是 **Mise** 跨 Agent / 跨 Session 的统一入场上下文（基于本地路径依赖的 Ironside `v0.6.0`，Rust Edition 2024，`rust-version = 1.85`）。

---

## 1. 项目定位与架构红线

- **产品定位**：面向个人私房库 + 公开社区 + AI 厨师的跨端原生食谱 App，按 **V1（个人闭环 + iCloud）→ V2（AI 厨师 + 采购/周计划 + 轻量分享）→ V3（社区广场 + 评论后端）** 递进。
- **优先平台**：iOS / macOS，核心业务逻辑 100% 平台无关，后续可扩展 Windows / Linux / Android / HarmonyOS。
- **零 WebView / DOM**：严格遵循 Ironside 纯原生渲染路线，编辑表单走 Ironside 统一 `.native()` 6 类原生控件，浏览与沉浸式做菜态走 GPU 自绘。
- **文件组织红线**：全仓手写 `.rs` 生产文件严格 `<= 500` 行、零 `A/A.rs` 模块套娃、零 `#[path = "..."]`、子目录单测归位 `tests.rs`、回复全程使用简体中文。

---

## 2. 四包共享库 + 双端应用壳（`crates/` + `apps/`）

| 路径 / Crate | 核心职责 |
| :--- | :--- |
| `crates/core` (`mise-core`) | 纯领域模型（`Recipe`, `RecipeOrigin`, `IngredientLine`, `CookStep`, `Collection`, `CookLog`, `MediaAsset`, `CookSession`, `CookingTimer`, `RecipeDraft`, `Visibility`, `RecipeBundleManifest`）、双态份量缩放、分数索引、HLC 与平台无关 `SyncTransport` trait |
| `crates/store` (`mise-store`) | 本地 SQLite 单一真源（`MiseStore`）、字段级 HLC-LWW 增量同步引擎（`sync/`）、内容寻址外部媒体存储与可达性 GC（`MediaStore`）、安全 `.mise` ZIP `RecipeBundle`（UTI `com.mise.recipe-bundle`）与 Markdown 双向导入导出（`bundle/`） |
| `crates/kernel` (`mise-kernel`) | 无 UI `MiseKernelApp`（实现 `ironside_kernel::KernelApp`），承载全部状态机、JSON Schema Draft 2020-12 类型化 `Action`、8 大语义族 `SemanticTree`、多 `CookSession` + 全局 `CookingTimer` 托盘，以及 `RecipeDraft` / `Approval` AI 写入守卫 |
| `crates/app` (`mise-app`) | 温暖编辑杂志风 UI 壳（Light / Warm Charcoal Dark 自适应）、GPU 自绘浏览/详情/做菜视图、统一 6 类 `.native()` 编辑表单、全局常驻计时托盘与 `PlatformCapabilities` 桥接 trait |
| `packages/ui` (`mise-ui`) | 与业务无关的公共通用 GPU 自绘控件库（仅依赖 `ironside-{core,reactivity,widget}`）：`charts`（`GaugeRing`/`BubblePack`/`DotMeter`/`MiniBarChart`）、`inputs`（`ArcDial`/`AmountStepper`/`SegmentedPills`/`OptionTiles`/`MonthCalendar`）、`surfaces`（`GenerationCard`/`ExpandableStack`/`ReceiptCard`/`SpiralBinder`/`WidgetTile`/`PlateGrid`）、`overlays`（`ActionFan`/`VerificationSheet`/`ScanFrame`/`FloatingDock`/`PagedArrows`）；65 项单测；20 个控件已全部以菜谱语义接入 `crates/app`（书架、厨房节奏看板、备料清单、份量步进、分步翻页、计时表盘、AI 草稿生成与校验），`mdsg check` 截图已验收 |
| `apps/desktop` (`mise-desktop`) | macOS / 桌面原生启动入口（`WinitHost` + Metal GPU + AppKit `.native()`）：`cargo run -p mise-desktop` |
| `apps/mobile/bridge` & `apps/mobile/ios` | 移动 `staticlib` C-ABI 桥接（零 `winit`/零 Web DOM）+ iOS Xcode 工程（`MiseApp.xcodeproj` + `build-ios.sh` + `run-sim.sh` + CloudKit/OS Swift 适配器） |

---

## 3. 当前 V1 实施进度

- **已完成并验证（Tickets 01–09 全量落地，15 项无头单元/集成测试全绿，Clippy `-D warnings` 零警告）**：
  - `01` Workspace 骨架、`Recipe`/`Collection` CRUD、离线检索与 SQLite 持久化
  - `02` 分组双态 `IngredientLine` 实时缩放、`CookStep` 分数索引排序与 CoW `RecipeOrigin` Fork
  - `03` 独立只增 `CookLog` 时间线（零污染 `Recipe` 本体）
  - `04` SHA-256 内容寻址 `MediaStore`（长边 ≤ 2048px 规范化、去重、可达性 GC）
  - `05` 多菜并行 `CookSession` 与并发 `CookingTimer` 状态机 + 全局语义树计时托盘
  - `06` 字段级 HLC-LWW 增量同步引擎、`SyncTransport` 与双端离线并发合并验证
  - `07` AI `RecipeDraft` + Ironside `Approval` 守卫（禁止 AI 静默直写正式库）
  - `08` `.mise` `RecipeBundle` 安全 ZIP（含路径穿越与 CRC-32 校验）与 Markdown 双向导入导出
  - `09` 温暖编辑杂志风 `MiseApp`、6 类 `.native()` 表单控件验证、以及 `platform-shells/apple/` CloudKit & OS 桥接骨架

- **后续待办（真机/V2）**：
  - 将 `platform-shells/apple/MiseAppleCapabilities.swift` 中的通用原生能力（`PHPicker`、防锁屏常亮、定时本地通知）回馈至 `ironside` 框架并在真机 Xcode 工程联调。
  - V2：接入可插拔 `AiProvider`（BYOK OpenAI 兼容 / 本地 Ollama / 苹果 FoundationModels）、周计划与采购清单。

---

## 4. 关键文档与门禁

- 术语表：[GLOSSARY.md](file:///Users/cyrus/codes/hubs/mise/GLOSSARY.md)
- 架构决策：[docs/adr/](file:///Users/cyrus/codes/hubs/mise/docs/adr)（`0001`–`0005`）
- V1 规格书：[docs/specs/v1-mise-foundation.md](file:///Users/cyrus/codes/hubs/mise/docs/specs/v1-mise-foundation.md)
- 品牌标志「鲜 m」（m 两拱 + 羊角 + 俯视鱼，鱼羊为鲜）：定稿文件与使用规范见 [assets/logo/README.md](file:///Users/cyrus/codes/hubs/mise/assets/logo/README.md)，SVG 母版在 `assets/logo/svg/`，App/Web 图标在 `assets/logo/symbol/`，开场动画 `assets/logo/animation/mise-intro.html`；配色与 `crates/app/src/theme/palette.rs` 同源
- 设计规范与前端视觉门禁：[DESIGN.md](file:///Users/cyrus/codes/hubs/mise/docs/designs/DESIGN.md)（Apple HIG + Apple Fluid Interfaces + M3 五档响应式断点与 Canonical Layouts），统一 Design Tokens 位于 `crates/app/src/theme/{palette,tokens,layout}.rs`，符合 `agentskills.io/specification`、`cli-creator` 与 `clig.dev` 的可复用 Skill 位于 [skills/mise-design/SKILL.md](file:///Users/cyrus/codes/hubs/mise/skills/mise-design/SKILL.md)（已软链至 `.agents/skills` / `.claude/skills`），可组合短名 CLI `mdsg`：`skills/mise-design/scripts/mdsg --json check`
- 质量门禁：
  ```bash
  cargo fmt -p mise-core -p mise-store -p mise-kernel -p mise-app -- --check
  cargo clippy --workspace --all-targets --offline -- -D warnings
  cargo test --workspace --offline
  ```
- 构建档位：根 `Cargo.toml` 设了 `[profile.dev.package."*"] opt-level = 3`，dev 构建也优化依赖
  （ironside / taffy / cosmic-text / harfrust）。未优化时每次点击的整屏重排 + 文本重新整形在真机上约
  270ms（26 次 microhang），开启后零 hang；mise 自身 crate 仍为 `opt-level = 0`，增量编译不受影响。
