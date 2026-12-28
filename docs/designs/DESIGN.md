# Mise 设计规范（DESIGN.md）

> 本文档是 **Mise** 跨端原生 UI（`crates/features`、`apps/desktop`、`apps/mobile/shell` 及未来所有前端/界面层）的**唯一视觉与布局真源**。
> 每次新建或修改任何界面、组件、布局或样式前，必须先阅读本规范；严禁在代码中随意填写未注册的间距、圆角、字号或组件尺寸魔术数字。

---

## 1. 设计体系选型与融合原则

结合 Mise 的产品定位（个人私房菜谱库 + 沉浸式厨房做菜 + AI 厨师草稿审阅）、目标用户（高频在 iPhone/iPad 厨房操作、在 Mac 桌面整理食谱）与纯原生技术栈（Rust + Ironside GPU 自绘 + 6 类 `.native()` 原生系统控件，优先 iOS/macOS，后续扩展多端）：

- **主设计语言：Apple Human Interface Guidelines (HIG)**
  - 负责视觉气质、信息层级、留白哲学、渐进披露、安全区（Safe Area）与原生触控/指针交互体验（44pt 最小触摸热区、清晰克制的编辑杂志排版、零多余装饰噪音）。
- **跨端响应框架：Google Material Design 3 (M3) Adaptive Layout**
  - 负责多设备屏幕适配：引入 M3 的 **5 档窗口宽度断点（Window Size Classes）**、**4/8/12 列响应栅格**、**边距/分栏间距阶梯（16pt → 24pt）** 以及 **Canonical Layouts（Feed / List-detail / Supporting pane）**。
- **反冲突铁律（消除两套体系混用冲突）**：
  1. **单一节奏基准**：全站只认 **8pt 主刻度 + 4pt 细步进**（两套规范的公约数）。严禁 `6 / 7 / 10 / 14 / 18` 等非 4pt 倍数的随意像素值（仅允许 `1pt` 发丝分割线与 `2pt` 极细边框）。
  2. **单一热区基准**：所有跨端可点击控件高度严格 **≥ 44pt**（符合 Apple HIG 44pt 触控底线）；厨房做菜主行动按钮放大至 **48pt**（同时覆盖 M3 48dp 舒适区）。
  3. **单一圆角阶梯**：收敛为 5 档语义圆角（`4 / 8 / 12 / 16 / 999`），彻底禁止 `14 / 18 / 22` 等随意值。
  4. **单一色彩语义**：完全忠于 Mise「温暖编辑杂志风」与品牌标志「鲜 m」（见 `assets/logo/README.md`），严禁混入 Material 默认紫/蓝或系统默认高饱和高亮色。

---

## 2. Design Tokens 单一真源（对应 `crates/features/src/theme/`）

所有 UI 代码必须直接引用 `mise_features::theme` 中的常量与结构体，禁止手写字面量。

### 2.1 色彩 Tokens（`EditorialPalette`）

| Token | 语义角色 | Light Mode（米纸） | Warm Charcoal Dark（炭底） | 使用约束 |
| :--- | :--- | :--- | :--- | :--- |
| `canvas` | 页面底层画布 | `#F8F4EC` | `#1B1917` | 页面最底层背景 |
| `surface` | 一级内容卡片/面板 | `#FFFDF8` | `#25221F` | 菜谱卡片、详情容器、表单区 |
| `surface_muted` | 二级弱化容器/未选中标签 | `#EFE8DC` | `#312C28` | 未选中导航胶囊、AI 草稿卡片、次级底色 |
| `ink_primary` | 主文字/标题 | `#231F1B` | `#F4EEE4` | 标题、核心食材、正文主信息（对比度 ≥ 12:1） |
| `ink_secondary` | 次要文字/副标题/步骤说明 | `#6D6257` | `#B4A89B` | 副标题、辅助说明、元信息（对比度 ≥ 4.5:1） |
| `accent_terracotta` | 品牌主强调色（陶土橙） | `#C25938` | `#DF7655` | 选中态导航、主行动按钮、重要状态徽章 |
| `accent_sage` | 辅助强调色（鼠尾草绿） | `#4F6D5A` | `#7B9E87` | 开始做菜、批准入库、步骤/份量元信息 |
| `timer_tray_bg` | 全局计时托盘背景 | `#2B2520` | `#362D26` | 全局常驻 `CookingTimer` 托盘 |
| `timer_tray_fg` | 反白文字（强调色/托盘上） | `#FAF5EC` | `#FAF5EC` | `accent_*` 与 `timer_tray_bg` 上的前景文字 |
| `divider` | 1pt 发丝分隔线/轻描边 | `#E2D8C8` | `#3C3630` | 区块分隔、卡片轻边界 |

### 2.2 间距刻度 Tokens（`Space` — 严格 4pt/8pt 网格）

| Token | 数值（pt） | 用途与语义 |
| :--- | :---: | :--- |
| `Space::XXS` | `4.0` | 极紧凑关联元素间距（标题与紧邻元信息、图标与标签微调） |
| `Space::XS` | `8.0` | 组件内部紧凑间距（胶囊按钮间 gap、标签组 gap、控件内垂直 padding） |
| `Space::SM` | `12.0` | 同组内容项间距（表单字段间 gap、列表项内部元素 gap） |
| `Space::MD` | `16.0` | 标准容器内边距（Compact 屏幕页边距、标准卡片内边距、同级卡片 gap） |
| `Space::LG` | `24.0` | 宽屏页边距、多栏分栏间距（M3 Pane Spacer）、主要区块间留白 |
| `Space::XL` | `32.0` | 页面顶部/底部大留白、核心视觉章节分隔 |
| `Space::XXL` | `48.0` | 沉浸式标题区与正文之间的呼吸留白 |

> **禁止值**：严禁出现 `6.0`、`7.0`、`10.0`、`14.0`、`18.0`、`20.0`、`22.0` 等脱离 4pt/8pt 体系的值。

### 2.3 圆角刻度 Tokens（`Radius`）

| Token | 数值（pt） | 适用组件 |
| :--- | :---: | :--- |
| `Radius::NONE` | `0.0` | 满宽分割线、贴边媒体画幅 |
| `Radius::XS` | `4.0` | 极小徽章、内联代码/标签高亮块 |
| `Radius::SM` | `8.0` | 输入框、下拉选择、紧凑辅助块 |
| `Radius::MD` | `12.0` | 嵌套子卡片（如 AI 草稿卡片、次级提示框） |
| `Radius::LG` | `16.0` | 一级主卡片（菜谱卡、详情面板、做菜面板、编辑器面板、计时托盘） |
| `Radius::PILL` | `999.0` | 胶囊按钮（`TapPill`）、导航切换标签、状态药丸 |

### 2.4 排版阶梯 Tokens（`Typography` — 光学字距 + 4pt 基线对齐）

遵循 Apple *The Details of UI Typography* 原则：**字距（Tracking）随字号动态变化（大标题微负字距、正文零字距、小号眉标正字距），行高（Leading）与字号成反比（大标题紧凑、正文舒展）**。

| Token | 字号（pt） | 行高（pt） | 字距（pt） | 字重 | 用途 |
| :--- | :---: | :---: | :---: | :--- | :--- |
| `DISPLAY` | `28.0` | `32.0` | `-0.5` | Bold | App 品牌主标题 / 沉浸式做菜当前步骤大标题 |
| `TITLE_LG` | `24.0` | `28.0` | `-0.3` | Bold | 页面主标题（菜谱详情标题） |
| `TITLE_MD` | `20.0` | `24.0` | `-0.2` | Bold | 区块主标题（表单标题、分组大标题） |
| `TITLE_SM` | `18.0` | `24.0` | `-0.1` | Bold | 卡片主标题（菜谱列表卡标题、草稿标题） |
| `BODY` | `15.0` | `24.0` | `0.0` | Normal | 正文阅读（食材清单、烹饪步骤说明、长文本） |
| `CALLOUT` | `13.0` | `20.0` | `0.0` | Normal | 副标题、辅助说明、卡片简介 |
| `CALLOUT_STRONG` | `13.0` | `20.0` | `0.1` | SemiBold | 按钮文字、导航标签、计时托盘读数 |
| `CAPTION` | `11.0` | `16.0` | `+0.8` | SemiBold | 大写追踪眉标（Eyebrow）、次级元信息 |

### 2.5 流体动效与材质层次 Tokens（`Motion` & `Elevation` — Apple Fluid Interfaces）

| 类别 | Token | 数值 / 参数 | 设计依据 |
| :--- | :--- | :--- | :--- |
| **瞬时按压反馈** | `Motion::PRESS_FEEDBACK` | `100ms EaseOut` + `scale(0.97)` | **Response — kill latency**：必须在 `pointer-down` 当帧反馈，绝不等抬手 |
| **默认弹簧** | `Motion::SPRING_DEFAULT` | `stiffness: 320, damping: 36`（临界阻尼 `≈1.0`） | 常规位移动效、状态切换，零多余回弹、可随时打断 |
| **惯性弹簧** | `Motion::SPRING_MOMENTUM` | `stiffness: 320, damping: 28`（微回弹 `≈0.8`） | 仅用于带手势初速度的抽屉/卡片甩动落位 |
| **减动效降级** | `Motion::REDUCED_FADE` | `180ms EaseOut`（仅 opacity） | 尊重 `prefers-reduced-motion`，去除位移与弹性 |
| **卡片投影** | `Elevation::card(appearance)` | `y: 2pt, blur: 8pt` 柔和暖影 | 轻托起一级卡片，避免生硬纯黑投影 |
| **悬停抬升** | `Elevation::card_hover(appearance)` | `y: 4pt, blur: 14pt` 柔和暖影 | 桌面指针悬停时的连续空间反馈 |
| **浮动计时托盘** | `Elevation::floating_tray(appearance)` | `y: 8pt, blur: 24pt` 深层投影 | 表达全局浮动层（Materials & Depth），与页面滚动内容分离 |

### 2.6 组件尺寸与触控热区 Tokens（`ControlSize`）

| Token | 数值（pt） | 规范依据 |
| :--- | :---: | :--- |
| `TOUCH_MIN_HEIGHT` | `44.0` | Apple HIG iOS 最小触摸热区（所有主按钮/导航胶囊/输入框底线） |
| `COOK_ACTION_HEIGHT` | `48.0` | 厨房油手/远距离做菜主行动按钮高度（兼顾 M3 48dp 标准） |
| `PILL_PADDING_X` | `16.0` | 胶囊按钮水平内边距 |
| `PILL_PADDING_Y` | `12.0` | 胶囊按钮垂直内边距（配合 13pt 字号/20pt 行高自然达成 44pt 高度） |
| `INPUT_HEIGHT` | `44.0` | 单行原生输入框最小高度（替代原 42pt） |
| `TEXTAREA_HEIGHT` | `104.0` | 多行备注区高度（4pt 倍数，约 4 行正文） |
| `DATE_PICKER_WIDTH` | `160.0` | 原生日期选择器标准宽度 |
| `FIELD_MAX_WIDTH` | `480.0` | 表单单列输入框最大舒适宽度（Compact 模式下占满可用宽度） |
| `CONTENT_MAX_WIDTH` | `1120.0` | 桌面宽屏内容区最大居中宽度，防止超宽屏视线过度拉伸 |
| `READING_MAX_WIDTH` | `720.0` | 菜谱详情/编辑单栏阅读最佳行宽（约 60–75 字符） |
| `DIVIDER_THICKNESS` | `1.0` | 区块发丝分隔线厚度 |

---

## 3. 响应式断点、栅格与 Canonical Layouts

采用 **M3 五档窗口宽度断点**（逻辑点 `pt` / `dp`），结合 **Apple HIG Safe Area** 约束：

| 断点枚举 (`WindowSizeClass`) | 宽度范围（pt） | 典型设备 | 栅格列数 | 页面水平边距 | 栏间距（Pane Spacer） | 卡片列表列数 |
| :--- | :---: | :--- | :---: | :---: | :---: | :---: |
| `Compact` | `< 600` | iPhone 竖屏、窄分屏 | 4 列 | `16pt` (`MD`) | `16pt` (`MD`) | 1 列 |
| `Medium` | `600 – 839` | iPad 竖屏、折叠屏展开、iPhone 横屏 | 8 列 | `24pt` (`LG`) | `24pt` (`LG`) | 2 列 |
| `Expanded` | `840 – 1199` | iPad 横屏、Mac 默认窗口（`1040×760`） | 8 列 | `24pt` (`LG`) | `24pt` (`LG`) | 2 列 |
| `Large` | `1200 – 1599` | MacBook / 桌面显示器 | 12 列 | `32pt` (`XL`) | `24pt` (`LG`) | 3 列 |
| `ExtraLarge` | `≥ 1600` | 超宽屏显示器（居中锁宽 `1120pt`） | 12 列 | `32pt` (`XL`) | `24pt` (`LG`) | 3 列 |

### 3.1 Mise 五大核心视图的 Canonical Layout 映射

| 视图 (`MiseScreen`) | M3 Canonical Pattern | Compact (`< 600pt`) | Medium / Expanded (`≥ 600pt`) |
| :--- | :--- | :--- | :--- |
| `Library`（菜谱库） | **Feed** | 单列垂直卡片流，16pt 边距 | 多列卡片网格（2–3 列），24pt 栏距 |
| `RecipeDetail`（菜谱详情） | **Supporting Pane** | 单列依次呈现：标题/CTA → 食材 → 步骤 | 左栏固定食材清单（Supporting Pane）+ 右栏烹饪步骤（Primary Pane），24pt 间距 |
| `Cooking`（沉浸式做菜） | **Focused Single / Split** | 聚焦当前活跃菜品 + 大尺寸计时行动按钮（48pt） | 居中聚焦阅读宽（≤ 720pt）或双栏对照（活跃菜品 + 计时操作） |
| `EditRecipe`（原生编辑） | **Focused Form** | 满宽单列 `.native()` 控件，间距 12pt | 居中单栏表单（≤ 720pt），标签与控件左对齐 |
| `DraftReview`（AI 草稿审阅） | **List-detail / Feed** | 单列草稿卡片，审批按钮组水平排列或自动换行 | 多列或宽卡片审阅，批准（鼠尾草绿）/丢弃（弱化面）清晰区分 |
| `GlobalTimerTray`（计时托盘） | **Persistent Floating Bar** | 底部常驻深炭圆角托盘，自动换行 | 底部常驻深炭圆角托盘，水平排列，16pt 项间距 |

---

## 4. 组件对齐、视觉层级与留白原则

1. **左缘对齐轴（Leading Alignment Axis）**：
   - 顶栏标题、导航栏起点、主内容卡片左边缘、卡片内标题/副标题/正文/按钮必须严格共用同一条垂直左缘基线，禁止无意义的随机缩进。
   - 顶栏采用 `SpaceBetween`：左侧放品牌标识与当前页面眉标，右侧放外观切换（Dark/Light）等次级工具按钮，确保视觉锚点清晰。
2. **三层视觉层级（Visual Hierarchy）**：
   - **L1（焦点）**：页面主标题（`TITLE_LG`/`DISPLAY` + `ink_primary`）与唯一主行动按钮（`accent_terracotta` 或 `accent_sage` 填充 + `timer_tray_fg` 反白）。同一视图内主填充按钮不超过 1–2 个。
   - **L2（结构）**：内容表面（`surface` 与 `canvas` 形成柔和明暗层次）+ 区块标题（`TITLE_SM`/`TITLE_MD`）+ 1pt `divider` 分隔。
   - **L3（辅助）**：眉标（`CAPTION`）、次级说明与元信息（`ink_secondary`）、未选中态胶囊（`surface_muted`）。
3. **留白与呼吸感（Editorial Whitespace）**：
   - **内紧外松**：组件内部间距（`XS=8` / `SM=12`）必须严格小于组件间/区块间间距（`MD=16` / `LG=24`），形成清晰的格式塔接近性分组（Proximity）。
   - **拒绝边界贴脸**：文字与卡片边界至少保留 `16pt`（宽屏 `24pt`）；可点击胶囊与相邻元素间距至少 `8pt`，杜绝误触。
4. **Apple 流体交互与克制（Simplicity, Craft & Wayfinding）**：
   - **直接具体的用户语言**：导航与按钮标签面向用户心智（如 `Library` / `Recipe` / `Cook` / `Edit` / `AI Drafts`），**禁止向用户界面暴露 `.native` 等底层实现术语**。
   - **即时反馈与可打断性**：所有可点元素在 `pressed`（`pointer-down`）瞬间触发微缩/压暗反馈；动效优先采用可打断的临界阻尼弹簧，不锁定输入。
   - **安全区尊重（Safe Area）**：移动端顶部与底部留白需为状态栏、Dynamic Island 与 Home Indicator 预留安全缓冲区（至少 `16pt` 以上外距，由平台壳叠加系统 Safe Area Insets）。

---

## 5. 强制视觉审查与自动修正工作流

每次新建或修改前端/UI 页面时，必须按以下闭环执行（封装于可复用 Skill [skills/mise-design/SKILL.md](../../skills/mise-design/SKILL.md)）：

1. **改前必读与静态审计**：先阅读本文件 `docs/designs/DESIGN.md` 与 `crates/features/src/theme/` 中的 Design Tokens，运行 `skills/mise-design/scripts/mdsg --json audit run` 确保零未注册魔术数字。
2. **多端实际渲染截图**：运行 `mdsg` CLI 输出桌面（`1040×760` Expanded）与手机（`390×844` Compact）在 Light / Warm Charcoal Dark 下的真实渲染 PNG：
   ```bash
   skills/mise-design/scripts/mdsg --json check
   ```
3. **逐项视觉检查**：打开生成的 PNG 截图逐一核验：
   - **对齐**：顶栏、导航、卡片、文字是否共用清晰左缘轴，按钮内文字是否垂直居中。
   - **留白**：是否存在内松外紧、文字贴边、卡片间呼吸不足或底部计时托盘遮挡/拥挤。
   - **视觉层级**：主标题、正文、次级元信息、主/次按钮是否一眼可辨，Light/Dark 对比度是否充足。
   - **移动端适配**：`390×844` 窄屏下是否出现水平溢出、文字截断、按钮过小（< 44pt）或换行错乱。
4. **自动修正闭环**：发现任何缺陷后，直接调整布局/Token 并重新渲染截图复查，直到所有视口与明暗主题均通过验收，且通过全量 `cargo clippy` / `cargo test` / 行数红线门禁。
