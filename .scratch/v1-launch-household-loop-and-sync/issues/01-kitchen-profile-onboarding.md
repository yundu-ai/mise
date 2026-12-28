# 01: KitchenProfile 首次引导、持久化同步与按画像渐进式披露

**What to build:** 首次启动 Mise 时提供 ≤3 步、可随时跳过或后续修改的 **KitchenProfile** 引导（下厨角色：家庭备餐主厨 / 品质独享生活者 / 极客与 AI 玩家、常驻用餐人数、口味与忌口标签、常用厨具），落盘本地 SQLite 并接入字段级 HLC-LWW 增量同步；根据画像自动决定默认首页焦点、默认目标份量、初始 **StarterPack** 推荐筛选，并对主流家庭/独享画像隐藏 MCP/WASM/JSON-LD/CLI 等技术术语（仅对极客画像或主动开启开发者模式的用户露出）。

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] SQLite 无损迁移（v2 → v3）持久化 `KitchenProfile` 并记录 HLC-LWW 变更与同步 outbox，既有 V1/V2 数据零丢失
- [ ] `MiseKernelApp` 暴露 `KitchenProfile` 保存、跳过首次引导与切换开发者模式的类型化 `Action`（附 JSON Schema Draft 2020-12）并在 `SemanticTree` 正确反映渐进式披露状态
- [ ] 根据 `KitchenProfile` 自动匹配推荐 `StarterPack` 菜谱、设置默认用餐份量并驱动 UI 默认落地页与首次 ≤3 步引导流
- [ ] 新增覆盖首次引导、跳过、修改同步与按画像渐进式披露的自动化测试并通过全工作区 `fmt` / `clippy` / `test`
