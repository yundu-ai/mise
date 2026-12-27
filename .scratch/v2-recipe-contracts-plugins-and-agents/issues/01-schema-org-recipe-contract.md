# 01: Schema.org Recipe 权威契约、JSON Schema 2020-12 校验与 NutritionProfile 双向映射

**What to build:** 让 Mise 具备国际权威的食谱交换标准能力。用户、插件或 AI Agent 可以将任意符合 Schema.org `Recipe`（W3C JSON-LD）标准的菜谱文档导入 Mise，保留完整的准备/烹饪/总时长（ISO 8601 Duration）、分类（映射为 **Collection**）与 **NutritionProfile**（对齐 `NutritionInformation`），也可以将库中任意 **Recipe** 无损导出为标准 Schema.org JSON-LD，并通过官方版本化的 **JSON Schema Draft 2020-12** 契约自动验收合法性。

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] 领域模型新增可选 **NutritionProfile**（热量、蛋白质、脂肪、碳水化合物、钠及基准份量说明）与标准准备/烹饪/总时长字段，对外交换严格遵循 Schema.org `NutritionInformation` 与 ISO 8601 Duration 语义。
- [ ] 提供版本化的机器可读 JSON Schema Draft 2020-12 契约文件，使用标准 JSON Schema 校验器实现离线校验，并通过 meta-schema 合法性回归测试。
- [ ] 支持 Schema.org `Recipe` JSON-LD 双向映射（兼容 `HowToStep`、`HowToSection`、纯文本步骤、`recipeCategory`、`recipeYield`、`nutrition` 与 `image`），保留原有双态 **IngredientLine** 实时缩放语义。
- [ ] 在无 UI 内核暴露带 JSON Schema Draft 2020-12 定义的 `mise.validate_recipe_contract`、`mise.import_schema_org` 与 `mise.export_schema_org` 动作。
- [ ] 通过核心内核测试接缝完成合法样本、缺必填字段、非法 ISO 8601 时长与边界数值的契约回归及双向往返测试。
