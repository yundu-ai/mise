# Rust i18n 国际化架构设计与公共库选型

> 本文整理本次对话中关于 Rust 国际化（i18n）公共库、技术选型、架构分层、Crate 拆分及扩展能力的讨论。
>
> **核心建议：** 采用 Fluent 作为消息翻译引擎，ICU4X 作为国际化格式化基础，BCP 47 作为 Locale 标识规范；将核心 i18n 能力设计为独立、可复用的 Rust 子系统，并通过可选适配层集成响应式 UI 和各个平台。

---

## 1. 设计目标

i18n 不应只是简单的字符串替换或 `t!("hello")` 宏，而应是一套完整的 Internationalization & Localization 基础设施。

建议覆盖以下能力：

1. 多语言文本管理与翻译。
2. 运行时语言切换。
3. 操作系统语言自动检测。
4. 语言优先级、协商与 Fallback。
5. 复数规则（Pluralization）。
6. 日期、时间、数字、货币格式化。
7. RTL（从右向左）语言支持。
8. 动态参数插值。
9. 编译期或构建期翻译检查。
10. 多平台资源加载与打包。
11. 插件翻译资源注册与隔离。
12. 翻译资源热更新和覆盖率检查。

设计原则：

- 不重复实现成熟的翻译语法和 Unicode 国际化规则。
- 核心层不绑定具体 UI 框架。
- 平台 API 通过 Provider / Adapter 隔离。
- 响应式能力作为可选集成，而非核心强制依赖。
- 支持嵌入式资源、外部文件和插件资源。
- 允许在 Rust CLI、桌面应用、移动应用及其他 Rust 项目中独立使用。

## 2. Rust i18n 公共库选型

### 2.1 翻译与资源管理

| 库 / 项目 | 主要用途 | 特点 | 适用场景 |
|---|---|---|---|
| [Project Fluent](https://projectfluent.org/) | 消息翻译系统 | 支持变量、复数、选择器、消息引用和属性 | 复杂、多语言应用 |
| [fluent-bundle](https://docs.rs/fluent-bundle/latest/fluent_bundle/) | Fluent 运行时 | 消息解析、资源绑定和格式化 | 自建 i18n 引擎 |
| [fluent-syntax](https://docs.rs/fluent-syntax/latest/fluent_syntax/) | Fluent 语法 | 解析和处理 FTL 资源 | 校验工具、构建工具 |
| [fluent-langneg](https://docs.rs/fluent-langneg/latest/fluent_langneg/) | 语言协商 | 根据用户偏好匹配可用语言 | Locale Negotiation |
| [rust-i18n](https://crates.io/crates/rust-i18n) | Rust i18n 方案 | 宏驱动，常见用法简洁 | 小型应用、快速集成 |
| [i18n-embed](https://crates.io/crates/i18n-embed) | 翻译资源嵌入 | 关注资源嵌入与加载 | 桌面应用、嵌入式资源 |
| [GNU Gettext](https://www.gnu.org/software/gettext/) | 传统本地化工作流 | PO / MO 文件及成熟翻译工具链 | 传统软件、已有 Gettext 流程 |

**建议：** 对需要长期维护、复杂复数规则、插件翻译和多平台支持的基础设施，优先评估 Fluent。`rust-i18n` 更适合希望快速获得宏式翻译体验的应用，不一定适合作为复杂框架的唯一底层抽象。

### 2.2 国际化底层基础库

| Crate / 项目 | 主要用途 |
|---|---|
| [unic-langid](https://docs.rs/unic-langid/latest/unic_langid/) | BCP 47 语言标识符处理 |
| [ICU4X](https://icu4x.unicode.org/) | 日期、数字、货币、复数、排序等国际化能力 |
| [rust-embed](https://docs.rs/rust-embed/latest/rust_embed/) | 编译期资源嵌入 |
| `sys-locale` | 获取系统 Locale（需核对当前平台支持情况） |
| `arc-swap` | 可选的共享状态原子替换工具，适用于特定运行时设计 |

ICU4X 是 Unicode ICU 项目的 Rust 实现，适合作为国际化格式化能力的基础。它不是翻译文件管理器，应该与 Fluent 分工合作。

## 3. 推荐技术组合

| 层次 | 推荐方案 | 职责 |
|---|---|---|
| 翻译消息 | Fluent | 翻译文本、变量、复数、选择器 |
| Locale 标识 | BCP 47 / `unic-langid` | 语言与地区标识 |
| 语言协商 | `fluent-langneg` 或自建适配层 | 用户语言偏好与可用语言匹配 |
| 格式化 | ICU4X | 数字、日期、时间、货币、排序等 |
| 资源嵌入 | `rust-embed` 或自建 Resource Provider | 编译期资源打包 |
| 系统语言检测 | 平台 Provider | 获取系统语言偏好 |
| 响应式集成 | 可选 Reactive Adapter | Locale 变化通知 UI |
| 编译期检查 | 自定义 Proc Macro / Build Tool | 翻译键和资源校验 |

技术选型应保持可替换：核心 API 不应直接暴露 Fluent 或 ICU4X 的内部类型，具体引擎通过 Adapter 实现。

---

## 4. 总体架构

建议划分为六个层次：

```text
Application / UI Components
    |
    | t!("welcome"), locale(), format_date()
    v
I18n Facade / Public API
    |
    +-- Message Engine
    |      Fluent / Gettext Adapter
    |
    +-- Locale Engine
    |      BCP 47 / Negotiation / Fallback
    |
    +-- Formatting Engine
    |      ICU4X Adapter
    |
    +-- Resource Loader
    |      Embedded / Filesystem / Plugin
    |
    +-- Reactive Adapter (optional)
    |
    v
Platform Integration
    Windows / macOS / Linux / Android / iOS / HarmonyOS / Terminal
```

### 4.1 Locale Engine

负责语言标识、语言检测、语言协商和回退。

建议核心类型和能力：

- `Locale`：标准化的语言标识。
- `LocaleDetector`：系统语言检测接口。
- `LocaleNegotiator`：将用户偏好与应用支持语言进行匹配。
- `LocaleFallback`：回退链策略。
- `LocalePreferences`：用户语言偏好。
- `LocaleProvider`：向应用提供当前 Locale。

建议使用 BCP 47 标签，例如：

| Locale | 含义 |
|---|---|
| `en-US` | 美国英语 |
| `en-GB` | 英国英语 |
| `zh-CN` | 简体中文 |
| `zh-TW` | 繁体中文 |
| `ja-JP` | 日语 |
| `ko-KR` | 韩语 |
| `fr-FR` | 法语 |
| `ar-SA` | 阿拉伯语 |

建议的语言选择优先级：

```text
用户手动设置
    ↓
应用配置语言
    ↓
操作系统首选语言
    ↓
应用默认语言
    ↓
最终 Fallback（例如 en-US）
```

需要区分两个概念：

- **系统语言检测**：操作系统报告了哪些语言偏好。
- **语言协商**：应用根据自身支持的语言列表，选择最合适的语言。

操作系统可能提供多个首选语言，不能只读取一个语言标签就结束处理。

### 4.2 Message Engine

负责翻译消息的解析、查找、参数插值和格式化。

推荐 Fluent 的 `.ftl` 资源格式。

`locales/zh-CN/app.ftl`：

```ftl
app-name = Ferrum

welcome = 欢迎使用 { $name }

file-count =
    { $count ->
        [one] 一个文件
       *[other] { $count } 个文件
    }

save-success = 保存成功

delete-confirm = 确定要删除 { $name } 吗？
```

`locales/en-US/app.ftl`：

```ftl
app-name = Ferrum

welcome = Welcome, { $name }

file-count =
    { $count ->
        [one] One file
       *[other] { $count } files
    }

save-success = Saved successfully

delete-confirm = Are you sure you want to delete { $name }?
```

概念上的 Rust 调用方式：

```rust
let message = i18n.translate(
    "welcome",
    args! {
        "name" => "Ferrum"
    },
);
```

以上是 API 设计示例，不代表某个现成 Crate 原样提供该接口。

Fluent 的主要价值：

- 复数和选择器。
- 变量插值。
- 消息引用。
- 消息属性。
- 本地化格式化函数。
- 能表达不同语言中复杂的语法差异。

### 4.3 Formatting Engine

日期、时间、数字、货币等不应该通过拼接字符串自行实现，建议由 ICU4X 提供底层能力。

建议提供统一接口：

```rust
format_number(1_234_567.89, "de-DE");
format_currency(1_234.5, "USD", "en-US");
format_date(datetime, "zh-CN");
```

以上为概念示例，实际 API 应根据选定的 ICU4X 版本和数据提供方式设计。

建议覆盖：

| 功能 | 说明 |
|---|---|
| Number | 数字格式化 |
| Decimal | 小数格式化 |
| Percent | 百分比 |
| Currency | 货币 |
| Date | 日期 |
| Time | 时间 |
| DateTime | 日期时间 |
| RelativeTime | 相对时间 |
| Plural | 复数规则 |
| Calendar | 日历系统 |
| Collation | 本地化排序 |
| Measurement | 度量单位 |

注意 Fluent 和 ICU4X 的职责不同：

- Fluent 负责消息表达和翻译文本。
- ICU4X 负责复杂的国际化数据与格式化规则。
- 两者可以通过格式化函数或适配层集成。

### 4.4 Resource Loader

建议支持三种资源来源：

| 资源来源 | 使用场景 |
|---|---|
| Embedded | 生产环境编译时嵌入二进制 |
| Filesystem | 开发环境、外部语言包 |
| Plugin | 插件贡献自己的翻译资源 |

推荐资源目录：

```text
resources/
└── locales/
    ├── en-US/
    │   ├── core.ftl
    │   ├── widgets.ftl
    │   └── app.ftl
    ├── zh-CN/
    │   ├── core.ftl
    │   ├── widgets.ftl
    │   └── app.ftl
    └── ja-JP/
        ├── core.ftl
        ├── widgets.ftl
        └── app.ftl
```

建议开发环境允许从文件系统动态加载，以便修改翻译后快速验证；生产环境可选择嵌入资源，减少部署复杂度。

资源加载接口应允许未来替换存储来源，而不影响消息翻译 API。

### 4.5 Reactive Locale

如果集成到 UI 框架，语言切换应能通知订阅者，而不只是修改全局字符串。

概念示例：

```rust
let locale = i18n.locale();

i18n.set_locale("zh-CN");

let text = i18n.t("welcome");
```

建议要求：

- Locale 变化可订阅。
- UI 组件能够自动刷新。
- 多窗口可以使用不同 Locale。
- 支持局部语言上下文。
- 后台线程可安全访问翻译引擎。
- 语言切换不要求重启应用。

避免仅依赖单一的 `thread_local!` 保存当前语言。多窗口、多线程和异步任务可能导致上下文不一致。

核心 `ironside-i18n` 不应强制依赖 `ironside-reactivity`，应通过可选 Feature 或独立 Adapter 集成。

### 4.6 Platform Integration

系统语言检测通过平台适配层实现，避免核心引擎直接依赖操作系统 API。

| 平台 | 可能的语言来源 |
|---|---|
| Windows | Windows Globalization API |
| macOS | Foundation / Locale |
| Linux | Locale 环境变量及桌面环境 |
| Android | Configuration / LocaleList |
| iOS | Foundation / 系统语言偏好 |
| HarmonyOS | 对应系统语言 API |
| Terminal | 环境变量、用户配置 |

具体 API 和可用能力需要按各平台当前 SDK 验证。平台 Provider 应只负责检测和转换，不承担翻译引擎职责。

---

## 5. Monorepo Crate 拆分建议

建议将 i18n 作为独立子系统，初步拆分如下：

```text
crates/
├── ironside-i18n/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── locale.rs
│       ├── context.rs
│       ├── engine.rs
│       ├── message.rs
│       ├── fallback.rs
│       ├── negotiation.rs
│       ├── resource.rs
│       ├── formatting.rs
│       └── reactive.rs
│
├── ironside-i18n-fluent/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── bundle.rs
│       ├── parser.rs
│       └── resolver.rs
│
├── ironside-i18n-icu/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── number.rs
│       ├── date.rs
│       ├── currency.rs
│       └── plural.rs
│
├── ironside-i18n-macros/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
│
└── ironside-i18n-platform/
    ├── Cargo.toml
    └── src/
        ├── lib.rs
        ├── windows.rs
        ├── macos.rs
        ├── linux.rs
        ├── android.rs
        ├── ios.rs
        ├── harmonyos.rs
        └── terminal.rs
```

### 5.1 Crate 职责

| Crate | 职责 |
|---|---|
| `ironside-i18n` | 核心抽象、Locale、Context、Fallback、资源接口 |
| `ironside-i18n-fluent` | Fluent 翻译引擎适配 |
| `ironside-i18n-icu` | ICU4X 格式化适配 |
| `ironside-i18n-macros` | 编译期宏、翻译键检查 |
| `ironside-i18n-platform` | 操作系统语言检测 |

拆分不是必须一次性全部实现。可以先完成核心抽象和 Fluent Adapter，后续再引入 ICU、宏和平台适配。

### 5.2 Feature 设计示例

```toml
[features]
default = ["fluent"]

fluent = ["dep:ironside-i18n-fluent"]
icu = ["dep:ironside-i18n-icu"]
reactive = ["dep:ironside-reactivity"]
macros = ["dep:ironside-i18n-macros"]
platform = ["dep:ironside-i18n-platform"]
```

这是初步示例，实际依赖声明、Feature 传递和可选依赖关系需要按 workspace 的 Cargo 配置调整。

核心原则：

- `ironside-i18n` 不强制依赖 Fluent。
- `ironside-i18n` 不强制依赖 ICU4X。
- `ironside-i18n` 不强制依赖 `ironside-reactivity`。
- 各 Adapter 依赖核心抽象，不反向污染核心。
- 使用者只启用需要的能力。

---

## 6. 插件系统与翻译资源

如果框架有插件系统，插件应能携带自己的翻译资源，并在注册时加入 I18n Registry。

示例：

```text
plugins/
└── charts-plugin/
    └── locales/
        ├── en-US.ftl
        ├── zh-CN.ftl
        └── ja-JP.ftl
```

建议提供以下能力：

1. 插件注册时注册翻译资源。
2. 插件卸载时移除其资源。
3. 插件可以声明支持的 Locale。
4. 插件缺失某语言时遵循统一 Fallback。
5. 插件之间不能覆盖其他插件或核心翻译键。
6. 支持插件翻译资源校验和版本兼容检查。

建议使用 Namespace：

```text
ironside.core.save
ironside.widgets.button.confirm
plugin.charts.axis.title
plugin.editor.toolbar.undo
```

还应考虑资源所有权和冲突处理：Registry 应记录翻译资源所属模块或插件，避免卸载一个插件时误删其他模块的资源。

---

## 7. 建议纳入的高级能力与优先级

| 能力 | 优先级 | 说明 |
|---|---|---|
| Translation Validation | P0 | 检查缺失翻译、无效语法 |
| Fallback Chain | P0 | 多级语言回退 |
| Typed Translation Keys | P0 | 编译期或构建期检查翻译键 |
| Dynamic Locale Switching | P0 | 动态语言切换 |
| Pluralization | P0 | 复数规则 |
| ICU Formatting | P0 | 数字、日期、货币格式化 |
| RTL Support | P1 | 阿拉伯语、希伯来语布局支持 |
| Locale-aware Sorting | P1 | 本地化排序 |
| Translation Hot Reload | P1 | 开发环境热更新 |
| Plugin Localization | P1 | 插件贡献翻译资源 |
| Translation Extraction | P1 | 自动提取待翻译内容 |
| Translation Coverage | P1 | 翻译覆盖率统计 |
| Pseudo Localization | P2 | 伪本地化测试 |
| Translation Versioning | P2 | 翻译资源版本管理 |

RTL 不只是文本方向设置。UI 框架还需要考虑布局方向、图标方向、文本对齐、滚动行为以及逻辑方向属性（start/end）等问题。

---

## 8. 最终技术选型结论

推荐组合：

```text
Message Engine       -> Fluent
Locale Identifier    -> BCP 47 / unic-langid
Locale Negotiation   -> fluent-langneg / Adapter
Formatting Engine    -> ICU4X
Resource Embedding   -> rust-embed / Resource Provider
System Locale        -> Platform Provider
Reactive Integration -> Optional Reactive Adapter
Compile-time Checks  -> Proc Macro / Build Tool
```

核心架构建议：

1. **翻译引擎不重复造轮子：** 优先使用 Fluent。
2. **国际化格式化不重复造轮子：** 使用 ICU4X。
3. **核心不绑定 UI：** i18n 应可被 Rust CLI、后端和其他应用独立使用。
4. **响应式集成可选：** 通过 Adapter 或 Feature 集成。
5. **平台检测隔离：** 系统语言由 Platform Provider 提供。
6. **插件资源有命名空间：** 资源注册、卸载和冲突处理都要有明确规则。
7. **控制二进制体积：** ICU4X 使用 Feature 和合适的数据提供方式，避免无条件打包完整数据。

---

## 9. 官方资料与项目链接

### 翻译系统

- [Project Fluent](https://projectfluent.org/)
- [fluent-bundle](https://docs.rs/fluent-bundle/latest/fluent_bundle/)
- [fluent-syntax](https://docs.rs/fluent-syntax/latest/fluent_syntax/)
- [fluent-langneg](https://docs.rs/fluent-langneg/latest/fluent_langneg/)
- [rust-i18n](https://crates.io/crates/rust-i18n)
- [i18n-embed](https://crates.io/crates/i18n-embed)
- [GNU Gettext](https://www.gnu.org/software/gettext/)

### 国际化基础设施

- [ICU4X 官方文档](https://icu4x.unicode.org/)
- [ICU4X GitHub](https://github.com/unicode-org/icu4x)
- [unic-langid](https://docs.rs/unic-langid/latest/unic_langid/)
- [rust-embed](https://docs.rs/rust-embed/latest/rust_embed/)

---

## 10. 推荐实施路线

### Phase 1：核心抽象与 Fluent

- 定义 Locale、Message、TranslationContext 等核心类型。
- 定义翻译引擎和资源 Provider Trait。
- 接入 Fluent Adapter。
- 实现资源加载、消息查找和 Fallback。
- 建立基础测试与翻译资源校验。

### Phase 2：Locale 管理与运行时切换

- 实现系统语言检测 Provider。
- 实现 Locale Negotiation。
- 实现用户偏好和应用配置优先级。
- 实现运行时切换。
- 支持多窗口和局部语言上下文。

### Phase 3：ICU4X 格式化

- 接入数字、日期、时间和货币格式化。
- 评估 ICU4X 数据提供方式和二进制体积。
- 设计统一格式化 API。
- 验证不同 Locale 的格式化行为。

### Phase 4：UI 响应式与平台适配

- 实现可选 Reactive Adapter。
- 接入各目标平台的系统语言检测。
- 验证语言切换时 UI 自动更新。
- 逐步完善 RTL 布局支持。

### Phase 5：工具链与插件生态

- 实现翻译键检查和资源校验。
- 实现翻译提取与覆盖率报告。
- 实现开发环境热更新。
- 实现插件翻译资源注册、卸载和 Namespace 隔离。
- 实现伪本地化测试与资源版本管理。

---

**最终定位：** `ironside-i18n` 应成为独立、可复用、可扩展的 Rust 国际化基础设施。Fluent 和 ICU4X 是底层能力提供者，Ironside 自身负责统一抽象、资源生命周期、Locale 管理、平台适配和生态集成。
