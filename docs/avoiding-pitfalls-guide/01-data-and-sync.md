# 01 · 数据契约、持久化与跨端同步

本章记录菜谱模型、食材解析、购物清单、媒体存储、本地 SQLite 事务与 CloudKit / HLC-LWW 增量同步中的真实故障与契约约束。

### DATA-01 · 修改 CookStep 文案按文本匹配旧步骤，静默清空计时与关联食材
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2ca9c-b184-7f31-806d-5be0a8588c9c, magent:01a2caa0-ea5b-7cf0-aa2d-ef852ea52c52
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-01

1. **现象与上下文**：编辑已有菜谱时若微调某个 `CookStep` 的文字说明，保存后该步骤原有的建议计时时长（`suggested_duration_secs`）与关联食材（`ingredient_ids`）被静默丢失。
2. **排查过程**：对抗性验证器核查 `crates/features/src/state/editor.rs:56-68` 发现，`EditRecipeForm::preview` 使用 `old.iter().position(|s| s.instruction == line)` 按展示文案匹配旧步骤；一旦文字修改即命中失败并调用 `CookStep::new(line, pos)` 重建新步骤，同时当时 `views/editor.rs` 也缺少结构化行编辑界面。
3. **方案与取舍**：拆分 `crates/features/src/views/editor/{mod,rows}.rs` 补齐结构化食材与步骤行编辑器，并在 `state/editor.rs` 实现 `parse_steps_preserving`（精确文本匹配优先，未命中时按原位置索引回退），保留 `id`、`suggested_duration_secs`、`ingredient_ids` 与 `media_id`。
4. **解决结果、验证与预防**：在 `crates/features/tests/editor.rs` 新增 `editing_cook_step_instruction_preserves_duration_and_ingredient_links_across_reopen` 并通过 SQLite 重开持久化验证（3/3 通过）。后续表单与结构化实体双向同步必须以稳定 ID 或位置回退保留元数据，严禁仅靠可变展示文本作唯一匹配键。

### DATA-02 · ShoppingList 导出丢失来源菜名，且纯加工备注漏标缺量
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` codex:01a2c5d8-4174-7543-97e0-2704b769441c
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-02

1. **现象与上下文**：对照发布规格审查 `crates/core/src/shopping/mod.rs:219-260` 发现，`format_shopping_list_text` 与 `shopping_list_reminder_items` 仅调用 `a.display_compact()`，丢失了 `source_recipes`（来源菜名）；且仅有加工备注（如「切片」）而无数值的食材未输出 `quantity unspecified` 缺量标识，而 `crates/kernel/tests/shopping.rs` 只断言条数未校验导出文本。
2. **排查过程**：先在 `crates/core/src/shopping/tests.rs` 写入 `exports_trace_amounts_and_distinguish_preparation_from_quantity` 复现失败，输出 `- 姜: 切片`（缺菜名与缺量提示）。
3. **方案与取舍**：在 `crates/core/src/shopping/mod.rs` 新增共享 `export_amounts` 辅助函数，区分 `crate::ingredient::is_qualitative_amount`（「少许」等定性用量）与纯加工备注，并拼接 `source_recipes.join(" / ")`。
4. **解决结果、验证与预防**：`mise-core` 11 项单元测试全部通过。导出格式与 UI 展示应共用同一套用量/来源语义判定，测试必须断言最终导出文本内容。

### DATA-03 · 大小写别名误并入常备项且跨单位缩量丢勾选，视图层硬编码 248.0
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c9aa-6652-7711-9cdb-27c71416f6ad
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-03

1. **现象与上下文**：内核接受了将 `green onions` 合入常备项 `Scallions`（大小写差异绕过常备保护）；排餐缩量时若显示单位跨 `kg/g` 或 `L/ml` 切换，已勾选状态被误清除；此外 `crates/features/src/views/capture_sync/sync.rs:10-11` 拆分模块时遗留 `width: Some(248.0)` 硬编码违反设计令牌门禁。
2. **排查过程**：对比确认 UI 购物行与内核对 `merge_target` 判定未共用规范化逻辑，且缩量比较未折算基础量纲。
3. **方案与取舍**：将别名合并目标与缩量勾选保留判定下沉至 `mise-core`（共用 `merge_target` 与 `normalize_ingredient_key`），缩量跨 `kg/g`、`L/ml` 保留勾选、增量时清除；消除 `248.0` 硬编码。
4. **解决结果、验证与预防**：两项新增回归均先红后绿，`mise-kernel --test shopping` 7 项全通过且 `mdsg` 设计审计通过。

### DATA-04 · 外部菜谱解析遗漏无标题「第一步：」、text_paste 臆造食材与 JSON-LD @graph
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2ca6a-7a9a-74e1-8fd3-06f827c1fc17
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-04

1. **现象与上下文**：内核测试 `k1_inbox_isolates_sources_and_drafts_and_requires_explicit_approval` 报错 `source_saved must never fabricate ingredients for text_paste`；25 样本外部收录压测中 `S08`（小红书中文数词与第N步）与 `S10`（WordPress JSON-LD）失败，`Recipe` 停留在 `Incomplete` 且 `steps: []`。
2. **排查过程**：`crates/kernel/src/actions/inbox/parse.rs` 在 `Section::Ingredients` 状态下依赖显式「做法：」标题切换，导致 `第一步：`、`第二步：放入手撕包菜大火翻炒` 被误收为食材；`crates/core/src/inbox.rs` 的 `extract_json_ld_recipe_from_html` 仅识别顶层 `"@type": "Recipe"`，未解包 `@graph` 或 `"@type": ["Recipe"]`。
3. **方案与取舍**：在 `Section::Ingredients` 分支增加 `strip_explicit_step_marker(line).is_some()` 自动切入 `Section::Steps` 并清空分组；在 `inbox.rs` 补齐 `@graph` 与数组类型规范化；严守 `source_saved` 零臆造契约。
4. **解决结果、验证与预防**：复跑 `external_25_sample_recipe_inbox_benchmark_meets_adr_0014_threshold` 25/25 通过（零补录可用率 60.0%、轻度补录 84.0%、零跨草稿污染）。

### DATA-05 · 分享面板单独传入的 source_url 未写入草稿来源快照
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c5cd-9f1d-7101-9f6a-4f98e4229d5f
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-05

1. **现象与上下文**：`crates/features` 测试 `u1_retry_keeps_original_url_and_structured_payload_together` 在 `household.rs:157` 断言失败（`left: 0, right: 1`）：通过 `submit_inbox_item(ShareSheet, "花生汤", Some("https://example.org/nut"))` 提交后，UI 状态 `s.sources[&draft.id]` 中找不到来源网址。
2. **排查过程**：检查 `crates/runtime/src/snapshot.rs:89` 发现构建 `snap.sources` 时仅写入 `item.raw_payload`，忽略了独立字段 `item.source_url`。
3. **方案与取舍**：在 `snapshot.rs` 投影 `sources` 时合并保留 `item.raw_payload` 与 `item.source_url`。
4. **解决结果、验证与预防**：重新编译 `mise-runtime` 与 `mise-features` 后，33/33 界面单测全部通过。任何 `InboxItem` 投影或草稿重开逻辑必须同时校验 `raw_payload` 与 `source_url`。

### DATA-06 · CookLikeHOC 低清小图强填固定高度卡片导致拉伸模糊，且内置示例图硬编码错配
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` codex:01a2bf8c-a0fa-7271-bbeb-3f7217e09e63
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-06

1. **现象与上下文**：用户连续反馈「菜谱图片看起来都被拉伸了」「预览图太糊了」，且预览中「虾滑馄饨配的却是三文鱼示例图」。
2. **排查过程**：统计发现 CookLikeHOC 导入的 177 张图片中有 175 张宽度不足 300 像素（如三色虾仁仅 `180×157`），铺满 ~1100px 宽卡片必然发糊且按固定高度强行拉伸；同时列表和详情未优先读取 `cover_media_id` 二进制而回退到了硬编码示例图。
3. **方案与取舍**：统一 4:3 等比 `resize_to_fill` 居中裁切并预留占位高度；高清图保留大图展示，低清导入小图改用紧凑菜谱行；首批按需解码 10 张，滚动到倒数第 2 张时增量加载。
4. **解决结果、验证与预防**：经 iPhone 模拟器多轮截图与连续下滑手势验证，消除了拉伸、糊图与错图问题。外部导入媒体必须按实际像素尺寸分级排版。

### DATA-07 · CloudKitSyncTransport 按字段覆盖云记录、丢弃 saveResults 且未拉取全部分页
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c5cd-6774-7be0-ac15-4a328c350838
- 📎 excerpt: [evidence.gz](./evidence.gz) → DATA-07

1. **现象与上下文**：审查 `platforms/apple/MiseAppleKit/Sources/MiseAppleKit/Sync/CloudKitSyncTransport.swift` 发现，旧版推送使用 `"\(op.entityKind):\(op.entityId):\(op.field)"` 作为 `recordName`，离线写入会直接覆盖另一设备的更新 HLC 记录；`modifyRecordZones` / `modifyRecords` 丢弃了 `saveResults`；拉取也未循环处理 `moreComing`。
2. **排查过程**：对照 HLC-LWW 同步契约（ADR-0004）逐行核对推/拉路径，确认部分失败时会误清本地 outbox，多分页数据会被截断。
3. **方案与取舍**：改用 `MiseSyncFieldOpDTO` 规范化 JSON 的 SHA-256 作为不可变变更 `recordName`（每 100 条分批），逐条检查 `saveResults[record.recordID]?.get()` 成功后再返回回执，并在 `recordZoneChanges` 中 `while true` 循环直至 `moreComing == false`。
4. **解决结果、验证与预防**：`swift build --package-path platforms/apple/MiseAppleKit` 与两项隔离桥接测试通过（含并发修改保留与未配置容器失败路径）。

### DB-01 · 排餐与采购重算分两次写入导致半次落盘、清空已勾选，且手动保存菜谱漏写 outbox
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c0bf-4d37-7750-80fb-5a64c5ecfe92
- 📎 excerpt: [evidence.gz](./evidence.gz) → DB-01

1. **现象与上下文**：排餐变更与采购清单重建分两次独立写入，第二次失败时错误被忽略，重建还会清空用户已勾选的采购项；手动保存菜谱时未写入同步 outbox 记录。
2. **排查过程**：追踪 SQLite 持久化路径确认两步写入未包进同一事务，且手写菜谱路径遗漏 outbox 入队。
3. **方案与取舍**：将排餐写入、采购清单重算与同步队列写入合并进同一个 SQLite `SAVEPOINT` 事务，保留用量未变项的勾选状态；补齐手动保存菜谱的 outbox 记录。
4. **解决结果、验证与预防**：通过 SQLite 触发器强制采购写入失败，验证排餐与同步队列一并原子回滚；双独立数据库往返同步验证新菜谱、排餐与勾选状态均可正确传回。

### DB-02 · 排餐自动重算采购清单硬编码 (None, None)，丢弃选定日期范围与「仅本次补买」状态
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c3e4-defa-74d0-a878-07fe78555cc6, codex:01a2c5d8-4174-7543-97e0-2704b769441c
- 📎 excerpt: [evidence.gz](./evidence.gz) → DB-02

1. **现象与上下文**：用户按本周日期范围生成购物清单并将常备项标记为「仅本次补买」后，只要修改任一排餐或菜谱，历史晚餐就会重新混入清单，临时补买项也会再次隐藏。
2. **排查过程**：`rg 'shopping::rebuild' crates` 定位到 `meal_plan.rs`、`recipes.rs`、`drafts.rs` 等 7 处自动重算调用全部硬编码传入 `(None, None)`，未读取 `app_meta["shopping_range"]`；在 `crates/kernel/tests/shopping.rs` 新增 `automatic_refresh_keeps_selected_range_and_one_time_restock` 复现出 1 项清单变成 2 项（`left: 2, right: 1`）。
3. **方案与取舍**：让自动重算沿用已保存的 `shopping_range` 与一次性补买状态，仅在用户主动触发生成下一张清单（`mise.generate_shopping_list`）时再恢复常备偏好。
4. **解决结果、验证与预防**：修复后 `crates/kernel/tests/shopping.rs` 5 项独立契约测试全部通过。副作用触发的增量 `rebuild` 必须继承用户最后一次显式选择的上下文参数。

### DB-03 · 采购日期范围未随同步协议下发，接收端重启重算混入历史排餐多算鸡蛋
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c9aa-4863-7b51-917a-52c60ce3f414
- 📎 excerpt: [evidence.gz](./evidence.gz) → DB-03

1. **现象与上下文**：双端同步后，手机端重启并把当餐改为 4 人份，采购清单却显示 6 个鸡蛋，多出的 2 个来自历史排餐。
2. **排查过程**：用两个独立 SQLite 数据库复现确认，发送端选择的采购日期范围（`shopping_range`）未纳入同步协议，接收端重启重算时把历史日期的排餐一并纳入汇总。
3. **方案与取舍**：将起止日期作为一个整体实体纳入现有同步机制，并在旧库首次打开时一次性补录已有范围（不覆盖其他设备明确选择的日期）；同步两端需升级支持新字段。
4. **解决结果、验证与预防**：双库测试先复现 6 个鸡蛋误计，修复后收敛为 4 个；`date_range`、`shopping`、`sync` 共 12 项 Release 测试全部通过。
