# 0011: 业务层独立国际化架构（`mise-i18n` + Fluent）

## 状态

已采纳 - 2026-12-28。本 ADR 延续 ADR-0001（Local-First SQLite 单一真源）、ADR-0006（权威契约与预置菜谱包）及 ADR-0010（无头共享运行时总控与分壳架构），确立 Mise 国际化（i18n）的业务层归属、技术栈、依赖方向与领域边界。

## 背景

Mise 面向 macOS / iOS 及后续多端用户，1.0 需要支持简体中文（`zh-CN`）与英文（`en-US`）双语，并保留向更多语言及 RTL 布局演进的能力。当前硬编码文案中英混杂地分布在 `crates/features`、`crates/ui`、`crates/store`（`StarterPack`）、`crates/core`（购物动线与广告文案）、`apps/desktop`、`apps/mobile/shell` 以及 `platforms/apple/MiseAppleKit`。

与此同时，底层 UI 框架 Ironside 已在 `ironside-core::i18n` 中内置了一套手写的 `I18nBundle` / `LocaleFormatter`，而 [rust-i18n-architecture-notes.md](../rust-i18n-architecture-notes.md) 中讨论过将 i18n 拆分为 5 个框架级 crate（含 Fluent + ICU4X + Proc Macro + 插件注册表）的通用方案。团队需要在「框架内置 vs 业务自主」、「全量重型栈 vs 渐进务实栈」、「语言偏好是否随 `KitchenProfile` 同步」之间做出明确取舍。

## 决策

1. **多语言国际化完全由业务层掌控，不耦合 `ironside-core::i18n`**：
   - Mise **不使用** `ironside-core` 内置的 `I18nBundle`、`LocaleId` 或 `LocaleFormatter`，翻译引擎、语言协商与格式化全部由 Mise 业务层自主决策与演进。
   - Mise 仅复用 Ironside 布局与渲染层的纯几何方向原语（`LayoutDirection`、`TextDirection` 与逻辑边距 `start`/`end`）；对于 `ironside-widget` 内置的默认文本（如日期/选择器标签），由 Mise 业务层显式传入本地化字符串覆盖。
2. **新增单一独立基础 Crate `crates/i18n`（`mise-i18n`），`mise-core` 与 `mise-kernel` 零翻译依赖**：
   - `mise-i18n` 定位为纯翻译基础设施层，**零依赖 `mise-core`、`ironside-*` 与任何 UI crate**。
   - 底层采用 **Project Fluent**（`fluent-bundle` + `unic-langid` + `fluent-langneg`）管理 `.ftl` 资源，编译期嵌入二进制，并用构建/测试期完整性校验替代独立的 Proc Macro crate。
   - 1.0 暂不引入重型 ICU4X 全量数据包；日期、数字与时长采用轻量本地化格式化，后续需要复杂历法或多币种时再按需挂接 ICU4X。
   - `mise-core` 与 `mise-kernel` 不引入 `mise-i18n`（原 `mise-core` 中的 `AisleCategory::label_zh()`、购物清单纯文本格式化等展示文案迁至 `mise-i18n` / `mise-features`）；`mise-store`、`mise-ui`、`mise-features`、`apps/desktop`、`apps/mobile/shell` 按需消费 `mise-i18n`。
3. **1.0 目标语言与分层覆盖边界**：
   - 1.0 以 `zh-CN` + `en-US` 双语起步，按 BCP-47 预留多语言与 RTL 扩展。
   - **用户可见层全面多语言**：`mise-features`、`mise-ui`、`mise-desktop`、`mise-mobile-shell`、`MiseAppleKit`（系统级 AppIntents 短语与权限描述走 Apple 原生 `.xcstrings`，Rust 侧调度通知文案由 `mise-i18n` 格式化后传入）以及领域内建数据（`StarterPack`、`ShoppingList` 超市动线与缺省备注、`KitchenProfile` 选项标签）。
   - **机器与开发者契约保持规范英文**：`mise-kernel`（`SemanticTree` / `Action` 契约名与内部描述）、`mise-cli` 与 MCP 工具定义保持稳定英文。
   - **`MisePlugin` 保持轻量**：1.0 允许插件按当前语言选择展示文案，不引入带命名空间隔离和动态卸载的重型插件 i18n Registry。
4. **语言偏好为设备级本地设置，不写入 `KitchenProfile`、不跨设备同步**：
   - 语言选择优先级为：`app_meta["device_locale"]` 本机手动覆盖 → `PlatformCapabilities::preferred_locales()` 操作系统首选语言协商 → 最终兜底 `en-US`。
   - `app_meta` 仅存储设备本地元数据，不参与 HLC-LWW 跨设备同步，避免同一家庭或同一用户多台设备之间互相覆盖语言环境，同时确保冷启动尚未建立 `KitchenProfile` 时的首次引导页即可按正确语言渲染。
5. **运行期显式上下文注入，无全局单例**：
   - 不使用 `thread_local!` 或全局静态单例；由 `MiseAppState` 像持有 `ThemeAppearance` 一样持有当前 `I18nContext`（含当前 `Locale`、`LayoutDirection` 与预解析 `FluentBundle`），切换语言时原子替换、写回 `app_meta["device_locale"]` 并触发无重启 UI 重绘。
   - 视图与 `mise-ui` 组件显式接收 `&I18nContext`（或本地化文案），天然支持 `tools/visual-audit` 在单进程内稳定输出多语言视觉审计截图。
6. **菜谱领域不变量（单位制解耦与 `StarterPack` 播种语义）**：
   - **显示语言与计量单位制解耦**：切换语言仅本地化单位展示文案、超市动线标签与缺省备注（如“适量”/“to taste”），不在切换语言时自动换算公英制（`g`/`ml` 与 `oz`/`cup`）。
   - **`StarterPack` 播种语义**：首次启动按当前协商语言播种对应的双语原创 `.mise` v2 `StarterPack`；一旦落盘即视为用户自有菜谱，后续切换语言不覆盖已落盘菜谱，仅在用户主动“重新导入预置菜谱”时按当前语言经 `RecipeDraft` 审阅。

## 备选方案与取舍

- **直接复用 `ironside-core::i18n`**：被否决。Ironside 内置实现为手写 `BTreeMap` + 简单 `{name}` 插值，缺少 Fluent 的语义选择器、属性与标准 `.ftl` 生态，且会让业务层多语言演进受制于底层 UI 框架发布节奏。
- **一次性落地 5-crate（Fluent + ICU4X + Proc Macro + Platform + Plugin Registry）**：被否决。对 Mise 1.0 过度设计，显著增加编译时间、离线依赖锁定成本与移动端二进制体积；单 crate `mise-i18n` 已留好内部边界，未来需要 ICU4X 或插件注册表时可平滑扩展。
- **将语言偏好存入 `KitchenProfile` 并跨设备同步**：被否决。同一家庭不同成员的设备或同一用户的 Mac/iPhone 常有不同语言习惯，且首次引导页早于 `KitchenProfile` 创建。
- **全局 `ArcSwap` + `t!()` 宏**：被否决。虽可减少参数传递，但破坏显式数据流，且不利于并发测试与 `tools/visual-audit` 同进程双语渲染对比。

## 后果

- `mise-core` 与 `mise-kernel` 继续保持零翻译/零 Fluent 依赖，CLI 与 MCP 协议输出稳定不受界面语言影响。
- `Cargo.lock` 需引入最小 Fluent 依赖集（`fluent-bundle`、`unic-langid`、`fluent-langneg` 及直接声明 `sys-locale`），之后继续维持 `--offline` 质量门禁。
- 后续扩展第三语言（如 `zh-TW`、`ja-JP`）或 RTL 语言（如 `ar-SA`）时，只需新增 `.ftl` 资源并通过 `I18nContext` 驱动 Ironside `LayoutDirection`，无需改动业务核心或存储层。
