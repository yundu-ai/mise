# 08: 面向小白与 AI Agent 的公开菜谱包规范文档与 Mise Skill

**What to build:** 让完全不懂代码和数据库的普通用户也能零门槛制作合规菜谱包并让 AI 协作操作 Mise。发布一份自包含的公开菜谱包规范文档（附标准 JSON Schema 2020-12 与正反示例）及可安装的公开 **Mise Skill**——用户只需把规范文档或 Skill 连同自己的菜谱文字、截图或外部仓库丢给任意 AI Agent，AI 就能自动按权威标准生成并通过 `mise-cli validate` 验收的 `.mise` 菜谱包，或通过 MCP `2026-07-28` 直接与 Mise 协同工作。

**Blocked by:** 05 — 首个官方参考插件：CookLikeHOC 确定性导入器与本地 .mise 打包闭环；07 — mise-cli 工具链与标准 MCP 2026-07-28 AI Agent 协议服务

**Status:** ready-for-agent

- [ ] 编写面向普通用户与 AI 投喂的公开菜谱包规范文档，清晰说明 Schema.org `Recipe` 字段映射、`.mise` v2 归档结构、图片与 **Collection** 规则、常见错误反例以及「直接把本文档交给 AI 的使用指引」。
- [ ] 发布符合规范、结构清晰的公开 **Mise Skill**，覆盖「按权威标准生成并调用 `mise-cli validate` / `pack` 验收 `.mise` 包」与「通过 `mise-cli mcp` 在审批守卫下安全操作 Mise」两条核心工作流。
- [ ] 文档与 Skill 中引用的每个 Schema 路径、命令参数、正例与反例均经过 `mise-cli validate` 自动化回归验证，确保文档与实现零漂移。
- [ ] 同步更新 `CONTEXT.md` 收尾记录本阶段里程碑与公开入口位置。
