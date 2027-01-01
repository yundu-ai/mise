# Project Instructions

@AGENTS.md
@CONTEXT.md

> 若当前 Agent 不支持 `@file` 自动展开，请按顺序手动读取根目录 `AGENTS.md` → `CONTEXT.md` → `.agents/rules/` → 按需查阅 `docs/`。

## 🔴 核心红线（防呆备忘）

- **必须用简体中文回答所有问题。**

## 工作流与文档索引

### Issue 与 Spec 约定

- **活跃冲刺**：当前进行中的 spec、issues 与实测证据存放在 `.scratch/<feature>/` 下（冲刺完成后沉淀核心结论至 `CONTEXT.md` 与 `docs/`，避免堆积过期草稿）。
- **状态标签**：issue 文件的 `**Status:**` 行使用 `needs-triage` / `needs-info` / `ready-for-agent` / `ready-for-human` / `done` / `wontfix`。

### 领域与架构真源

- 术语单一真源：`GLOSSARY.md`
- 架构决策记录：`docs/adr/`（`0001`–`0014`）
- 产品战略、公开契约与历史规格：`docs/specs/`；时间点评审与演练快照：`docs/reviews/`

### Agent 工具链适配清单

- 产品管理与家庭试用访谈：`docs/agents/pm-skills.md`
- Android 真机调试与 NDK 工具链（按 ADR-0014 当前冻结新功能，仅维护既有回归路径）：`docs/agents/android-tooling.md`
