# Mise 项目全局上下文（CONTEXT.md）

> 本文档是 **Mise** 跨 Agent / 跨 Session 的统一入场上下文（基于本地路径依赖的 Ironside `v0.6.0`，Rust Edition 2024，`rust-version = 1.85`）。

---

## 1. 项目定位与架构红线

- **产品定位**：面向 **C1（2–4 口双职工小家庭备餐主厨）→ A（认真下厨的品质生活者）→ B（极客 / AI 重度用户）** 演进的 Local-First 跨端原生食谱与厨房操作系统；1.0 聚焦 **macOS + iOS 双端联动** 的「`KitchenProfile` → `RecipeInbox` → `MealPlan` → `ShoppingList` → `CookSession`」每周高频闭环，**砍掉重运营中心化 UGC 社区与重度冰箱库存账本**，以去中心化 `.mise` 菜谱包分发替代。
- **商业化与广告红线**：免费版永久可用（含类 X/Twitter 风格原生信息流广告，严格遵守 **`CookSession` 与开屏永远零广告、零弹窗/插屏、纯原生组件渲染** 三条铁律）；Mise Pro（年订阅为主 + 买断可选，支持 Apple Family Sharing）提供无广告、嵌入式 AI 微工具、智能周计划与同步增强。
- **优先平台**：iOS / macOS，核心业务逻辑 100% 平台无关；Android 真机链路（荣耀 90 GT / MagicOS）已打通并通过核心闭环验证（见 `apps/mobile/android/README.md`），后续可扩展 Windows / Linux / HarmonyOS。
- **零 WebView / DOM**：严格遵循 Ironside 纯原生渲染路线，编辑表单走 Ironside 统一 `.native()` 6 类原生控件（Android 壳暂未接入 Native View Island，由 `crates/features/src/views/editor.rs` 的 `PlatformNative` 回退为引擎自绘同形控件；iOS / 桌面仍走 `.native()`），浏览、沉浸式做菜态与声明式插件 UI 槽位走 GPU 自绘。
- **文件组织红线**：全仓手写 `.rs` 生产文件严格 `<= 500` 行、零 `A/A.rs` 模块套娃、零 `#[path = "..."]`、子目录单测归位 `tests.rs`、回复全程使用简体中文。

---

## 2. 共享核心库 + 共享 UI + 独立端壳与生态适配（`crates/` + `apps/` + `platforms/` + `tools/`）

| 路径 / Crate | 核心职责 |
| :--- | :--- |
| `crates/core` (`mise-core`) | 纯领域模型（`Recipe`, `NutritionProfile`, `RecipeOrigin`, `IngredientLine`, `CookStep`, `Collection`, `CookLog`, `MediaAsset`, `CookSession`, `CookingTimer`, `RecipeDraft`, `Visibility`, `RecipeBundleManifest` v1/v2）、ISO 8601 时长、双态份量缩放、分数索引、HLC 与六边形端口 trait（`SyncTransport` / `AiProvider` / `PlatformCapabilities`），以及 Schema.org `Recipe` JSON-LD 双向映射与离线 JSON Schema Draft 2020-12 校验（单一真源嵌入 `docs/schemas/`）；保持零翻译/零 Fluent 依赖 |
| `crates/i18n` (`mise-i18n`) | 业务层独立国际化基础设施（ADR-0011，零依赖 `mise-core`/`ironside-*`/UI）：基于 Project Fluent 管理编译期嵌入的 `zh-CN`/`en-US` `.ftl` 目录、BCP-47 语言协商与回退（兜底 `en-US`）、显式 `I18nContext`（含派生 `LayoutDir`）、轻量数字/日期/星期/烹饪时长格式化及全语言键/占位符契约测试 |
| `crates/store` (`mise-store`) | 本地 SQLite 单一真源（`MiseStore` + v1→v3 无损增量迁移）、字段级 HLC-LWW 增量同步引擎与异步 outbox 桥（`sync/`）、内容寻址外部媒体存储与可达性 GC（`MediaStore`）、安全 `.mise` v1/v2 `RecipeBundle`（UTI `com.mise.recipe-bundle`）、版权原创内置 `StarterPack` 与 Markdown 双向导入导出 |
| `crates/kernel` (`mise-kernel`) | 无 UI `MiseKernelApp`（实现 `ironside_kernel::KernelApp`），承载全部状态机、JSON Schema Draft 2020-12 类型化 `Action`、8 大语义族 `SemanticTree`、多 `CookSession` + 全局 `CookingTimer` 托盘，以及 `RecipeDraft` / `Approval` AI 写入守卫 |
| `crates/plugins` (`mise-plugins`) | 复用 `ironside-plugins`（静态 Rust + 可选 `wasm-sandbox` Wasmtime Component Model / WIT 沙箱、默认拒绝 `CapabilityPolicy`、运行期撤权与异常/卸载自动幂等回收）与 `KernelPluginBridge`；注册 4 类契约化扩展点（`mise.importer`、`mise.transformer` 强制走 `RecipeDraft`、`mise.tool`、`mise.ui_slot` 3 个原生槽位），并交付官方 `CookLikeHOC` 参考导入插件与 3 个内置示例槽位插件 |
| `crates/runtime` (`mise-runtime`) | 无头跨端应用运行时总控（ADR-0010）：统一解析数据目录、打开本地 SQLite 与 `StarterPack` 一次播种、组装 `AgentKernel<MiseKernelApp>` + `MisePluginHost` + `PlatformCapabilities`、统一人类 `Action` 写入命令、1s 计时器时钟步进以及面向原生生态（`AppIntents` / `CloudKitSyncTransport`）的窄 JSON 桥接（`dispatch_bridge_json`），由 Desktop / Mobile / CLI 共同复用 |
| `crates/ui` (`mise-ui`) | 与业务无关的公共通用 GPU 自绘控件库（20 个控件、65 项单测） |
| `crates/features` (`mise-features`) | 纯共享跨端业务 UI 积木（零端壳、零 `winit`、零 C-ABI）：温暖编辑杂志风 Design Tokens（`theme/`）、内置菜谱摄影与统一 `BitmapTextureRegistry` 构造（`media.rs`）、共享多列网格与双栏 Master-Detail 自适应积木（`adaptive.rs`）、基于 `MiseRuntime` 单一真源投影的视图状态（`state/`）以及全套业务视图（引导/周计划/采购清单/菜谱库/详情/沉浸做菜/6 类 `.native()` 表单/草稿审阅/收件箱与扫码同步/3 个声明式插件槽位） |
| `apps/desktop` (`mise-desktop`) | macOS / 桌面原生应用与工作台壳（左侧常驻 Sidebar + 顶部工作区工具栏 + 2–3 列菜谱摄影网格 + Master-Detail 双栏切换 + `WinitHost` 自动同步内置菜谱纹理 + 编译期 `platform/{macos,other}.rs` Platform Slice）：`cargo run -p mise-desktop` |
| `apps/mobile/shell` (`mise-mobile-shell`) | 移动端触控优先纯 Rust UI 壳（iPhone `< 600pt` Large Title + 固定底部 4-Tab 栏；iPad 横屏 `>= 600pt` 顶部胶囊导航 + 复用共享双栏 Master-Detail，零 `winit`、零 C-ABI 符号） |
| `apps/mobile/ffi` (`mise-mobile-ffi`) | 移动 `staticlib` C-ABI 桥接（零 `winit`/零 Web DOM）：iOS 链入静态库，Android 将 `libmise_mobile_ffi.a` 与模板热路径 JNI 共同链接进 `libmise_jni.so`；导出 Ironside 渲染桥 + `mise_mobile_register` / `mise_mobile_set_viewport_width` / `mise_mobile_tick` / `mise_mobile_handle_back` / `mise_mobile_set_entitlement` / `mise_mobile_dispatch_bridge_json` / `mise_string_free` |
| `apps/mobile/ios` & `platforms/apple/MiseAppleKit` | 极薄 iOS Xcode 启动壳（实时宽度回传适配 iPad 横屏/分屏、计时器步进、StoreKit 2 权益同步）+ 抽离为跨 iOS 16+ / macOS 13+ 本地 Swift Package 的 `MiseAppleKit`（`MiseAppleCapabilities`、`CloudKitSyncTransport`、`AppIntents` 与直连 SQLite 的真实 `MiseRustBridge`） |
| `apps/mobile/android` | Android Gradle 多模块宿主（`:app` 可安装 APK `com.mise.app` + `:ironside-shell` 复用 Ironside Android shell 模板，产物 `libmise_jni.so`）：`MiseActivity` 改 `loadLibrary("mise_jni")`、数据目录 / 工厂注册 / viewport / 100ms tick / `onBackPressed → nativeMiseBack`；`IronsideActivity.dispatchKeyEvent` 接入 IME 激活时的硬件键注入（`adb shell input text`）；`mise_bridge_jni.c` 新增 JNI 包装；`build-android.ps1` 一键 `cargo ndk` + Gradle + 可选安装；已在荣耀 90 GT（Android 16 / MagicOS）真机完成引导、四 Tab、详情、做菜计时、新建菜谱、冷启持久化、图标矢量化、返回键、`adb input text` 验证 |
| `apps/cli` (`mise-cli`) | 独立命令行工具（复用 `mise-runtime`，避开 `jdx/mise` 冲突）：`doctor`、`schema export`、`validate`、`pack`、`import`、`export`、`plugins list|run` 与标准 **MCP `2026-07-28`** 服务端 |
| `tools/visual-audit` (`mise-visual-audit`) | 独立无头 2x Retina 视觉审计截图渲染器，同时覆盖 `DesktopApp`、`MobileApp`（iPhone + iPad 横屏）Light/Dark 12 组场景 |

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

- **1.0 上架冲刺：家庭备餐闭环、扫码协同与商业化收口（Issues 01–07，已全量落地并通过全工作区门禁）**：
  - `01` `KitchenProfile` 首次 ≤3 步画像（角色 C1/A/B、常驻人数、口味忌口、常用厨具）、SQLite v2→v3 无损迁移 + HLC-LWW 同步、按画像推荐排序与渐进式披露（C1/A 隐藏 MCP/WASM/CLI）。
  - `02` `MealPlan` 周计划编排（默认聚焦晚餐，早午可展开、继承家庭人数/单顿覆盖、一键拉起带份量 `CookSession`）与 HLC-LWW 同步。
  - `03` `ShoppingList` 安全合并引擎（同量纲 `g`/`kg`、`ml`/`L` 自动累加，异量纲与“少许”按同食材归组并列保留来源菜谱）、5 大超市动线分组、记忆「常备已有」与纯文本/Apple Reminders 导出。
  - `04` `RecipeInbox` 三通道（文本/Share Sheet、公开网页 Schema.org JSON-LD 零 AI 成本直取、拍照/截图 OCR）与可插拔 `AiProvider` 抽象（支持 BYOK / 本地 Ollama / Apple FoundationModels / 托管额度 + 离线 Mock），所有写提议强制走 `RecipeDraft` 审批守卫。
  - `05` 局域网扫码跨设备同步 `DeviceSyncSession`（短时效二维码 + SHA-256 CTR/HMAC-SHA256 端到端加密传输 `KitchenProfile`/菜谱/`MealPlan`/`ShoppingList`/`CookLog`/SHA-256 去重媒体，与 CloudKit 通道混用 HLC-LWW 零冲突）。
  - `06` 免费版类 X/Twitter 原生信息流广告位与 `Mise Pro` 权益门控（类型系统与测试双重守卫 **`CookSession` 与冷启动开屏永远零广告、零弹窗/插屏、清晰「推广」标识**）。
  - `07` 苹果双端原生能力桥接补齐（`MiseAppleCapabilities.swift` 新增 EventKit Reminders 导出与 StoreKit 2 Pro/Family Sharing 权益查询）及全工作区测试/行数/依赖树门禁通过。

- **架构重构里程碑（ADR-0010，2026-12-28 完成验收）**：
  - 将 `PlatformCapabilities` 下沉至 `crates/core`，抽出无头共享总控 `crates/runtime`（`mise-runtime`），统一 Desktop / Mobile / CLI 持久化启动、全部业务写入走 `AgentKernel` 单一真源、1s 计时器时钟与原生 `AppIntents`/CloudKit 同步桥；
  - 将 `packages/ui` 迁入 `crates/ui`，原 `crates/app` 纯化为 `crates/features`（含共享多列网格与双栏 Master-Detail 自适应积木及统一内置菜谱纹理注册）；
  - 物理拆分 `apps/desktop`（真实左侧常驻 Sidebar + 2–3 列菜谱摄影网格 + Master-Detail 双栏切换 + 补齐 Metal 纹理同步）与 `apps/mobile/{shell,ffi,ios}`（iPhone 底部 4-Tab + iPad 横屏双栏 Master-Detail + 实时宽度回传与计时器步进）；
  - 抽离跨 iOS 16+ / macOS 13+ 本地 Swift Package `platforms/apple/MiseAppleKit`（`MiseAppleCapabilities`、`CloudKitSyncTransport`、`AppIntents` 与直连 SQLite 的 `MiseRustBridge`），并迁出独立 `tools/visual-audit` 同步升级 `mdsg` 覆盖全三端 UI 审计。

- **业务层双语国际化（ADR-0011，`.scratch/v1-business-layer-i18n` Tickets `01`–`07`，已全量落地验收）**：
  - 新增零依赖 `mise-core`/`ironside-*`/UI 的 `crates/i18n`（`mise-i18n`），基于 Project Fluent 管理编译期嵌入的 `zh-CN` / `en-US` `.ftl` 目录与键/占位符一致性契约测试；`mise-core` 与 `mise-kernel` 保持零翻译依赖。
  - 通过 `PlatformCapabilities::preferred_locales()`（桌面接 `sys-locale`，Apple 经 `mise_mobile_set_preferred_locales` 注入 `Locale.preferredLanguages`）与设备级本地 `app_meta["device_locale"]` 实现「手动覆盖 → OS 协商 → 兜底 `en-US`」，不写入 `KitchenProfile`、不触发 HLC-LWW 同步。
  - 交付双语原创 `.mise` v2 `StarterPack`（首次启动按协商语言播种，切语言零覆盖，重新导入按新语言转 `RecipeDraft`）、`ShoppingList` 动线/导出与计量单位解耦、`CookingTimer` 通知标题与原生广告标识本地化、内建 `MisePlugin` 3 槽位双语化、全量 `mise-ui`/桌面壳/移动壳/12 个业务视图 `.ftl` 迁移、`MiseAppleKit` `.xcstrings`（`en` / `zh-Hans`）以及 `tools/visual-audit` 19 组双语三端 2x Retina 审计截图。

- **Android 端适配与真机验证（2026-12-29）**：
  - 新增 `apps/mobile/android`（Gradle 8.9 / AGP 8.7.2 / Kotlin 2.0.21 / compileSdk 35 / minSdk 26 / NDK 27.2.12479018 / CMake 3.22.1），`build-android.ps1` 一键完成 `cargo ndk -t arm64-v8a build -p mise-mobile-ffi --release` + `:app:assembleDebug`（`libmise_jni.so` 同时链入静态 `libmise_mobile_ffi.a` 与模板 `ironside_control_jni_gen.c`）。
  - 修复：`app` 清单改为 `Theme.Mise`（NoActionBar + `windowLightStatusBar` + 透明系统栏 + `#F7F5F0` 底色）消除顶部系统 ActionBar 与浅色内容下白字状态栏；`apps/mobile/shell/src/chrome.rs` 的「＋」新建前清空 `selected_recipe_id` 与 `edit_form.title/notes`，避免新建菜谱预填并覆盖当前选中菜谱（与桌面 `sidebar.rs` 行为对齐）；`crates/features/src/views/cooking.rs` 计时数字 `flex_shrink: Some(0.0)` 修复 366dp 窄屏下 "09:3/8" 折行；`crates/features/src/views/editor.rs` 新增 `PlatformNative` trait，Android 无 Native View Island 时回退引擎自绘 6 类控件（非 Android 仍 `.native()`）。
  - 真机验收（荣耀 90 GT / MAG-AN00 / Android 16 / MagicOS，1200×2664 @524dpi）：安装与启动、引导 3 步（角色 / 人数 / 口味）、底部 4 Tab、菜谱详情与份量步进、做菜页 + 10 分钟计时递减与跨进程恢复、主题切换、新建菜谱（不预填 → 软键盘输入 → 保存第 5 条且原菜谱保留）、`am force-stop` 冷启后状态与数据持久化、编辑器控件无障碍节点 / 聚焦 / IME 删除链路均通过；已知限制为 tofu 符号字形（与 Ironside Android 模板一致）、系统返回键未接入应用内返回（无 back FFI）、荣耀安装需系统弹窗确认（可能追加指纹验证），详见 `apps/mobile/android/README.md`。
  - 第二轮修复（同日）：新增 `crates/features/src/icons.rs`（`MiseIcon` / `icon_node`，用 Ironside `VectorGraphicData` 替代字体符号图标）并替换主题切换、底部 Tab、引导角色、做菜退出/计时器等符号；本地 `ironside` `crates/widget` 新增 `controls/chevron.rs` 供 select/date 下拉箭头绘制；`mise_mobile_handle_back()` + `MiseActivity.onBackPressed` 接通系统返回键；`IronsideActivity.dispatchKeyEvent` 接通 `adb shell input text`；`crates/features/src/views/drafts.rs` 的 `↻` 改为文字「重播」。`cargo test -p mise-features -p mise-mobile-ffi -p mise-mobile-shell -p mise-i18n`、`cargo clippy -p mise-features -p mise-mobile-shell -p mise-mobile-ffi --all-targets -- -D warnings`、`ironside-widget` `cargo check` 均通过。
  - 真机复验（同机）：矢量图标（主题月/日、四个 Tab、做菜页退出 ✕ 与时钟、编辑页日期/可见范围箭头、草稿页对比度图标）渲染正常无 tofu；系统返回键在详情/编辑页回应用内、菜谱库根页面回桌面；`adb shell input text 'AdbTest123'` 写入标题成功。注意：`adb push` + `adb shell pm install -r` 实测同样会触发荣耀系统安装确认（继续 → 知道了 → 勾选风险确认 → 继续安装，有时追加屏内指纹验证），无法从命令行绕过。
  - 编辑页标题修复：新增 `nav-edit-recipe-existing`（编辑菜谱 / Edit Recipe）与 `MiseUiState::screen_title()`，编辑已有菜谱时移动端大标题与桌面工具栏标题显示「编辑菜谱」，新建仍显示「新建菜谱」；真机复验通过。
  - 草稿页「重播」动作栏修复（同日第三轮）：真机点 Done 态生成卡片不出现动作栏，同机无障碍树可见 `mise/drafts/generation_card/action-0`（「重播光晕」按钮）节点但 bounds 在卡片外、画面被裁掉。根因是 `crates/ui/src/surfaces/generation/rail.rs` 的 `ActionRail` 根容器使用 `Position::Absolute`，在移动壳 `MobileApp` 的滚动裁剪容器内漂出卡片边界导致既不可见也点不到；改为普通 Stack 子层填满卡片（去掉绝对定位），并在 `apps/mobile/shell/src/tests.rs` 新增真实 366pt `MobileApp` 视口回归测试 `mobile_draft_action_rail_opens_inside_the_card_on_tap`（点卡片 → 圆钮落在卡内 → 点「重播」收起动作栏重启生成），`crates/ui/src/surfaces/generation/tests.rs` 保留触摸 + 父组件重建不丢动作栏的回归测试。`cargo test -p mise-ui -p mise-features -p mise-mobile-shell` 全部通过；真机复验见 `apps/mobile/android/README.md`。

- **后续待办（详见 `docs/specs/product-strategy-and-roadmap.md` 第 9 节）**：
  - 真机联调与 TestFlight 打包：在真机 Xcode 工程完成 CloudKit Private DB 实测、StoreKit 2 沙盒购买与 `MiseAppleCapabilities.swift` 通用原生能力回馈至 `ironside`。
- **延后路线图（V1.5 / V2.0+）**：跨 Apple ID 多人 `Household`（`CKShare`）、视频语音转写收录、其余三端（Win/Linux/HarmonyOS）、去中心化 `.mise` 菜谱包索引、厨房免提交互（语音/Live Activity/Watch）。

---

## 4. 关键文档、公开入口与质量门禁

- 术语表：[GLOSSARY.md](GLOSSARY.md)
- 架构决策：[docs/adr/](docs/adr/)（`0001`–`0011`）
- 规格与战略：[产品战略与路线图](docs/specs/product-strategy-and-roadmap.md) · [V1](docs/specs/v1-mise-foundation.md) · [V2](docs/specs/v2-recipe-contracts-plugins-and-agents.md) · [公开菜谱包规范](docs/specs/recipe-bundle-public-spec.md)
- 权威 JSON Schema（Draft 2020-12 单一真源）：`docs/schemas/recipe.schema.json`、`docs/schemas/bundle-manifest.v2.schema.json`（配套正反例位于 `docs/examples/contracts/`）
- 公开 Skills（均已软链至 `.agents/skills` 与 `.claude/skills`）：
  - UI 设计与视觉验收：[skills/mise-design/SKILL.md](skills/mise-design/SKILL.md)（CLI：`skills/mise-design/scripts/mdsg --json check`）
  - 菜谱包制作与 MCP `2026-07-28` 协作：[skills/mise-recipes/SKILL.md](skills/mise-recipes/SKILL.md)（CLI：`mise-cli`）
- 品牌标志「鲜 m」：[assets/logo/README.md](assets/logo/README.md)
- 设计规范：[DESIGN.md](docs/designs/DESIGN.md)
- 质量门禁：
  ```bash
  cargo fmt -p mise-core -p mise-i18n -p mise-store -p mise-kernel -p mise-plugins -p mise-runtime -p mise-ui -p mise-features -p mise-cli -p mise-desktop -p mise-mobile-shell -p mise-mobile-ffi -p mise-visual-audit -- --check
  cargo clippy --workspace --all-targets --offline -- -D warnings
  cargo test --workspace --offline
  ```
- 构建档位：根 `Cargo.toml` 设了 `[profile.dev.package."*"] opt-level = 3`，dev 构建也优化依赖（ironside / taffy / cosmic-text / harfrust），保证真机点击响应零卡顿；mise 自身 crate 仍为 `opt-level = 0`，增量编译不受影响。
