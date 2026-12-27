# 06: 声明式原生 UI 插件槽位（3 槽位原生渲染与视觉验收）

**What to build:** 让用户或 AI 制作的 **MisePlugin** 不仅能处理数据，还能在 Mise 原生界面上安全呈现自定义功能卡片与操作入口。Mise 在菜谱详情页扩展区、书架/侧边栏工具页签和烹饪模式浮层开放 3 个标准原生槽位；外部 WASM 插件只需输出受控的声明式组件描述，即可由 Mise 纯原生 GPU 与控件引擎按统一设计系统渲染（零 WebView），内置高阶 Rust 插件在授权下可选原生视图岛。

**Blocked by:** 03 — 桌面端与 iOS 端真实 SQLite 持久化接入与版权安全 StarterPack 首次装载；04 — MisePlugin 运行时接入与数据/能力扩展点（mise.importer / mise.transformer / mise.tool）

**Status:** ready-for-agent

- [ ] 定义并注册 `mise.ui_slot` 扩展点及契约化的声明式 UI 组件描述（支持卡片、指标、列表与绑定已授权内核 `Action` 的交互按钮），覆盖 `recipe_detail_footer`、`library_sidebar_tab` 与 `cook_session_overlay` 三个原生槽位。
- [ ] 应用壳将插件贡献的声明式 UI 渲染为与 Mise 浅色/暖炭灰暗黑主题一致的纯原生界面，点击插件按钮经由受控插件权限边界派发内核 `Action`；内置高阶 Rust 插件在宿主显式授予 `island.declare` 时可选用原生视图岛。
- [ ] 插件停用、卸载或运行失败时，对应槽位上的界面贡献立即自动移除，不残留坏状态或影响主界面交互。
- [ ] 编写示例 UI 扩展贡献，完成交互逻辑测试并通过现有 `mdsg check` 截图回归验收浅色/暗黑模式下的 3 个槽位渲染效果。
