---
name: mise-recipes
description: Mise 权威菜谱包制作与 AI 协作套件。按 Schema.org Recipe (JSON-LD) 与 .mise RecipeBundle v2 (JSON Schema Draft 2020-12) 标准生成、校验、打包和导入菜谱包，或通过标准 MCP 2026-07-28（stdio / Streamable HTTP /mcp）在 RecipeDraft 审批守卫下安全操作 Mise 菜谱库。
license: MITNC-1.1
compatibility: Offline local CLI (`mise-cli`) with zero remote credentials required. Supports stdio and loopback Streamable HTTP `/mcp` for MCP 2026-07-28 clients.
metadata:
  author: mise
  version: "2.0.0"
  mcp_protocol: "2026-07-28"
  spec: agentskills.io/specification
---

# Mise Recipes & Agent Collaboration (`mise-recipes`)

> **单一契约真源**：
> - 公开规范文档：[docs/specs/recipe-bundle-public-spec.md](../../docs/specs/recipe-bundle-public-spec.md)
> - Schema.org `Recipe` 契约：[docs/schemas/recipe.schema.json](../../docs/schemas/recipe.schema.json)
> - `.mise` v2 清单契约：[docs/schemas/bundle-manifest.v2.schema.json](../../docs/schemas/bundle-manifest.v2.schema.json)

本 Skill 覆盖普通用户与 AI Agent 使用 Mise 的两条核心工作流：**工作流 A（制作并验收 `.mise` 菜谱包）** 与 **工作流 B（通过 MCP `2026-07-28` 安全协作操作 Mise）**。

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

1. **按 Schema.org `Recipe`（W3C JSON-LD）生成结构化菜谱文件**（对照 `docs/schemas/recipe.schema.json` 与正例 `docs/examples/contracts/valid-recipe.json`）：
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

### AI Agent 安全协作边界（ADR-0003 / ADR-0007）

- **允许直接执行**：
  - 语义树观测资源读取：`resources/read`（`ironside://semantic/summary`、`ironside://semantic/tree`）；
  - 只读查询与校验动作：`mise.search_recipes`、`mise.scale_recipe`、`mise.validate_recipe_contract`、`mise.export_schema_org`、`mise.export_recipe_bundle`、`mise.list_drafts`、`mise.list_plugins`、`mise.list_cook_logs`；
  - 暂存修改或新建提议：`mise.propose_draft`（写入待审 **`RecipeDraft`** 队列，绝不直接覆写正式菜谱）。
- **需要人类审批或默认拒绝**：
  - `mise.accept_draft` 对外部 Agent 触发人工审批（`PendingApproval`）；
  - 直接修改或删除正式库的写操作（如 `mise.create_recipe`、`mise.update_recipe`、`mise.delete_recipe`、`mise.import_recipe_bundle`）受 Default-Deny 策略拒绝，确保私房菜谱库绝对安全。

---

## References (Progressive Disclosure)

- 完整 MCP JSON-RPC `2026-07-28` 请求样例与打包脚本参考：[references/workflow-examples.md](references/workflow-examples.md)
- 公开规范文档与给小白的 AI 提示词：[docs/specs/recipe-bundle-public-spec.md](../../docs/specs/recipe-bundle-public-spec.md)
