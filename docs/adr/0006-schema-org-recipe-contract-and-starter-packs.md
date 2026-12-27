# 以 Schema.org Recipe 与 JSON Schema Draft 2020-12 为权威食谱契约，并建立版权隔离的 StarterPack 装载机制

为了让外部菜谱库、普通用户自定义菜谱包与 AI Agent 生成的内容都遵循国际权威标准而非私有随意格式，我们决定采用**「对外权威标准契约 + 对内强类型同步模型」**双层设计：对外交换与校验以 **Schema.org `Recipe`（W3C JSON-LD）**、**ISO 8601 时长**与 **JSON Schema Draft 2020-12** 为单一权威契约基线，后续演进跟随官方规范升级；对内保留适合离线 HLC-LWW 同步与双态 `IngredientLine` 实时缩放的强类型领域模型，并补齐标准语义（新增 `NutritionProfile` 对齐 `NutritionInformation`，扩展 `RecipeBundleManifest` 以完整携带 `Collection`）。

同时，桌面端与移动端从内存示例态切至真实本地 SQLite 持久化，并引入通用的 **StarterPack（预置菜谱包）** 首次启动装载机制与幂等重复导入语义：按外部来源标识与内容指纹识别同源菜谱——未变更跳过，上游更新且本地未改动则平滑更新，上游更新但本地已被用户改动则生成 **RecipeDraft** 走人工审批，绝不静默覆写用户私房配方。

## Considered Options

- **自造私有 JSON/Markdown 菜谱格式**：短期实现省事，但缺乏长期演进依据，后续接入社区、浏览器抓取或不同 AI 模型时极易出现字段漂移与推倒重构。
- **直接将无开源许可证的第三方仓库（如 `CookLikeHOC`）图文打包进 Mise 仓库随 App 分发**：开箱即用成本最低，但存在明确的版权与上架合规风险；改为内置版权原创的轻量种子包，将 `CookLikeHOC` 等外部源通过导入插件按需构建为 `.gitignore` 排除的本地 `.mise` **RecipeBundle**。
- **重复导入时总是新建副本或直接覆盖本地菜谱**：前者会导致重复菜谱泛滥，后者违背 ADR-0002（本地拥有 + CoW Fork）会破坏用户自己调校好的私房配方。

## Consequences

- 必须维护版本化的机器可读 JSON Schema Draft 2020-12 契约文件，并在测试中同时验证 meta-schema 合规性与真实菜谱样本的往返序列化/导入回归。
- 面向不懂代码的用户，可直接提供公开规范文档与 Schema 文件，让用户将其连同菜谱素材丢给任意 AI Agent，一键生成并通过契约校验的 `.mise` 菜谱包。
- 本地 SQLite 需记录首次 StarterPack 初始化标记，确保用户主动清空预置菜谱后重启不会反复回填，同时保留随时手动导入或重置预置包的入口。
