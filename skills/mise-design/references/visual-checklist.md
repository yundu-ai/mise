# Mise 视觉验收清单（Apple HIG + Apple Fluid Interfaces + M3）

每次运行 `mise-design --json check` 或 `mise-design --json render` 后，必须打开全部 PNG 截图逐项核验：

| 检查维度 | 通过标准 | 常见缺陷与自动修正方向 |
| :--- | :--- | :--- |
| **1. 对齐（Alignment）** | 顶栏、导航栏、一级卡片、内嵌子面板共用一条垂直左缘轴；移动端单列卡片与底部计时托盘右缘完全齐平；胶囊文字水平/垂直居中 | 移动端单列卡片未设置 `width_percent: Some(100.0)` 导致参差不齐；`FlexAlign::Center` 缺失导致按钮文字偏上 |
| **2. 留白（Whitespace）** | 内紧外松（组内 `Space::XS(8)` / `SM(12)` < 组间 `MD(16)` / `LG(24)`）；文字距边界 ≥ `16pt`；无大面积异常空白 | 误传像素值给 `Style::line_height` 撑爆高度（必须用 `Typography::*.with_color` 自动换算倍率） |
| **3. 视觉层级与材质（Hierarchy & Depth）** | `DISPLAY > TITLE_LG > TITLE_MD > TITLE_SM > BODY > CALLOUT > CAPTION` 清晰递进；大标题微负字距紧凑、正文舒展；一级卡片有柔和暖影，浮动计时托盘有深层阴影与清晰边界；单屏主填充 CTA 不超过 1–2 个 | 所有字号接近导致无焦点；暴露 `.native` 等内部术语；深色模式卡片与画布融为一体缺少边界与层次 |
| **4. 流体交互与触控（Fluidity & Touch）** | 所有可点按钮高度 ≥ `44pt`（厨房做菜主按钮 ≥ `48pt`）；`TapPill` / `TapBox` 配备 `pressed`（`scale(0.97)`、`100ms EaseOut`）即时反馈与 `hovered` 悬停抬升 | 缺少 `StateStyle::pressed` 导致点击迟钝；按钮高度低于 44pt 造成厨房误触 |
| **5. 移动端适配（Compact `390×844`）** | 零水平溢出；导航胶囊自动换行且间距均匀；`Library` 自动单列、`RecipeDetail` 自动垂直堆叠（食材在上、步骤在下） | 固定宽度 `width(320.0)` 溢出窄屏（应改用 `layout.form_field_width`）；双栏在窄屏未切换为单列 |
