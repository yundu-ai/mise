# 05: 首个官方参考插件：CookLikeHOC 确定性导入器与本地 .mise 打包闭环

**What to build:** 将 `CookLikeHOC` 仓库解析器作为第一个官方 `mise.importer` 参考插件落地，端到端验证 Mise 插件架构与大批量真实菜谱导入能力。用户指向本地 `CookLikeHOC` 目录即可确定性地将 14 个品类目录、`配料/` 基础半成品、步骤中的时长与商用文字、`## 营养成分` 表格以及本地实拍图打包为标准 `.mise` v2 **RecipeBundle**（产物由 `.gitignore` 排除，零版权合规风险），并无损、幂等地导入 Mise。

**Blocked by:** 04 — MisePlugin 运行时接入与数据/能力扩展点（mise.importer / mise.transformer / mise.tool）

**Status:** ready-for-agent

- [ ] 以官方 `mise.importer` 插件形式实现 `CookLikeHOC` 确定性解析：14 个顶层品类目录映射为 **Collection**，`配料/` 半成品作为普通 **Recipe** 归入专用「配料」**Collection**。
- [ ] 完整保留配料中的品牌/中央厨房括号标注至 `IngredientLine.note`（无数值时保持非数值态），忠实保留步骤原文并正则提取建议时长至 `CookStep.suggested_duration_secs`，解析 `## 营养成分` 表格至 **NutritionProfile**。
- [ ] 自动关联并规范化本地菜谱图片（长边 ≤ 2048px）为内容寻址 **MediaAsset** 打入 `.mise` v2 归档；仓库 `.gitignore` 显式排除生成的第三方 `.mise` 包与外部拉取目录。
- [ ] 使用包含多品类、`配料/`、商用批量步骤、营养成分表与图片的真实结构夹具，端到端验证「插件转换 → `.mise` 打包 → JSON Schema 2020-12 校验 → 首次导入与二次幂等导入」全链路通过。
