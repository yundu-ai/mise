# 02: MealPlan 周计划编排与一键直达 CookSession

**What to build:** 为家庭备餐主厨提供按日期与餐次槽位（早 / 午 / 晚，默认展开晚餐、早午可折叠）组织的 **MealPlan** 周计划；每个槽位支持挂载一道或多道 **Recipe**，默认继承 **KitchenProfile** 常驻人数并允许单顿覆盖份量，支持跨日移动或移除，且可从任意计划菜一键启动已预置目标份量的 **CookSession**，全量离线持久化并参与字段级 HLC-LWW 同步。

**Blocked by:** 01: KitchenProfile 首次引导、持久化同步与按画像渐进式披露

**Status:** ready-for-agent

- [ ] 本地 SQLite 持久化 `MealPlan` 条目并接入字段级 HLC-LWW 增量同步，离线编辑后重启完整恢复
- [ ] `MiseKernelApp` 暴露新增、移动、调整份量、移除计划条目及从计划菜一键启动 `CookSession` 的类型化 `Action` 与 `SemanticTree` 节点
- [ ] UI 提供温暖杂志风周计划视图（默认聚焦晚餐，早午可展开），支持添加菜谱、调份量与一键进入沉浸做菜态
- [ ] 通过 `MiseKernelApp` 接缝覆盖周计划 CRUD、份量继承/覆盖、一键进 `CookSession` 与双库 HLC-LWW 同步收敛测试
