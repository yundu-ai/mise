# 07: mise-cli 工具链与标准 MCP 2026-07-28 AI Agent 协议服务

**What to build:** 交付面向开发者、自动化脚本与外部 AI Agent 的 `mise-cli` 可执行工具（命名避开与 `jdx/mise` 的终端冲突）与标准 **MCP `2026-07-28`** 服务端。用户与 AI 可以在终端离线校验和打包 `.mise` 菜谱包、运行导入插件、读写本地菜谱库，也能一键启动 MCP 服务（stdio 与 Streamable HTTP `/mcp`），让 Claude Desktop、Cursor、Antigravity 等外部 Agent 在统一权限与 **RecipeDraft** 审批守卫下直接协作管理 Mise。

**Blocked by:** 02 — .mise RecipeBundle v2（含 Collection）与同源幂等/冲突转 RecipeDraft 导入；04 — MisePlugin 运行时接入与数据/能力扩展点（mise.importer / mise.transformer / mise.tool）

**Status:** ready-for-agent

- [ ] 提供独立 `mise-cli` 可执行工具，支持 `--json` 机器可读输出与清晰退出码，包含 `doctor`、`schema export`、`validate`、`pack`、`import`、`export` 与 `plugins list|run` 子命令。
- [ ] 基于 Ironside 协议层提供 `mise-cli mcp` 命令，支持标准 MCP `2026-07-28`（stdio 与 Streamable HTTP `/mcp`），暴露内核语义树观测与全量带 JSON Schema Draft 2020-12 的类型化 `Action`。
- [ ] 外部 AI Agent 通过 MCP 发起的菜谱创建/修改提议强制经过既有权限策略与 **RecipeDraft** / `Approval` 守卫，只读检索与计时器查询按策略放行。
- [ ] 通过 CLI 与 MCP 黑盒测试接缝完成端到端回归：导出 Schema → 校验合法与非法 `.mise` 包 → 调用参考插件打包并导入临时库 → 经 MCP 查询菜谱、触发 `RecipeDraft` 提议并验证未授权直写被拦截。
