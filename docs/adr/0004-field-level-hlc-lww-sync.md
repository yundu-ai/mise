# 离线同步采用字段级 HLC-LWW 与列表项 UUID 独立合并

Mise 的个人菜谱库采用 Local-First SQLite + 跨设备增量同步，用户可能在断网状态下于不同设备并发修改同一份菜谱。我们决定在 Rust 内核中采用基于混合逻辑时钟（HLC）的字段级 Last-Write-Wins（LWW），并对 `IngredientLine` 与 `CookStep` 赋予稳定 UUID 实现列表项级独立合并，而 `CookLog` 采用只增不冲突模型。

## Considered Options

- **整条菜谱级 LWW + 自动生成冲突副本**：实现最简单，但极易因为同时修改不同字段（例如一端改食材、一端改步骤）产生大量需要用户手动清理的重复菜谱。
- **全文字符级 CRDT（如 Yjs / Automerge 文本序列）**：可实现多端同句并发协同编辑，但单人/家庭菜谱极少出现同时编辑同一句正文的高频冲突，引入重型文本 CRDT 会显著增加存储体积、序列化成本与调试复杂度。

## Consequences

- `IngredientLine`、`CookStep` 等子项必须始终持有不可变稳定 UUID，排序采用小数/分数索引（Fractional Indexing）或显式序列冲突规则。
- 仅当两台设备离线并发修改同一条记录的同一个原子字段时，才会按 HLC 时间戳取较新值，覆盖风险被压缩到极小范围。
