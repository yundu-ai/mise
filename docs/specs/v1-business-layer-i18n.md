---
title: "Mise 1.0 业务层多语言国际化（i18n）与双语本地化"
status: ready-for-agent
triage: ready-for-agent
version: "1.0"
---

## Problem Statement

当前 Mise 的用户可见文案在各模块中以硬编码中文或英文混杂存在，面向 macOS 与 iOS 1.0 上架时存在以下核心体验与工程缺口：

- **非中文用户无法顺畅使用**：界面导航、首次 `KitchenProfile` 引导、`MealPlan` 周计划、`ShoppingList` 超市动线分组与导出、`RecipeInbox` 收录、`CookSession` 沉浸做菜与 `StarterPack` 预置菜谱均以中文硬编码，英文系统用户打开应用时面临语言割裂。
- **无法按设备独立选择语言**：系统未对接操作系统首选语言偏好，也无法在单台设备上切换并持久保存语言设置，难以满足多语种家庭（如不同成员使用不同语言设备）或双语用户在 Mac 与 iPhone 上使用不同语言的需求。
- **与底层 UI 框架职责容易混淆**：底层 UI 框架自带一套手写轻量 i18n 实现，但业务层需要标准翻译生态（复数规则、变量插值、语法选择器与可协作资源格式），且不能把业务的多语言演进节奏绑定在底层框架之上。
- **缺乏语言切换后的领域一致性保障**：若不做明确边界约束，切换语言可能导致已落盘的用户菜谱被意外覆盖、或将菜谱原本的公制/英制计量单位擅自换算失真。

## Solution

依据 ADR-0011，在 Mise 业务层建立独立、可演进的多语言国际化基础设施（`mise-i18n`，基于 Project Fluent），在不耦合底层框架翻译引擎的前提下，为 Mise 1.0 交付完整的简体中文（`zh-CN`）与美式英语（`en-US`）双语体验，并预留向更多 BCP-47 语言及 RTL 布局平滑扩展的能力：

- **业务层自主掌控翻译与语言协商**：新增独立基础翻译模块，使用标准 `.ftl` 资源文件与 BCP-47 语言协商，编译期嵌入资源并在测试期严格校验全语言键完整性与参数一致性；底层 UI 框架仅提供纯几何方向原语（LTR/RTL 布局与文本方向及逻辑边距），框架控件内置文本由业务层显式注入本地化文案。
- **设备级本地语言偏好与无重启即时切换**：自动读取操作系统首选语言列表并与支持语言协商（兜底 `en-US`），支持用户在单台设备上随时切换“跟随系统 / 简体中文 / English”并立即刷新全量界面，偏好仅保存在本机元数据中，不写入 `KitchenProfile`、不参与跨设备同步。
- **全用户可见链路双语覆盖**：覆盖首次 `KitchenProfile` 引导、首页与导航壳（桌面侧边栏与工具栏、iPhone 底部 4-Tab、iPad 双栏）、菜谱库与详情、`MealPlan`、`ShoppingList`（含超市动线标签、缺省备注与纯文本/提醒事项导出）、`RecipeInbox` 与 `RecipeDraft` 审阅、`CookSession` 与 `CookingTimer` 系统通知、`DeviceSyncSession` 扫码同步、免费版原生信息流推广标识、内建 `MisePlugin` 展示文案以及 Apple 原生系统文案。
- **守住领域与协议不变量**：显示语言与计量单位制彻底解耦（不因切语言换算 `g`/`ml` 与 `oz`/`cup`）；`StarterPack` 仅在首次启动时按当前协商语言播种，落盘后即归用户所有、不随语言切换被覆盖；面向机器与开发者的内核语义树、动作契约、CLI 与 MCP 工具保持稳定英文。

## User Stories

### 语言检测、偏好与即时切换

1. 作为首次打开 Mise 的中文系统用户，我希望应用自动识别操作系统语言并以简体中文呈现首次 `KitchenProfile` 引导与主界面，这样我无需手动配置即可开箱即用。
2. 作为首次打开 Mise 的英文系统用户，我希望应用自动以英文呈现首次 `KitchenProfile` 引导与主界面，这样我全程不会看到未翻译的中文文案。
3. 作为使用非中英文系统（如法语或德语）的用户，我希望应用在未命中原生支持语言时稳定回退到 `en-US`，这样界面始终可读且不会出现空白或乱码键名。
4. 作为使用繁体中文区域变体（如 `zh-Hant-TW` 或 `zh-Hans-SG`）的用户，我希望通过 BCP-47 语言协商获得最贴近的已支持语言（如中文变体优先匹配中文、英语变体如 `en-GB` 匹配 `en-US`），而不是直接生硬失败。
5. 作为双语用户，我希望在应用设置中随时切换“跟随系统 / 简体中文 / English”，并立即看到当前页面与导航栏刷新为目标语言，而无需重启应用。
6. 作为多设备用户，我希望我在 Mac 上切换为英文时，不会把妻子 iPhone 上已同步的中文界面强行改掉，因为语言偏好仅保存在当前设备本地而不随 `KitchenProfile` 跨设备同步。
7. 作为多设备用户，我希望我修改语言设置并重启应用后，本机依然记住我上次手动选择的语言，直到我切回“跟随系统”。

### 预置菜谱包（StarterPack）与菜谱内容边界

8. 作为首次启动的英文用户，我希望系统自动播种英文版原创 `StarterPack`（包含英文菜谱标题、步骤、食材与合集名），这样我一进入菜谱库就能直接体验份量缩放与 `CookSession`。
9. 作为首次启动的中文用户，我希望系统自动播种中文版原创 `StarterPack`，保持地道自然的中文菜谱表达。
10. 作为已经编辑过初始菜谱的用户，我希望在之后切换应用显示语言时，我库里已落盘的 `StarterPack` 菜谱内容保持原样不被覆盖，这样我的个人改动绝对安全。
11. 作为切换了应用语言后想体验另一语种预置菜谱的用户，我希望通过“重新导入预置菜谱”按当前语言导入，并经由 `RecipeDraft` 审阅确认，这样我可以自主决定是否采用新版本。

### 家庭备餐闭环双语体验

12. 作为使用英文界面的家庭主厨，我希望在 `KitchenProfile` 首次引导与编辑页中，所有下厨角色、口味忌口标签、常用厨具与人数提示都以自然英文展示，这样我能准确完成家庭画像配置。
13. 作为家庭主厨，我希望在 `MealPlan` 周计划中看到符合当前语言的星期、日期格式、餐次名称（早/午/晚）与份量复数表达（如 `1 serving` vs `3 servings`），这样排菜清晰直观。
14. 作为去超市采购的用户，我希望 `ShoppingList` 的超市动线分组名称（生鲜蔬果、肉禽蛋奶、粮油干货、调味酱料、其他）、缺省非数值备注（如“适量” / “to taste”）和“常备已有”状态都跟随当前界面语言展示。
15. 作为使用中文或英文界面的用户，我希望切换界面语言时，`IngredientLine` 中的原始数值和单位（如 `500 g` 或 `1 cup`）不会被擅自换算成另一套单位制，这样菜谱配比保持忠实准确。
16. 作为把买菜清单发给伴侣或导出到 Apple 提醒事项的用户，我希望导出的清单标题、分组标题与条目备注使用当前应用语言格式化，这样伴侣能直接看懂。

### 沉浸做菜、多源收录、同步与商业化

17. 作为正在 `CookSession` 专注做菜的用户，我希望步骤编号、食材核对提示、计时器控制文案以及退到后台触发的 `CookingTimer` 系统通知标题都使用当前语言展示，这样免手操作时一眼就能看懂。
18. 作为通过 `RecipeInbox` 收录外部菜谱的用户，我希望粘贴文本、网页解析、拍照 OCR 引导文案以及 `RecipeDraft` 过敏原安全警示与审阅按钮都完整支持当前语言，这样审批外部来源时不会误解风险提示。
19. 作为通过 `DeviceSyncSession` 局域网扫码同步的用户，我希望配对引导、连接状态、同步进度与错误提示均以当前语言呈现，这样跨设备迁移零障碍。
20. 作为免费版用户，我希望信息流原生广告卡片上的“推广”标识与操作提示跟随当前语言展示（中文为“推广”、英文为“Sponsored”），同时继续严格遵守 `CookSession` 与冷启动开屏永远零广告铁律。
21. 作为桌面端（macOS）与移动端（iPhone / iPad）用户，我希望窗口标题、左侧常驻导航栏、工具栏按钮、iPhone 底部 4-Tab、iPad 胶囊导航与日期/颜色选择器等内置控件全部与当前语言一致，不出现中英混杂。
22. 作为使用内置 `MisePlugin` 槽位扩展的用户，我希望插件在 `recipe_detail_footer`、`library_sidebar_tab` 与 `cook_session_overlay` 呈现的默认标题与内容能够响应当前应用语言。
23. 作为使用 Apple 生态集成的用户，我希望 Siri / `AppIntents` 短语与系统权限请求文案（如提醒事项访问说明）在 iOS 与 macOS 上遵循系统本地化规范。

### 开发者、视觉审计与质量保障

24. 作为使用 `mise-cli` 或外部 Agent 通过 MCP 协作的开发者，我希望内核 `SemanticTree`、类型化 `Action` 契约名、CLI 输出与 MCP 工具描述始终保持稳定英文，不会因为桌面/移动端界面切换语言而破坏自动化脚本或 Agent 提示词。
25. 作为维护多语言质量的工程师，我希望测试套件能在编译或单测阶段自动发现 `.ftl` 语法错误、缺键、孤儿键或占位符不匹配，避免漏翻进入主干。
26. 作为负责 UI 质量的工程师，我希望跨端视觉审计工具能在同一进程中分别以 `zh-CN` 和 `en-US` 渲染桌面与移动页面，及时发现英文长文案截断或硬编码中文残留。

## Implementation Decisions

- **框架与业务分层（遵循 ADR-0011）**：
  - Mise 业务层**不依赖也不调用**底层 Ironside 框架的 `I18nBundle`、`LocaleId` 或 `LocaleFormatter`。
  - Mise 仅在布局与文本渲染层消费 Ironside 的纯几何方向原语（`LayoutDirection`、`TextDirection` 与逻辑边距 `start`/`end`）；对于底层框架控件内置的默认文案（如日期选择器星期/月份、颜色通道名、下拉占位符等），由 Mise 业务层显式传入本地化文本覆盖。
- **独立基础翻译 Crate（`mise-i18n`）与单向依赖**：
  - 新增 `mise-i18n` 作为纯翻译基础设施层，**零依赖 `mise-core`、`ironside-*` 与任何 UI crate**。
  - 底层采用 Project Fluent（`fluent-bundle` + `unic-langid` + `fluent-langneg`）管理 `.ftl` 消息目录、复数规则与变量插值；资源文件在编译期嵌入二进制，不引入独立 Proc Macro crate，改由单元测试与资源校验保障键完整性。
  - 1.0 不引入重型 ICU4X 全量数据包；在 `mise-i18n` 内提供轻量的本地化数字、日期、星期与烹饪时长格式化能力，接口设计预留未来按需挂接 ICU4X 的扩展位。
  - **`mise-core` 与 `mise-kernel` 保持零翻译依赖**：将目前散落在 `mise-core` 中的展示型中文方法（如超市动线显示标签、购物清单纯文本格式化、示例广告中文文案等）迁移至 `mise-i18n` 或 `mise-features`，`mise-core` 仅保留纯枚举与结构化领域数据。
  - `mise-store`、`mise-ui`、`mise-features`、`mise-plugins`、`mise-desktop`、`mise-mobile-shell` 按需单向依赖 `mise-i18n`。
- **设备级偏好、OS 语言探测与优先级**：
  - 在 `PlatformCapabilities` 端口新增 `preferred_locales(&self) -> Vec<String>`（默认返回空列表，保持向后兼容）：桌面端实现对接系统首选语言（`sys-locale` / macOS 系统 API），Apple 端由 `MiseAppleKit` 读取 `Locale.preferredLanguages` 并经移动 FFI 注入。
  - 设备手动选择的语言偏好持久化在本地 SQLite `app_meta` 表的 `"device_locale"` 键下（取值为 `"system"` 或规范 BCP-47 标签如 `"zh-CN"` / `"en-US"`）。因 `app_meta` 仅存储设备本地元数据且不进入 HLC-LWW 同步 outbox，天然满足“不进 `KitchenProfile`、不跨设备同步”。
  - 语言协商优先级固定为：`app_meta["device_locale"]`（非 `"system"` 时） → `PlatformCapabilities::preferred_locales()` 与已支持列表做 BCP-47 协商 → 兜底 `en-US`。
- **运行期状态与显式上下文注入**：
  - 严禁使用全局 `thread_local!` 或全局静态单例存储当前语言。
  - 由应用视图状态总控（`MiseAppState`）像持有 `ThemeAppearance` 一样持有当前 `I18nContext`（封装当前 `Locale`、派生 `LayoutDirection` 与预解析的 `FluentBundle`），并提供切换语言命令：更新内存 `I18nContext` → 持久化至 `app_meta["device_locale"]` → 触发视图重绘。
  - 所有共享视图、端壳与 `mise-ui` 控件显式接收 `&I18nContext`（或由此派生的本地化文本结构体），支持无重启即时切换与多上下文并发渲染。
- **`StarterPack` 与插件多语言策略**：
  - `StarterPack` 构造入口接收目标语言参数，内置 `zh-CN` 与 `en-US` 两套原创菜谱与合集内容（共用固定 UUID 与内置摄影资源，仍打包为合法 `.mise` v2 `RecipeBundle`）。首次启动播种时按当前协商语言选择；已落盘后不随语言切换重写；重新导入按当前语言执行并走现有冲突转 `RecipeDraft` 机制。
  - 1.0 的 `MisePlugin` 槽位贡献支持读取当前语言（或随上下文传入 `Locale`）返回对应语言文案，不建设重型插件 i18n 注册表与动态命名空间卸载机制。
- **计量单位与超市动线规则**：
  - `IngredientLine` 的原始 `unit` 字段与数值在切换语言时保持不变；仅对缺省非数值备注（如空备注或标准“适量”占位）及 `ShoppingList` 动线分类名称按当前 `I18nContext` 本地化渲染。
- **Apple 原生层本地化**：
  - Rust 侧通过 `PlatformCapabilities` 派发给系统的文本（如 `CookingTimer` 通知标题、`ShoppingList` 提醒事项清单名与条目）由 Rust 侧先经 `mise-i18n` 格式化后再传入原生桥。
  - 不经过 Rust 的 Apple 系统级文案（`AppIntents` 快捷指令短语与参数描述、权限弹窗说明）在 `MiseAppleKit` 与 iOS 宿主壳中使用标准 Apple 本地化资源（`.xcstrings`）提供 `zh-Hans` 与 `en` 双语。
- **离线依赖门禁**：
  - 实施阶段允许一次性联网拉取最小纯 Rust 依赖集（`fluent-bundle`、`unic-langid`、`fluent-langneg` 及直接依赖 `sys-locale`）并更新锁文件（满足 `rust-version = 1.85` 与合规许可证），之后全仓恢复并维持 `--offline` 质量门禁。

## Testing Decisions

- **好测试的原则**：所有测试只验证外部可观察行为与公开契约（输入什么语言偏好/操作，输出什么本地化结果、持久化状态与视觉渲染），不耦合 Fluent 内部 AST、私有缓存结构或具体控件内部树结构。
- **接缝一：无头业务运行时接缝（复用 `NoopPlatformBridge` + `MiseRuntime` / `MiseAppState`）**
  - 在现有 `NoopPlatformBridge` 上扩展 `preferred_locales` 桩字段，端到端覆盖：
    - 语言协商优先级与回退（手动覆盖 > OS 首选语言列表 > 兜底 `en-US`）；
    - 冷启动按协商语言播种对应 `StarterPack`，切换语言后已落盘菜谱内容不变，重新导入按新语言进入 `RecipeDraft`；
    - 运行期切换语言立即更新 `I18nContext` 与 `LayoutDirection`、持久化到 `app_meta["device_locale"]`，且断言 `KitchenProfile` 与 HLC-LWW 同步 outbox 零变化；
    - `ShoppingList` 动线本地化、原始计量单位零改写，以及提醒事项导出与计时器通知录制到正确语言的文案。
- **接缝二：`mise-i18n` 公共 API 契约接缝**
  - 覆盖所有 `.ftl` 资源解析零报错、全部支持语言（`zh-CN` / `en-US`）的键集合与变量占位符严格一致（防止漏翻或占位符拼写漂移）、BCP-47 协商与回退链、复数/插值、以及轻量数字/日期/时长格式化。
- **接缝三：跨端视觉审计接缝（复用 `tools/visual-audit` / `mdsg check`）**
  - 复用现有无头 2x Retina 审计管线，在 `zh-CN` 与 `en-US` 两种语言上下文下分别渲染桌面端与移动端（iPhone / iPad）关键界面，验证英文模式无硬编码中文残留、无明显布局溢出，且框架内置控件文案已正确本地化。
- **代码库先例**：复用现有 `MiseRuntime` 无头状态测试、`NoopPlatformBridge` 录制断言模式与 `tools/visual-audit` 场景渲染模式。

## Out of Scope

- **引入重型 ICU4X 全量数据与复杂历法/多币种格式化**：留待后续扩展多地区版本时按需挂接。
- **除 `zh-CN` 与 `en-US` 之外的第三语言翻译内容**（如 `zh-TW`、`ja-JP`、`ar-SA`）：1.0 仅完成架构预留（BCP-47 与 RTL 方向透传），不产出额外语种翻译。
- **公制与英制计量单位自动换算**（如 `g` ↔ `oz`、`ml` ↔ `cup`）：属于独立偏好能力，与显示语言解耦，不在本规格范围内。
- **用户自定义菜谱的 AI 自动翻译**：不自动翻译用户已录入或导入的个人菜谱。
- **重型第三方插件 i18n Registry（命名空间隔离、动态热加载与卸载回收）**：1.0 保持插件轻量多语言支持。
- **`mise-kernel` 语义树/动作契约、`mise-cli` 与 MCP 协议输出本地化**：保持稳定规范英文。
- **修改或剥离 Ironside 仓库内的 `ironside-core::i18n`**：本规格仅限定在 Mise 仓库内实施。

## Further Notes

- 严格遵守仓库文件组织红线：所有新建与修改的 Rust 生产源文件必须 `<= 500` 行、零 `A/A.rs` 模块套娃、零 `#[path = "..."]`、子目录单测统一归位至 `tests.rs`。
- 英文文案长度普遍比中文长 30%–60%，在迁移桌面侧边栏、iPhone 底部 4-Tab、按钮与卡片标题时需同步用视觉审计检查截断与换行表现。
