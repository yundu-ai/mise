---
name: mise-design-guard
description: 新建或修改任何 Mise 前端/UI 界面（crates/app、packages/ui 等）时的强制设计规范与视觉截图验收门禁。
---

# Mise 前端/UI 设计规范与视觉验收门禁

1. **改前必读**：新建或修改任何 UI/前端页面或组件前，必须先阅读 [docs/designs/DESIGN.md](../../docs/designs/DESIGN.md) 与 [skills/mise-design/SKILL.md](../../skills/mise-design/SKILL.md)。
2. **Design Tokens 单一真源**：严禁在 UI 视图中硬编码未注册的颜色、间距、圆角、字号或组件尺寸；必须统一引用 `mise_features::theme::{EditorialPalette, Space, Radius, Typography, Motion, Elevation, ControlSize, LayoutMetrics}`。
3. **改后必跑 `mdsg` 闭环与自动修正**：每次完成 UI 修改后，必须运行 `skills/mise-design/scripts/mdsg --json check`（静态审计 + 单测 + 生成桌面 `1040×760` 与移动端 `390×844` Light/Dark 真实截图），逐项检查对齐、留白、视觉层级、光学排版与移动端适配；发现任何视觉问题必须立即自动修正并重新截图验证。
