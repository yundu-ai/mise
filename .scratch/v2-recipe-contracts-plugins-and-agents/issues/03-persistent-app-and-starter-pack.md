# 03: 桌面端与 iOS 端真实 SQLite 持久化接入与版权安全 StarterPack 首次装载

**What to build:** 让桌面端与 iOS 端告别纯内存示例态，真正接入本地 SQLite 持久化与内核状态机。用户首次打开 Mise 时自动装载内置版权原创的轻量 **StarterPack**（包含开箱即用的示例 **Recipe** 与 **Collection**）并记住初始化标记；用户的任何编辑、收藏、导入与删除在重启后均持久保留，删光预置菜谱也不会在下次启动时被强行塞回，同时界面提供随时手动「导入 `.mise` 包」与「重新载入预置菜谱包」入口。

**Blocked by:** 02 — .mise RecipeBundle v2（含 Collection）与同源幂等/冲突转 RecipeDraft 导入

**Status:** ready-for-agent

- [ ] 内置版权完全原创的轻量 **StarterPack**（以标准 `.mise` v2 **RecipeBundle** 承载），并在本地持久化存储中记录首次初始化标记。
- [ ] 桌面端与 iOS 端应用壳启动时打开真实本地 SQLite 存储并挂载内核实例，首次空库自动执行一次 **StarterPack** 装载；用户删除全部预置菜谱后重启不会重新回填。
- [ ] 在内核暴露 `mise.reload_starter_pack` 动作，并在应用界面提供手动导入本地 `.mise` 包与按需重新载入 **StarterPack** 的入口。
- [ ] 原纯内存示例状态仅保留为无头测试与视觉回归夹具，不影响真实应用启动路径。
- [ ] 端到端验证：首次启动装载 → 编辑/删除重启持久化 → 清空重启不回填 → 手动导入 `.mise` 包与重载预置包全流程通过。
