---
title: "Mise 1.0 Launch: Household Meal-Planning Loop, QR Cross-Device Sync & Native Monetization"
status: ready-for-agent
triage: ready-for-agent
version: "1.0"
---

## Problem Statement

Mise 已完成本地 SQLite 单一真源、份量缩放、沉浸式 **CookSession**、权威 **RecipeContract**、开放 **MisePlugin** 与 MCP 协议等硬核底层建设，但在面向 **C1（2–4 口双职工小家庭备餐主厨）→ A（认真下厨的品质生活者）→ B（极客 / AI 重度用户）** 正式推向 macOS 与 iOS 1.0 上架时，仍存在四个阻断日常高频留存与商业闭环的核心缺口：

- **冷启动缺乏场景贴合度**：首次打开应用时无法区分家庭备餐主厨、独享品质生活者与极客玩家，导致首页焦点、默认用餐份量、初始 **StarterPack** 推荐与高级开发者入口未能按需匹配。
- **缺少每周高频的「排菜 → 买菜」闭环**：家庭主厨每周最痛的决策不是查看单道菜谱，而是“这周晚饭吃什么”与“去超市怎么一次买齐且不漏买、不买重”；缺少 **MealPlan** 与 **ShoppingList** 会让应用陷入低频工具陷阱。
- **外部种草菜谱录入摩擦高**：用户在小红书、微信、公开美食网站或纸质书上看到好菜时，仍需手动逐条录入食材与步骤，缺少统一、合规、经 **RecipeDraft** 审批护航的 **RecipeInbox** 与嵌入式 AI 微工具。
- **多设备协同与商业化尚未闭环**：当用户在 iOS 选好画像、录好菜谱后换到 macOS（或未开启 iCloud、首次迁移大量图片）时，缺少类似微信历史记录同步的局域网扫码直连体验；同时，免费版与 Mise Pro 的权益边界、以及符合温暖杂志风且绝不打扰厨房实操的原生信息流广告机制尚未落地。

## Solution

围绕 **C1 → A → B** 演进主线与 macOS + iOS 苹果双端联动，在严格遵守 ADR-0001 至 ADR-0009 的前提下，交付 Mise 1.0 的完整高频家庭备餐闭环与商业化收口：

- **首次 ≤ 3 步 `KitchenProfile` 引导与渐进式披露**：首次启动采集下厨角色、常驻用餐人数、口味与忌口标签及常用厨具（可跳过、可随时修改并跨设备同步），自动驱动首页默认视图、默认份量、初始推荐与 AI 改编约束；对 C1/A 用户隐藏 MCP/WASM/CLI 等技术术语，仅对 B 画像或主动开启「开发者模式」的用户完整露出。
- **`MealPlan` + `ShoppingList` 每周高频留存主干**：提供按日与餐次槽位（默认聚焦晚餐，早午可展开）的极简周计划，每道计划菜独立记录份量并可一键直达 **CookSession**；支持从选定日期一键汇总生成 **ShoppingList**，采用安全食材合并策略（同标准食材且同可换算量纲自动累加，异量纲或非数值备注按同食材归组并列并标注来源 **Recipe**），按超市动线分组、记忆「常备已有」，并支持一键导出至 Apple 提醒事项或纯文本分享给伴侣买菜。
- **`RecipeInbox` 极速多源收件箱与嵌入式 AI 微工具**：聚焦三条零反爬风险、高成功率的合规入口（剪贴板/系统 Share Sheet 文本、公开网页优先零成本解析 Schema.org JSON-LD 后降级 AI 抽取、拍照/截图本地 OCR + AI 抽取），全部经 **RecipeDraft** 审阅落盘；并基于可插拔 `AiProvider` 提供克制的嵌入式微工具（忌口/余料改编、营养估算、一键智能排本周菜单）。
- **双通道跨设备协同（CloudKit + `DeviceSyncSession`）**：保留同 Apple ID 下的 CloudKit 自动增量同步，同时新增基于现有 `SyncTransport` 与 HLC-LWW 底座的局域网扫码加密直连同步，实现“在 iOS 选好画像与菜谱，在 macOS 扫码一键同步历史记录与图片”的无门槛跨设备协同。
- **免费版类 X/Twitter 原生信息流广告 + Mise Pro 无广告商业化**：免费版永久可用，仅以与菜谱卡片和日志条目高度融合的纯原生信息流卡片稀疏穿插广告（清晰标注「推广」），严格守卫 **`CookSession` 沉浸做菜态与冷启动开屏永远零广告、严禁弹窗/全屏插屏、零 WebView** 三条铁律；Mise Pro（年订阅为主 + 买断可选，支持 Apple Family Sharing）全局零广告并解锁 AI 微工具、智能排菜与多端增强能力。

## User Stories

### 首次画像引导（KitchenProfile）与渐进式披露

1. As a first-time Mise user, I want a concise onboarding flow of at most 3 steps to set up my KitchenProfile (cooking role, household size, dietary preferences/restrictions, and common appliances), so that Mise immediately feels tailored to my kitchen without tedious forms.
2. As a first-time Mise user, I want the option to skip onboarding and edit my KitchenProfile at any time later, so that I am never blocked from exploring the app.
3. As a family meal planner (C1), I want choosing the family planner role to set my default home focus to the weekly MealPlan and default serving size to my household size, so that I can plan tonight's and this week's dinners in seconds.
4. As a solo quality-focused cook (A), I want choosing the solo cook role to open directly into my private Recipe library with my serving size preset, so that browsing and cooking stay effortless.
5. As a family planner or solo cook (C1/A), I want technical terms like MCP, WASM, JSON-LD, and CLI hidden from my everyday UI while official plugins appear as simple import sources or kitchen tools, so that the app stays warm and approachable.
6. As a power user or AI builder (B), I want selecting the geek/AI role or toggling Developer Mode in settings to surface MCP connection setup, plugin management, `.mise` bundle export, and CLI guides, so that I can harness Mise's open ecosystem without cluttering mainstream users.
7. As a first-time user, I want my KitchenProfile dietary preferences and role to filter or highlight the most relevant Recipes from the built-in StarterPack, so that my initial library immediately matches what my household actually eats.
8. As a multi-device user, I want my KitchenProfile to persist in local SQLite and sync automatically across my devices, so that I never have to answer onboarding questions twice.

### 周计划（MealPlan）与做菜态联动

9. As a family meal planner, I want to view a weekly MealPlan organized by date and meal slots (breakfast, lunch, dinner) with dinner expanded by default and breakfast/lunch collapsible, so that weekday dinner planning stays clean and focused.
10. As a family meal planner, I want to assign one or more Recipes to any meal slot in my MealPlan, so that a single dinner can hold multiple dishes and soups.
11. As a family meal planner, I want each planned Recipe in a MealPlan slot to inherit my KitchenProfile household size by default while allowing per-meal serving overrides, so that hosting guests on Saturday does not alter my weekday defaults.
12. As a family meal planner, I want to move or swap a planned Recipe between dates or remove it with one gesture, so that last-minute schedule changes take seconds.
13. As a home cook, I want to launch an active CookSession directly from a planned Recipe in my MealPlan with its planned serving size pre-applied, so that scaling and timers are ready the moment I step into the kitchen.
14. As a family meal planner, I want my MealPlan changes to persist offline in local SQLite and converge across devices via field-level HLC-LWW sync, so that planning works on the subway or in a basement supermarket.

### 采购清单（ShoppingList）与安全合并

15. As a family meal planner, I want to generate a ShoppingList from any selected date range of my MealPlan in one tap, so that my weekend grocery run covers every planned dish.
16. As a grocery shopper, I want ShoppingList generation to automatically sum IngredientLines that share the same normalized ingredient name and compatible measurable units (such as grams/kilograms or milliliters/liters), so that I know the exact total quantity to buy.
17. As a grocery shopper, I want IngredientLines with incompatible units or non-numeric notes (such as "2 stalks", "50g", and "a pinch" of green onion) to be grouped under the same ingredient and displayed side by side with their source Recipe labels rather than guessed into a wrong number, so that I never buy the wrong amount.
18. As a grocery shopper, I want my ShoppingList automatically organized by supermarket aisle categories (produce, meat/seafood/eggs, pantry/seasonings, chilled/frozen, other), so that I do not backtrack across the store.
19. As a grocery shopper, I want to check off purchased items, add ad-hoc non-recipe items (like paper towels or milk), and mark staples as "already in pantry" with Mise remembering common pantry staples, so that I avoid buying duplicate soy sauce or salt.
20. As a family meal planner, I want to export or share my active ShoppingList to Apple Reminders or as clean formatted text for WeChat/Messages in one tap, so that my partner can pick up groceries even without a shared Mise account in 1.0.

### 极速多源收件箱（RecipeInbox）与嵌入式 AI 微工具

21. As a family meal planner, I want to paste copied recipe text or a link from Xiaohongshu, WeChat, or any website into RecipeInbox (or send it via the iOS/macOS Share Sheet) and receive a structured RecipeDraft within seconds, so that I stop losing saved recipes across chat apps.
22. As a home cook, I want RecipeInbox to parse public web pages that contain standard Schema.org Recipe JSON-LD deterministically with zero AI token cost before falling back to AI extraction for unstructured pages, so that imports are fast, accurate, and economical.
23. As a home cook, I want to snap a photo of a cookbook page or pick a recipe screenshot so local OCR plus the embedded AI micro-tool turns it into a structured RecipeDraft, so that physical books and image posts enter my library effortlessly.
24. As a home cook, I want every Recipe imported or adapted by RecipeInbox or an AI micro-tool to land as a reviewable RecipeDraft under the Approval guardrail rather than silently mutating my library, so that I stay in complete control of my recipes.
25. As a Mise Pro user, I want embedded AI micro-tools inside relevant screens—adapting a Recipe for my KitchenProfile dietary restrictions or leftover ingredients, estimating missing NutritionProfile data, and proposing a weekly MealPlan from my library—without a cluttered chat sidebar, so that AI solves real kitchen friction while preserving Mise's magazine aesthetic.
26. As a privacy-conscious or power user, I want to configure my own compatible AiProvider (BYOK OpenAI-compatible endpoint or local Ollama / Apple FoundationModels) in addition to hosted Pro AI quota, so that I control cost and data locality.

### 跨设备扫码同步（DeviceSyncSession）与双通道协同

27. As a multi-device user who already configured my KitchenProfile and Recipes on iOS, I want to open Mise on macOS and scan a QR code from my iOS device to sync my full history (KitchenProfile, Recipes, Collections, MealPlan, ShoppingList, CookLogs, and MediaAssets) over the local network, just like WeChat history sync, so that I am ready on Mac in seconds without configuring cloud accounts.
28. As a user with two devices on the same local Wi-Fi, I want the QR pairing code to expire quickly and establish a one-time end-to-end encrypted DeviceSyncSession with clear transfer progress, so that my private recipes and photos never travel in plaintext.
29. As a user who uses both iCloud sync and occasional LAN QR sync, I want both channels to share the same field-level HLC-LWW convergence and content-addressed MediaAsset deduplication, so that mixing them never creates duplicate recipes or loses edits.
30. As a user on a restricted Wi-Fi network where direct LAN discovery fails, I want Mise to show a clear diagnostic hint and offer a one-tap fallback to export/AirDrop a `.mise` RecipeBundle, so that I am never stuck.

### 免费版原生信息流广告、Mise Pro 权益与厨房体验铁律

31. As a free-tier user, I want permanent access to my local Recipe library, serving scaling, immersive CookSession and timers, `.mise`/Markdown import/export, basic MealPlan and ShoppingList, and LAN QR sync, so that Mise is genuinely useful before I ever pay.
32. As a free-tier user, I want ads to appear only as sparse, taste-matched native in-feed cards blended into the Recipe grid and lightweight native entries in CookLog/list views—clearly labeled "Sponsored / 推广" like X/Twitter—so that the visual rhythm remains calm and never deceives me into tapping an ingredient.
33. As a cooking user with messy hands, I want CookSession (immersive cooking mode) and cold app launch splash to be 100% ad-free with zero popup or full-screen interstitial ads anywhere in the app, so that cooking safety and focus are never compromised.
34. As a Mise Pro subscriber or lifetime buyer (with Apple Family Sharing support), I want zero ads across the entire app plus unlocked AI micro-tools, smart weekly planning, nutrition estimation, advanced shopping aisle memory, and custom themes, so that upgrading delivers clear everyday value.
35. As an iOS kitchen user, I want Mise to keep the screen awake during active CookSessions, fire reliable background local notifications when CookingTimers finish, and open the native photo picker for dish photos, so that the phone works seamlessly beside the stove.

## Implementation Decisions

### 1. 领域模型扩展（`mise-core`，遵循 ADR-0006、0008、0009）

- 新增 `KitchenProfile` 领域实体：包含 `role`（`FamilyPlanner` / `SoloCook` / `GeekBuilder`）、`household_size`（正整数）、`dietary_tags`（口味与忌口列表）、`appliances`（常用厨具列表）、`onboarding_completed` 与 `developer_mode_enabled` 布尔标记，纳入字段级 HLC-LWW 同步元数据。
- 新增 `MealPlanEntry`（周计划条目）实体：包含稳定 ID、日期（ISO `YYYY-MM-DD`）、餐次槽位（`Breakfast` / `Lunch` / `Dinner`）、关联 `RecipeId`、目标份量（可覆盖 `KitchenProfile.household_size`）、排序分数索引与可选备注。
- 新增 `ShoppingListItem` 与 `PantryStaple` 领域模型：
  - `ShoppingListItem` 支持来源归集（自动派生自 `MealPlan` 的合并组或用户手动增补项）、标准食材名、主量纲汇总列表（同量纲可换算单位自动累加，如 `g`/`kg`、`ml`/`L`；异量纲与非数值备注分别保留为并列条目并附带来源 `RecipeId` + 标题）、超市动线分类（`Produce` / `MeatSeafoodEggs` / `PantrySeasonings` / `ChilledFrozen` / `Other`）、已购勾选态与「常备已有」跳过态。
  - `PantryStaple` 记录用户标记为常备已有的标准食材名，后续生成新采购清单时自动标灰/折叠提示（允许用户单次恢复购买）。
- 新增 `RecipeInboxItem` 与 `AiProvider` 抽象契约：
  - `RecipeInboxItem` 表达待解析的外部输入（`Text` / `Url` / `OcrText`）与状态机（`Pending` → `Parsed(RecipeDraftId)` | `Failed(reason)`）。
  - `AiProvider` trait 位于 `mise-core` / `mise-kernel` 边界，暴露结构化能力方法（从非结构化文本抽取 Schema.org `Recipe`、按 `KitchenProfile`/余料改写 `Recipe`、估算 `NutritionProfile`、从库内菜谱提议周计划），所有返回值均先经 JSON Schema 校验并封装为 `RecipeDraft` 或只读提案，绝不绕过审批直接写库。
- 新增 `EntitlementTier`（`Free` / `Pro`）与 `NativeAdPlacement`（`RecipeFeed` / `CookLogTimeline` / `ShoppingListFooter` / `AiQuotaExhausted`）领域枚举，从类型系统层面**不提供** `CookSession` 或 `LaunchSplash` 广告位变体，编译期与运行期双重守卫广告铁律。

### 2. 本地持久化与双通道同步（`mise-store`，遵循 ADR-0001、0004、0005、0009）

- 执行无损 SQLite Schema 增量迁移（v2 → v3）：新增 `kitchen_profile`、`meal_plan_entries`、`shopping_list_items`、`pantry_staples` 与 `recipe_inbox_items` 表，全部遵循本地 `SAVEPOINT` 原子写与字段级 HLC-LWW 变更记录（同步 outbox 先推后清）。
- 在现有 `SyncTransport` 体系下新增局域网扫码同步实现（`DeviceSyncSession`）：
  - 发送端在局域网启动临时加密监听端点，生成包含局域网地址、端口、协议版本、一次性对称会话密钥（或配对公钥指纹）及短时效过期时间戳的二维码载荷。
  - 接收端扫码校验有效期与指纹后建立端到端加密通道，按 HLC 水位交换结构化增量变更集（涵盖 `KitchenProfile`、菜谱、合集、`MealPlan`、`ShoppingList`、`CookLog`），再基于 SHA-256 哈希差集增量传输缺失的 `MediaAsset`。
  - 传输完成后两端写回统一 HLC 水位，与 CloudKit Private DB 同步通道无缝共存；局域网握手失败时返回结构化诊断错误并引导降级为 `.mise` 包互传。

### 3. 语义内核与统一动作契约（`mise-kernel`，遵循 ADR-0003、0007、0008）

- 扩展 `MiseKernelApp` 状态机与 JSON Schema Draft 2020-12 类型化 `Action`：
  - 画像类：`mise.save_kitchen_profile`、`mise.skip_onboarding`、`mise.toggle_developer_mode`
  - 周计划类：`mise.add_meal_plan_entry`、`mise.move_meal_plan_entry`、`mise.update_meal_plan_servings`、`mise.remove_meal_plan_entry`、`mise.start_cook_session_from_meal_plan`
  - 采购清单类：`mise.generate_shopping_list`、`mise.toggle_shopping_item`、`mise.add_manual_shopping_item`、`mise.mark_pantry_staple`、`mise.export_shopping_list`
  - 收件箱与 AI 微工具类：`mise.submit_inbox_item`、`mise.adapt_recipe_with_ai`、`mise.estimate_nutrition_with_ai`、`mise.propose_weekly_meal_plan`（写操作统一生成 `RecipeDraft` 或待审提案）
  - 扫码协同类：`mise.start_qr_sync_host`、`mise.join_qr_sync_session`、`mise.cancel_qr_sync_session`
- `SemanticTree` 完整暴露上述状态与可执行动作，确保人类 UI、测试桩、插件与外部 MCP 客户端共享唯一行为真源。

### 4. 纯原生 UI、类 X/Twitter 原生广告位与苹果双端收口（`mise-app`、`apps/desktop`、`apps/mobile/ios`）

- **渐进式首页与首次引导**：首次启动未完成 `KitchenProfile` 时展示 ≤3 步温暖杂志风引导流；完成后按角色动态决定默认落地页签（C1 聚焦「本周计划 + 采购」，A 聚焦「私房库」，B 额外露出开发者/MCP/插件快捷入口）。
- **原生信息流广告位（零 WebView）**：在免费版下，通过 `PlatformCapabilities` / 受控原生组件在「菜谱库卡片流」与「`CookLog` 时间线 / 采购清单底部」按低频固定间隔稀疏穿插原生推广卡片，视觉排版与周边卡片一致且带有清晰「推广 / Sponsored」标识与一键去广告升级入口；进入 `CookSession` 或升级 `Pro` 后立即从渲染树彻底移除。
- **苹果双端原生能力收口**：将 iOS 侧已有及新增能力（`PHPicker`、防锁屏常亮、后台计时本地通知、Apple Reminders 导出、Share Sheet 接收、Vision 本地 OCR、StoreKit 2 订阅/买断含 Apple Family Sharing、CloudKit 实测与局域网扫码摄像头读取）统一经 `PlatformCapabilities` 桥接，并将通用原生能力回馈至 `ironside` 框架层。

## Testing Decisions

### 好测试的标准

- **只测外部可观测行为，不测内部实现细节**：通过高层接缝驱动完整业务场景，断言领域状态、持久化落盘结果、同步收敛状态、`SemanticTree` 输出与无头视觉回归结果，允许内部重构而不破坏测试。
- **100% 离线确定性运行**：不依赖真实公网大模型、真实广告网络、真实 Apple CloudKit 服务器或真实双机局域网，全部通过接缝注入确定性替身（Mock `AiProvider`、本地回环/内存 `SyncTransport`、模拟 `PlatformCapabilities`）。

### 被测模块与四大接缝

1. **`MiseKernelApp`（最高层主业务接缝，复用已有）**：
   - 测试 `KitchenProfile` 首次引导/跳过/更新及按角色切换默认视图与开发者模式披露；
   - 测试 `MealPlan` 增删移改份量与一键拉起带份量 `CookSession`；
   - 测试 `ShoppingList` 跨多道中餐菜谱的安全合并（同量纲累加、异量纲+“少许”归组并列且保留来源、超市动线分组、常备已有记忆与导出格式化）；
   - 测试 `RecipeInbox` 对标准 JSON-LD 零 AI 成本直取、非标准文本经 Mock `AiProvider` 生成 `RecipeDraft` 及 `Approval` 守卫拦截。
2. **`SyncTransport` + 双 `MiseStore`（同步与存储接缝，复用已有）**：
   - 测试 SQLite v2 → v3 无损迁移（既有 V1/V2 菜谱、合集、日志完整保留）；
   - 测试双独立 `MiseStore` 通过本地回环 `DeviceSyncSession` 完成扫码载荷校验、过期拒绝、加密同步全量/增量（含 `KitchenProfile`、`MealPlan`、`ShoppingList` 与去重 `MediaAsset`），以及与模拟 CloudKit 增量通道混用后的 HLC-LWW 零冲突收敛。
3. **`AiProvider`（最小新增外部 AI 接缝）**：
   - 测试正常结构化抽取、非法 JSON/缺失字段降级报错、免费额度耗尽返回升级提示、以及按 `KitchenProfile` 忌口生成改写 `RecipeDraft`。
4. **`PlatformCapabilities` + `mise-app` 无头视觉回归（表现层与商业化接缝，复用已有）**：
   - 测试免费版在菜谱流/`CookLog` 中正确渲染带「推广」标识的原生广告桩；
   - 强制断言在 **`CookSession` 沉浸做菜态与冷启动开屏** 任何情况下均无广告节点，且切换 `EntitlementTier::Pro` 后全应用广告节点为零；
   - 运行 `mdsg check` 验证 Light / Warm Charcoal Dark 双主题在桌面与移动端断点下的 2x Retina 视觉回归。

### 仓库内测试先例

- `mise-kernel` 现有集成测试：通过向 `MiseKernelApp` 派发类型化 `Action` 并断言 `SemanticTree` 与 `MiseStore` 状态（如 `CookSession`、`RecipeDraft` 审批与幂等导入测试）。
- `mise-store` 现有同步测试：双 `MiseStore` + 内存传输模拟 HLC-LWW 离线并发编辑与收敛。
- `mise-app` 现有无头状态与 `mdsg` 2x Retina 截图审计测试。

## Out of Scope

以下事项明确不纳入本 1.0 规格范围，已统一登记在 [product-strategy-and-roadmap.md](file:///Users/cyrus/codes/hubs/mise/docs/specs/product-strategy-and-roadmap.md) 第 9 节《后续阶段延后路线图》中：

- **V1.5**：跨 Apple ID 实时多人家庭协作（`Household` + CloudKit `CKShare`）；短视频/长视频语音转写提取菜谱。
- **V2.0**：Windows / Linux / Android / HarmonyOS 其余四端移植适配；去中心化 `.mise` 菜谱包索引/轻量集市；高阶厨房免提交互（语音翻页、隔空手势、iOS Live Activity 与 Apple Watch 联动）。
- **待评估**：C2 专业健身/控糖宏量追踪（未来优先考虑以官方 `MisePlugin` 槽位验证）。
- **永久不做**：重度冰箱库存账本（手动盘点克重与保质期）；重运营的中心化 UGC 社区广场与评论后端；针对第三方内容 App 的逆向爬虫。

## Further Notes

- 严格遵守仓库文件组织红线：所有新增与修改的生产 `.rs` 源文件严禁超过 500 行、零 `A/A.rs` 模块套娃、零 `#[path = "..."]`、子目录单元测试统一归位 `tests.rs`。
- 在面向 C1/A 用户的 UI 文案与视觉设计中，保持温暖编辑杂志风与自然语言表达，绝不泄漏内部协议术语（MCP、JSON-LD、HLC-LWW、WASM）。
- App Store 商业上架前需同步核对仓库许可证（当前为 `MITNC-1.1`）与商业发行版之间的权属声明边界。
