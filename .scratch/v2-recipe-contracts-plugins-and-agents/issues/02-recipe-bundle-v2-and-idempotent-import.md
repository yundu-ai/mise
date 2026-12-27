# 02: .mise RecipeBundle v2（含 Collection）与同源幂等/冲突转 RecipeDraft 导入

**What to build:** 让 `.mise` **RecipeBundle** 升级为支持分类合集与重复更新的完整分发格式。用户导入或导出 `.mise` 包时可以完整保留 **Collection**、**NutritionProfile**、**MediaAsset** 与可选 **CookLog**；当用户多次导入同一外部来源的更新菜谱包时，未变更菜谱自动跳过不产生重复，上游更新且本地未改的菜谱平滑更新，而上游更新且本地已被用户改过的私房菜谱会自动转为待审批 **RecipeDraft**，绝不静默覆盖用户修改。

**Blocked by:** 01 — Schema.org Recipe 权威契约、JSON Schema 2020-12 校验与 NutritionProfile 双向映射

**Status:** ready-for-agent

- [ ] 将 `RecipeBundleManifest` 升级至 v2（完整携带 **Collection**、**NutritionProfile** 与可选包元信息，同时保持对 v1 包的向后兼容读取），并配套版本化 JSON Schema Draft 2020-12 契约校验。
- [ ] 本地 SQLite 通过无损增量迁移支持 **NutritionProfile**、标准时长、外部来源稳定标识、上游内容指纹与本地修改标记，并纳入既有字段级 HLC-LWW 增量同步机制。
- [ ] 导入 `.mise` 包时实现同源三态处理：内容指纹未变跳过（幂等）；上游更新且本地未修改平滑更新；上游更新且本地已修改则不覆写正式 **Recipe**，自动生成待审批 **RecipeDraft**。
- [ ] 继续强制执行安全 ZIP 校验（路径穿越拦截、CRC-32 与 SHA-256 媒体资产校验），任一校验失败在落库前原子中止。
- [ ] 在内核暴露带 JSON Schema Draft 2020-12 的 `mise.import_recipe_bundle` 与 `mise.export_recipe_bundle` 动作，并通过主内核接缝验证 v1/v2 兼容、合集还原与三态冲突回归。
