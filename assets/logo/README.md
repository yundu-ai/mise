# Mise 标志使用规范（鲜 m）

## 1. 概念

**鱼羊为鲜，藏在 Mise 的首字母里。**
两拱是 m，外侧两条腿卷成羊角，中间是一尾俯视的鱼（头朝上、分叉的尾巴是羊的下巴）。
先看到羊头，再看到鱼，最后读出 m。横排组合里符号直接充当 m：`[符号] + ise = mise`。

## 2. 文件

| 用途 | 文件 |
| :--- | :--- |
| 符号（彩色 / 深色底 / 单色） | `svg/symbol-color.svg` · `symbol-color-dark.svg` · `symbol-black.svg` |
| 小尺寸版（≤ 32px，加粗、无鱼眼） | `svg/symbol-small.svg` |
| 横排组合（主组合） | `svg/lockup-horizontal-color.svg` · `-color-dark.svg` · `-black.svg` |
| 竖排组合 | `svg/lockup-stacked-color.svg` · `-black.svg` |
| 纯字标 | `svg/wordmark-black.svg` |
| 单色 / 反白 / PNG | `symbol/` · `lockup/` |
| App 图标母版（1024） | `symbol/mise-app-icon-color.svg`（浅）· `mise-app-icon-color-dark.svg`（深） |
| Web 图标 | `symbol/favicon.ico` · `favicon.svg` · `apple-touch-icon.png` · `icon-192/512.png` · `maskable-512.png` · `site.webmanifest` · `head-snippet.html` |
| 开场动画 | `animation/mise-intro.html`（含 reduced-motion）· 静态末帧 `mise-intro-final-frame.svg` · 海报 `mise-intro-poster.png` |

## 3. 颜色

与 App 主题 `crates/app/src/theme.rs` 同源。

| 名称 | 角色 | HEX | RGB | CMYK（近似，印刷前需打样） |
| :--- | :--- | :--- | :--- | :--- |
| 陶土橙 Terracotta | 鱼 · 主强调色 | `#C25938` | 194 89 56 | 0 54 71 24 |
| 暖墨 Warm Ink | m / 羊角 · 字标 | `#231F1B` | 35 31 27 | 0 11 23 86 |
| 米纸 Paper | 浅色底 | `#F8F4EC` | 248 244 236 | 0 2 5 3 |
| 炭底 Charcoal | 深色底 | `#1B1917` | 27 25 23 | 0 7 15 89 |
| 深色模式鱼 | 深底上的鱼 | `#DF7655` | 223 118 85 | 0 47 62 13 |
| 深色模式 m | 深底上的 m / 字标 | `#F4EEE4` | 244 238 228 | 0 2 7 4 |
| 鼠尾草绿 Sage | 辅助色（不用于标志本体） | `#4F6D5A` | 79 109 90 | 28 0 17 57 |

- 鱼永远是陶土橙（或单色）；**不要把 m 也染成橙色**，两者的对比是读出「鱼」的关键。
- 单色场景（压印、刺绣、传真）用 `*-black` / `*-white` / `*-mono-*`。

## 4. 留白与最小尺寸

- 单位 **x = 笔画宽度**（符号 256 画布中为 22）。四周最小留白 **2x**（约为符号高度的 1/4）。
- 符号最小 **24px**；**≤ 32px 一律换 `symbol-small.svg`**（加粗、去鱼眼）。
- 横排组合最小宽度 **96px**；竖排组合最小宽度 **64px**。
- 印刷：符号最小 8mm，横排组合最小 25mm 宽。

## 5. 组合规则

- 横排组合中符号就是 m，**不要在符号后面再写完整的 "mise"**（会读成 "mmise"）。
- 竖排组合是符号 + 完整名称 `mise`，用于方形空间（启动页、海报落款）。
- 鱼尾垂在基线以下是刻意的下行笔画，排版时按基线对齐，不要把整体垂直居中。

## 6. 禁止

- 拉伸、倾斜、旋转符号；调整 m 与鱼的相对位置或大小。
- 改用其他字体重排 `ise`；给标志加描边、投影、渐变、发光。
- 把鱼与 m 换色（橙 m 黑鱼），或把鱼换成其他颜色。
- 放在照片或花纹上而不加底色；在杂乱背景上使用彩色版。
- 在 ≤ 32px 使用带鱼眼的完整版。

## 7. 动效

- 开场：m 从中间向两侧一笔写出 → 两端卷成羊角 → 鱼从上方潜入落位、尾巴一摆 → `ise` 依次写出；总长约 2.4s。
- `prefers-reduced-motion` 时直接显示静态末帧。
- 末帧必须与静态标志完全一致。

## 8. 待办与说明

- 商标可用性未检索，上线前请委托专业机构做商标检索（含图形商标）。
- `ise` 为本套几何手绘字形，无字体授权问题。
- CMYK 为换算近似值，Pantone 未指定，印刷前需打样确认。
