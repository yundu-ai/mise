---
name: mise-recipes
description: Mise 权威菜谱包制作与 AI 协作套件。凡涉及按 Schema.org Recipe (JSON-LD) 与 .mise RecipeBundle v2 (JSON Schema Draft 2020-12) 标准生成、校验、打包、导入导出菜谱包，或通过标准 MCP 2026-07-28（stdio / Streamable HTTP /mcp）与 Mise 1.0 家庭厨房闭环协作时都必须使用本 Skill——包括读取 KitchenProfile（家庭人数与忌口/过敏原）、规划 MealPlan 周计划、查看/导出 ShoppingList 采购清单、处理 RecipeInbox（公开网页 JSON-LD 零 AI 直取 + 文本/截图 OCR AI 抽取）、校验 DeviceSyncSession 扫码同步载荷，以及在 RecipeDraft 审批守卫下安全改编或提议新菜谱，即使用户未显式提及 MCP 或 JSON-LD。
license: MITNC-1.1
compatibility: Offline local CLI (`mise-cli`) with zero remote credentials required. Supports stdio and loopback Streamable HTTP `/mcp` for MCP 2026-07-28 clients.
metadata:
  author: mise
  version: "2.1.0"
  mcp_protocol: "2026-07-28"
  spec: agentskills.io/specification
---

# Mise Recipes & Agent Collaboration (`mise-recipes`)

> **单一契约真源**：
> - 公开规范文档：[docs/specs/recipe-bundle-public-spec.md](../../docs/specs/recipe-bundle-public-spec.md)
> - Schema.org `Recipe` 契约：[docs/schemas/recipe.schema.json](../../docs/schemas/recipe.schema.json)
> - `.mise` v2 清单契约：[docs/schemas/bundle-manifest.v2.schema.json](../../docs/schemas/bundle-manifest.v2.schema.json)

本 Skill 覆盖普通用户与 AI Agent 使用 Mise 的两条核心工作流：**工作流 A（制作并验收 `.mise` 菜谱包）** 与 **工作流 B（通过 MCP `2026-07-28` 安全协作操作 Mise 1.0 菜谱库与家庭闭环）**。

---

## 1. 先运行环境自检（`mise-cli doctor`）

在开始任意工作流前，先确认 `mise-cli`（刻意避开与 `jdx/mise` 的命令撞名）及内嵌 Draft 2020-12 元模式健康：

```bash
mise-cli --json doctor
mise-cli --json schema export --out ./schemas
```

退出码语义：`0` 成功、`2` 参数用法错误、`4` 路径不存在、`5` 契约或归档校验失败、`1` 运行时错误。

---

## 2. 工作流 A：按权威标准生成、校验并打包 `.mise` 菜谱包

当用户提供零散菜谱文本、网页、图片或外部菜谱目录时，严格执行以下步骤：

1. **优先零 AI 直取，再走结构化抽取**：
   - 若来源是包含 Schema.org `Recipe` JSON-LD 的公开网页，优先直接提取标准 JSON-LD（零 AI 推理成本、确定性可复现），再进入离线校验；
   - 若来源是小红书/微信纯文本或菜谱书拍照/截图 OCR，抽取为符合 Schema.org `Recipe`（W3C JSON-LD）的结构化菜谱文件（对照 `docs/schemas/recipe.schema.json` 与正例 `docs/examples/contracts/valid-recipe.json`）：
     - 必填：`@context: "https://schema.org"`、`@type: "Recipe"`、`name`。
     - 时长字段（`prepTime` / `cookTime` / `totalTime` / `HowToStep.performTime`）必须严格使用 **ISO 8601 Duration**（例如 `PT15M`、`PT1H30M`），禁止使用自然语言或 `PT0S`（参考反例 `docs/examples/contracts/invalid-bad-duration.json`）。
     - 用料保留双态缩放语义：精确数值（如 `500 g 五花肉`）参与份量缩放，无数值调味（如 `盐 适量`、`葱花 (少许)`）保持非数值态。
     - 分类写入 `recipeCategory`（导入时自动映射为 Mise **Collection**），营养表写入 `nutrition`（对齐 `NutritionInformation`，所有数值 `>= 0`）。
2. **离线校验每一份菜谱与清单（必须退出码 0）**：
   ```bash
   mise-cli --json validate docs/examples/contracts/valid-recipe.json
   mise-cli --json validate docs/examples/contracts/valid-manifest.v2.json
   ```
   若遇常见错误（缺 `name`、非法时长、错误 `schema_version`），对照反例理解诊断：
   ```bash
   mise-cli --json validate docs/examples/contracts/invalid-missing-name.json
   mise-cli --json validate docs/examples/contracts/invalid-bad-duration.json
   mise-cli --json validate docs/examples/contracts/invalid-manifest-version.json
   ```
3. **打包为 `.mise` v2 归档并二次校验**：
   ```bash
   # 从 Schema.org JSON 文件或目录打包
   mise-cli --json pack ./recipes-dir --out ./cookbook.mise --name "My Cookbook" --license "CC0-1.0"
   mise-cli --json validate ./cookbook.mise

   # 或通过官方 CookLikeHOC 插件打包本地目录（严禁将无开源许可的第三方图文提交进公共仓库）
   mise-cli --json plugins list
   mise-cli --json plugins run cooklikehoc --source /path/to/CookLikeHOC --out ./cooklikehoc-local.mise
   mise-cli --json validate ./cooklikehoc-local.mise
   ```
4. **幂等导入本地 Mise 数据库（支持三态冲突保护）**：
   ```bash
   mise-cli --json import ./cookbook.mise
   mise-cli --json export --format bundle --out ./backup.mise
   ```
   重复导入同一外部来源时：未变更自动跳过、上游更新且本地未改则平滑更新、上游更新且本地已编辑则自动转为待审批 **`RecipeDraft`** 保护用户私房配方。

---

## 3. 工作流 B：通过 MCP `2026-07-28` 在审批守卫下安全协作

`mise-cli mcp` 将 `MiseKernelApp` 直接挂载至标准 **MCP `2026-07-28`**（支持 `stdio` 与 Streamable HTTP `/mcp`）：

```bash
# 模式 1：stdio（推荐用于 Claude Desktop / Cursor / Antigravity 本地接入）
mise-cli mcp --transport stdio --actor-id claude-chef --seed-starter

# 模式 2：Streamable HTTP /mcp（默认绑定 127.0.0.1 回环，可选 --bearer-token）
mise-cli mcp --transport http --bind 127.0.0.1:8787 --actor-id http-chef --seed-starter
```

### AI Agent 安全协作边界与 1.0 动作清单（ADR-0003 / ADR-0007）

- **允许外部 Agent 直接执行（只读观测 + 1.0 查询与建议）**：
  - 语义树观测资源：`resources/read`（`ironside://semantic/summary`、`ironside://semantic/tree`）；
  - 菜谱与契约只读动作：`mise.search_recipes`、`mise.scale_recipe`、`mise.validate_recipe_contract`、`mise.export_schema_org`、`mise.export_recipe_markdown`、`mise.export_recipe_bundle`、`mise.list_drafts`、`mise.list_plugins`、`mise.list_cook_logs`；
  - 1.0 家庭闭环与协同只读动作：
    - **家庭画像**：`mise.get_kitchen_profile`（读取默认人数、`dietary_tags` 忌口/过敏原与厨具偏好）；
    - **周计划**：`mise.list_meal_plan`、`mise.propose_weekly_meal_plan`（基于画像与库内菜谱生成只读排菜建议，不直接写入）；
    - **采购清单**：`mise.list_shopping_list`、`mise.export_shopping_list`；
    - **收件箱**：`mise.list_inbox_items`；
    - **局域网扫码同步**：`mise.validate_qr_sync_payload`（校验 `DeviceSyncSession` 二维码载荷合法性）。
- **允许外部 Agent 执行的唯一安全暂存写动作**：
  - `mise.propose_draft`：将新建菜谱、网页/OCR 抽取结果或 AI 改编方案写入待审 **`RecipeDraft`** 队列，绝不直接覆写正式菜谱库。
- **需要人工审批或 Default-Deny 的受控写动作**：
  - **人工审批（`PendingApproval`）**：`mise.accept_draft` 对外部 Agent 触发人工确认守卫；
  - **Default-Deny（仅人类/宿主应用可执行，外部 Agent 禁止直写）**：
    - 菜谱库直写：`mise.create_recipe`、`mise.update_recipe`、`mise.delete_recipe`、`mise.import_recipe_bundle`；
    - 家庭画像与模式直写：`mise.save_kitchen_profile`、`mise.skip_onboarding`、`mise.toggle_developer_mode`；
    - 周计划与采购清单直写：`mise.add_meal_plan_entry`、`mise.move_meal_plan_entry`、`mise.update_meal_plan_servings`、`mise.remove_meal_plan_entry`、`mise.start_cook_session_from_meal_plan`、`mise.generate_shopping_list`、`mise.toggle_shopping_item`、`mise.add_manual_shopping_item`、`mise.mark_pantry_staple`；
    - 收件箱与内置 AI 微工具直写：`mise.submit_inbox_item`（网页 JSON-LD 零 AI 直取 / 文本与 OCR 走 AI 抽取生成 `RecipeDraft`）、`mise.adapt_recipe_with_ai`、`mise.estimate_nutrition_with_ai`；
    - 跨设备同步直写：`mise.join_qr_sync_session`。

### 忌口/过敏原安全与审批铁律

在改编菜谱、规划本周晚饭或向用户提议新菜谱前，AI Agent 必须遵循以下安全顺序（保障家庭成员饮食安全并防止未经确认污染私房库）：

1. **先读画像**：调用 `mise.get_kitchen_profile` 获取 `KitchenProfile.dietary_tags`（如花生过敏、不吃香菜、少辣、儿童友好等）与默认家庭人数。
2. **严格规避或安全替换**：改编与排菜必须尊重 `dietary_tags`；若原菜谱包含命中忌口/过敏原的食材，必须移除或给出安全替代品，并在 `rationale` 中清晰说明替换原因与风险提示。
3. **强制经 `RecipeDraft` 审批**：任何新建或改编后的菜谱都必须通过 `mise.propose_draft` 暂存为 `RecipeDraft`，由用户在审阅页核对过敏原提示后亲自确认入库，严禁尝试绕过审批直接修改正式菜谱。

---

## References (Progressive Disclosure)

- 完整 MCP JSON-RPC `2026-07-28` 请求样例与打包脚本参考：[references/workflow-examples.md](references/workflow-examples.md)
- 公开规范文档与给小白的 AI 提示词：[docs/specs/recipe-bundle-public-spec.md](../../docs/specs/recipe-bundle-public-spec.md)
- 场景评估样例集：[evals/evals.json](evals/evals.json)
