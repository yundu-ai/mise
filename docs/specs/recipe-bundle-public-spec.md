# Mise 公开菜谱包规范（`.mise` RecipeBundle v2 与 Schema.org Recipe 权威契约）

> **给普通用户的一句话用法**：你不需要懂代码、JSON 或数据库。把本规范文档连同你收集的菜谱文字、笔记、图片或外部菜谱文件夹一起发给任意 AI Agent，并告诉它「按这份 Mise 公开菜谱包规范生成并用 `mise-cli validate` 验收 `.mise` 菜谱包」，就能一键得到可直接导入 Mise App 的规范菜谱包。

---

## 1. 权威标准基线与机器可读 Schema

Mise 不发明封闭私有格式，对外以国际权威标准作为单一契约基线，并提供离线可校验的 **JSON Schema Draft 2020-12** 文件：

| 契约类型 | 适用文件 | 权威 Schema 路径（单一真源） | Schema `$id` |
| :--- | :--- | :--- | :--- |
| **Schema.org `Recipe`（W3C JSON-LD）** | 单道菜谱交换文档（`.json` / `.jsonld`） | `docs/schemas/recipe.schema.json` | `https://mise.app/schemas/v2/recipe.schema.json` |
| **`.mise` `RecipeBundleManifest` v2** | `.mise` ZIP 归档内的 `manifest.json`（UTI `com.mise.recipe-bundle`） | `docs/schemas/bundle-manifest.v2.schema.json` | `https://mise.app/schemas/v2/bundle-manifest.v2.schema.json` |

你可以随时通过 `mise-cli` 离线导出完全一致的官方 Schema 副本：

```bash
mise-cli --json doctor
mise-cli --json schema export --out ./schemas
```

---

## 2. Schema.org `Recipe`（JSON-LD）字段映射规则

单道菜谱推荐使用标准 Schema.org `Recipe` JSON-LD，Mise 与 `mise-cli` 支持双向无损映射：

| Schema.org 字段 | 必填 | Mise 领域映射 | 格式与约束说明 |
| :--- | :---: | :--- | :--- |
| `@context` | 是 | 标准 JSON-LD 上下文 | `"https://schema.org"`（或包含该 URL 的数组） |
| `@type` | 是 | 实体类型 | `"Recipe"`（或包含 `"Recipe"` 的数组） |
| `name` | 是 | `Recipe.title` | 非空字符串 |
| `description` | 否 | `Recipe.subtitle` | 简短菜品简介 |
| `identifier` | 否 | `RecipeOrigin::Imported.source_recipe_id` | 稳定外部标识，用于重复导入时幂等去重与更新追踪 |
| `recipeYield` | 否 | `Recipe.base_servings` | 正数或含正数字符串（如 `4`、`"4 servings"`、`"2人份"`），缺省为 `2.0` |
| `prepTime` / `cookTime` / `totalTime` | 否 | `prep_duration_secs` / `cook_duration_secs` / `total_duration_secs` | **严格 ISO 8601 Duration**（如 `PT15M`、`PT1H30M`、`PT45S`），拒绝 `"15 minutes"` 或 `"PT0S"` |
| `recipeCategory` | 否 | `Collection`（多对多合集） | 字符串（支持逗号分隔）或字符串数组；导入时按名称自动去重归类 |
| `recipeIngredient` | 否 | 双态 `IngredientLine` | 支持 `[分组] 数量 单位 食材名 (备注)` 与中英文用量；**仅含精确正数 `quantity` 的条目参与份量缩放**，无数值行（如 `盐 适量`、`葱花 (少许)`）保持非数值态 |
| `recipeInstructions` | 否 | `CookStep` 列表 | 兼容纯文本、字符串数组、`HowToStep`（`performTime` / `totalTime` 映射至 `suggested_duration_secs`）与 `HowToSection` |
| `nutrition` (`NutritionInformation`) | 否 | `NutritionProfile` | `servingSize`、`calories`（`kcal`，支持 `kJ` 自动换算）、`proteinContent`（`g`）、`fatContent`（`g`）、`carbohydrateContent`（`g`）、`sodiumContent`（`mg`），数值必须 `>= 0` |
| `image` | 否 | `MediaAsset` / 外部图引用 | 支持字符串、`ImageObject` 或数组；打包进 `.mise` 时统一规范化为 `media/<sha256>` |

---

## 3. `.mise` v2 `RecipeBundle` 归档布局与安全规则

`.mise`（UTI `com.mise.recipe-bundle`）是标准 PKZIP 归档文件，采用扁平可审计结构：

```text
my-cookbook.mise (PKZIP)
├── manifest.json                 # schema_version = 2，须通过 bundle-manifest.v2.schema.json 校验
└── media/
    ├── <64位小写hex SHA-256>     # 规范化后的 PNG/JPEG 二进制（长边 <= 2048px）
    └── <64位小写hex SHA-256>
```

### 3.1 图片与 `Collection` 规则

- **图片规范化与内容寻址**：每张本地图片在打包前按长边 `<= 2048px` 等比缩放并编码为 PNG/JPEG，以文件字节的 64 位小写 SHA-256 哈希作为 `MediaId`，存放在 `media/<sha256>`；相同图片自动去重，不将图片以 BLOB 写入 SQLite。
- **`Collection` 合集还原**：`manifest.json` 顶层的 `collections` 数组记录合集清单，每道 `Recipe` 通过 `collection_ids` 关联。导入时按名称去重还原并保留原有分组结构（兼容旧版 `schema_version = 1` 无 `collections` 包的向后兼容读取）。
- **落库前原子安全校验**：导入前会完整校验 ZIP 路径（拒绝 `..`、绝对路径、反斜杠与空字节）、Local Header + Central Directory CRC-32、Draft 2020-12 契约以及所有 `media/<sha256>` 的真实哈希，任何一项不通过都会在写入数据库之前中止。

### 3.2 同源幂等导入与私房改动保护（三态规则）

当再次导入同一外部来源（相同 `source_label` + `source_recipe_id`）的更新菜谱包时，Mise 自动按内容指纹执行三态保护：

1. **内容指纹未变**：幂等跳过，绝不产生重复菜谱。
2. **上游已更新且本地未改过**：平滑原地更新配方、营养成分、时长与合集关联。
3. **上游已更新且本地已被用户改过**：绝不静默覆盖你的私房配方，自动生成一条待审批 **`RecipeDraft`** 供你在 App 中对比确认。

---

## 4. 合法正例与常见错误反例（全部经过 `mise-cli validate` 自动验收）

本仓库提供可直接运行的标准正反例文件：

- **合法正例 1（Schema.org `Recipe` JSON-LD）**：`docs/examples/contracts/valid-recipe.json`
- **合法正例 2（`.mise` v2 `manifest.json`）**：`docs/examples/contracts/valid-manifest.v2.json`
- **错误反例 1（缺失必填 `name`）**：`docs/examples/contracts/invalid-missing-name.json`
- **错误反例 2（非法非 ISO 8601 时长 `"15 minutes"` / `"PT0S"`）**：`docs/examples/contracts/invalid-bad-duration.json`
- **错误反例 3（错误 `schema_version: 99` 与负数份量/热量）**：`docs/examples/contracts/invalid-manifest-version.json`

### 复制即用验收与打包命令

```bash
# 1. 校验合法正例（返回退出码 0，JSON 中 ok: true）
mise-cli --json validate docs/examples/contracts/valid-recipe.json
mise-cli --json validate docs/examples/contracts/valid-manifest.v2.json

# 2. 校验错误反例（返回退出码 5，并输出结构化诊断错误）
mise-cli --json validate docs/examples/contracts/invalid-missing-name.json
mise-cli --json validate docs/examples/contracts/invalid-bad-duration.json
mise-cli --json validate docs/examples/contracts/invalid-manifest-version.json

# 3. 将 Schema.org JSON 目录（或单文件）打包为 .mise v2 并验收
mise-cli --json pack docs/examples/contracts/valid-recipe.json --out ./sample.mise --name "My Cookbook"
mise-cli --json validate ./sample.mise

# 4. 使用官方 CookLikeHOC 插件将本地目录打包为 .mise v2（产物仅本地自用，不提交公共仓库）
mise-cli --json plugins list
mise-cli --json plugins run cooklikehoc --source /path/to/CookLikeHOC --out ./local-hoc.mise
mise-cli --json validate ./local-hoc.mise

# 5. 导入本地 Mise 数据库与按需导出
mise-cli --json import ./sample.mise
mise-cli --json export --format bundle --out ./backup.mise
mise-cli --json export --format markdown --out ./cookbook.md
```

Markdown 导出默认将本地菜谱写入同一个 UTF-8 文本文件。加上 `--recipe-id <UUID>` 可只导出一道菜。文件保留标题、份数、食材、步骤与建议计时。需要媒体与合集时请使用 `.mise` 包。

通过 MCP 调用只读操作 `mise.export_recipe_markdown` 时，传入从 `mise.search_recipes` 取得的 `recipe_id`。返回值包含 `recipe_id` 和 `markdown` 字符串，操作本身不会写入文件。

---

## 5. 直接把本文档交给任意 AI Agent 的零门槛提示词

如果你不懂技术，只需把本文件与你的菜谱素材（文字、截图、网页或文件夹）一起发给任意 AI，复制下面这段话即可：

```text
请严格按照我附上的《Mise 公开菜谱包规范》（docs/specs/recipe-bundle-public-spec.md）以及官方 JSON Schema Draft 2020-12 契约（docs/schemas/recipe.schema.json 与 docs/schemas/bundle-manifest.v2.schema.json），把我提供的菜谱整理为标准 Schema.org Recipe JSON-LD 文件：
1. 每道菜谱都包含合法的 @context、@type、name、recipeYield、ISO 8601 格式的 prepTime/cookTime/totalTime、recipeCategory（对应 Collection）、双态 recipeIngredient（精确数值与非数值备注分离）、带可选 performTime 的 HowToStep 以及可选 NutritionInformation；
2. 若当前环境安装了 mise-cli，请依次运行 `mise-cli --json validate`、`mise-cli --json pack --out cookbook.mise` 与 `mise-cli --json validate cookbook.mise`，直到退出码为 0 且 0 错误再交付给我。
```
