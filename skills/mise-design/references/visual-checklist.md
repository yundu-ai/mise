# Mise 视觉验收清单（Apple HIG + Apple Fluid Interfaces + M3）

每次运行 `mdsg --json check` 或 `mdsg --json screenshots render` 后，必须打开全部 PNG 截图逐项核验：

| 检查维度 | 通过标准 | 常见缺陷与自动修正方向 |
| :--- | :--- | :--- |
| **1. 对齐（Alignment）** | 顶栏、导航栏、一级卡片、内嵌子面板共用一条垂直左缘轴；移动端单列卡片与底部计时托盘右缘完全齐平；胶囊文字水平/垂直居中 | 移动端单列卡片未设置 `width_percent: Some(100.0)` 导致参差不齐；`FlexAlign::Center` 缺失导致按钮文字偏上 |
| **2. 留白（Whitespace）** | 内紧外松（组内 `Space::XS(8)` / `SM(12)` < 组间 `MD(16)` / `LG(24)`）；文字距边界 ≥ `16pt`；无大面积异常空白 | 误传像素值给 `Style::line_height` 撑爆高度（必须用 `Typography::*.with_color` 自动换算倍率） |
| **3. 视觉层级与材质（Hierarchy & Depth）** | `DISPLAY > TITLE_LG > TITLE_MD > TITLE_SM > BODY > CALLOUT > CAPTION` 清晰递进；大标题微负字距紧凑、正文舒展；一级卡片有柔和暖影，浮动计时托盘有深层阴影与清晰边界；单屏主填充 CTA 不超过 1–2 个 | 所有字号接近导致无焦点；暴露 `.native` 等内部术语；深色模式卡片与画布融为一体缺少边界与层次 |
| **4. 流体交互与触控（Fluidity & Touch）** | 所有可点按钮高度 ≥ `44pt`（厨房做菜主按钮 ≥ `48pt`）；`TapPill` / `TapBox` 配备 `pressed`（`scale(0.97)`、`100ms EaseOut`）即时反馈与 `hovered` 悬停抬升 | 缺少 `StateStyle::pressed` 导致点击迟钝；按钮高度低于 44pt 造成厨房误触 |
| **5. 移动端与多窗口/折叠屏适配（`app-resizability`）** | 基于 `WindowSizeClass` 与实时容器尺寸自适应（Compact `390×844`、Split View、Stage Manager、折叠屏 iPhone Duo）；零水平溢出；上下/左右非对称 Safe Area 均留足安全边距；`Library` 自动单列、`RecipeDetail` 自动垂直堆叠 | 写死设备型号/方向分支或固定 `width(320.0)` 导致窄屏或分屏溢出（应改用 `WindowSizeClass` 与流式容器宽度）；横屏/折叠屏遗漏左右非对称 Safe Area |
| **6. 1.0 家庭闭环新页面（Profile / Plan / Shop / Inbox / Sync）** | `KitchenProfile` 首次引导 ≤ 3 步、单屏焦点明确且提供明显跳过入口；`MealPlan` 默认聚焦晚餐且日期/份量切换直观；`ShoppingList` 按超市动线清晰分组、同量纲合并/异量纲并列且标注菜谱来源、「常备已有」可一键切换；`RecipeInbox` 粘贴/网页/截图入口清晰；`DeviceSyncSession` 扫码二维码对比度充足、含同 Wi-Fi 与降级提示 | 周计划塞满三餐造成首屏过载；采购清单强行把异量纲单位错误相加或缺少来源标注；二维码过小或深色模式下缺少浅色静区（quiet zone）导致扫不出 |
| **7. 过敏原警示与渐进式披露（Safety & Disclosure）** | 命中 `KitchenProfile.dietary_tags` 的忌口/过敏原食材在 `RecipeDraft` 审阅页与食材清单有高对比度警示标识（Light/Dark 均清晰可辨）；C1/A 默认界面零 `MCP` / `WASM` / `JSON-LD` / `CLI` / `.native` 等技术术语泄露 | 过敏原仅用弱色小字或未在 `RecipeDraft` 入库前高亮；默认面向家庭主厨的界面直接露出开发者术语或未折叠极客设置 |
| **8. 免费版原生信息流广告三条铁律（Ad Guardrails）** | `CookSession`（沉浸做菜态）与冷启动开屏 **100% 零广告**；全流程 **零弹窗/全屏插屏**；广告仅以类 X/Twitter 纯原生卡片/轻量条目稀疏穿插于「菜谱库卡片流」与「`CookLog` 列表末尾」，带清晰「推广 / Sponsored」角标，视觉和谐但与用户食材/菜谱有明确区分 | `CookSession` 或冷启动出现广告；使用遮挡式弹窗/横幅打断步骤阅读；缺失「推广」角标或排版伪装成菜谱食材/收藏按钮造成误触 |
