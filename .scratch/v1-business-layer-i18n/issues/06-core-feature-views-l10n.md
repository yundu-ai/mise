# 06: 核心业务视图全面双语迁移（引导、周计划、买菜、菜谱、做菜、收件箱与扫码同步）

**What to build:** 将 `mise-features` 中的全套共享业务视图彻底迁移至 `mise-i18n` `.ftl` 资源，覆盖 `KitchenProfile` 首次引导与编辑、`MealPlan` 周计划、`ShoppingList` 采购清单、菜谱库与详情、`CookSession` 沉浸做菜、6 类 `.native()` 编辑表单、`RecipeInbox` 多源收录、`RecipeDraft` 过敏原安全警示审阅以及 `DeviceSyncSession` 局域网扫码同步，实现全应用用户可见界面零硬编码残留与无重启即时切换。

**Blocked by:** 04 (领域展示层去硬编码（`ShoppingList` 动线/导出、`CookingTimer` 通知、广告标识与 `MisePlugin` 槽位）), 05 (共享控件（`mise-ui`）、桌面壳与移动壳双语迁移及框架控件文案注入)

**Status:** done

- [x] 迁移 `KitchenProfile` 首次 ≤3 步引导与画像编辑页（下厨角色 C1/A/B、常驻人数、口味与忌口标签、常用厨具及渐进式披露开关）至 `.ftl` 资源
- [x] 迁移 `MealPlan` 周计划视图（日期/星期、早午晚餐次、份量复数表达、空槽引导与一键进入 `CookSession` 按钮）至 `.ftl` 资源
- [x] 迁移 `ShoppingList` 视图（动线分组标题、勾选进度、“常备已有”标记、手动增补与导出操作）至 `.ftl` 资源
- [x] 迁移菜谱库、菜谱详情、`.native()` 6 类表单编辑页与 `CookSession` 沉浸做菜页（步骤进度、份量缩放、并发 `CookingTimer` 托盘控制与完成复盘入口）至 `.ftl` 资源
- [x] 迁移 `RecipeInbox`（文本粘贴、公开网页解析、拍照/截图 OCR 引导）、`RecipeDraft` 审阅页（含过敏原安全警示与差异确认按钮）与 `DeviceSyncSession` 局域网扫码配对/传输状态页至 `.ftl` 资源
- [x] 所有动态计数表达（如份量数、菜谱数、待审草稿数、剩余食材数）统一使用 Fluent 复数选择器，避免英文出现 `1 recipes` 类语法错误
- [x] 补充静态与测试期核查：确认 `mise-features` 用户可见视图中不再存在面向英文界面泄漏的硬编码中文标签，且全套 `.ftl` 键集完整性测试通过
- [x] 遵守仓库红线并通过全工作区离线质量门禁
