# 12: Mac ↔ iPhone 双机同步可观测性与离线接续验收

**What to build:** 让用户清楚知道哪台设备已拿到最新的 `MealPlan` 与 `ShoppingList`，在 Mac 排餐、iPhone 断网买菜、双端并发修改并重连后数据可靠收敛，且未验证的同步通道绝不误导用户。

**Blocked by:** 07 `ShoppingList` 数量列固定对齐、底栏避让与中餐别名可撤销归组、10 macOS 横向多日周 `MealPlan` 视图与全键盘规划流

**Status:** ready-for-human

对应规格中的用户故事 32–35，覆盖工程接缝 3（双机接续实测）。

- [x] 在应用启动、切回前台及本地业务写入后，为已启用的同账号 CloudKit 同步通道建立受控节流触发路径，并分别追踪 CloudKit 与局域网 `DeviceSyncSession` 的最后成功时间、待推送变更数及最近错误状态。
- [x] 同步界面准确区分等待中、已完成、已取消与失败可重试四种状态；未经真实双机验收的同步通道在常规正式构建中默认保持隐藏。
- [ ] 完成真实双机接续演练：在 Mac 安排三顿晚餐并修改人数 → iPhone 同步接收后切至断网状态连续勾选 `ShoppingList` 并重开应用 → Mac 修改另一顿晚餐 → 双方恢复联网并重启应用。
- [ ] 分别针对同账号 CloudKit 与局域网 `DeviceSyncSession` 留存演练记录，逐项核对无重复菜谱与重复采购项、无静默丢单、已勾选状态完整保留、最后成功时间准确且失败后可一键重试；离线条件下随时可完整导出 `.mise` `RecipeBundle`、Markdown 与 `RecipeContract`。
