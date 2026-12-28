<!-- HIGHEST PRIORITY RULE -->

## 🔴 语言规则（最高优先级）

**必须用简体中文回答所有问题，无例外。**

- 代码注释可以用英文
- 所有解释、分析、建议必须是中文
- 即使用户用英文提问，也用中文回答

## 🔴 文件组织、命名与模块化硬规范（最高优先级红线）

**所有 `crates/*/src/**/*.rs`、`apps/**/src/**/*.rs` 与 `tools/**/src/**/*.rs` 的新建、拆分与重构必须严格遵守以下硬性红线（完整细则见 `.agents/rules/mise-architecture.md` 第 2 节）：**

1. **严格 ≤ 500 行**：任何手写生产源文件严禁超过 500 行；逼近或超过时必须按「高内聚、低耦合」拆为同功能子目录模块。
2. **零 `A/A.rs` 模块套娃**：严禁子文件与父目录同名或使用 `#[allow(clippy::module_inception)]`（同时避免 crate 根目录下再套同名子目录）。
3. **禁止重复父目录前缀/后缀**：子文件只描述当前目录上下文中的职责角色（如 `pickers/{color,date}.rs`，严禁 `pickers/color_picker.rs`）。
4. **领域子目录收敛、禁止同前缀平铺**：同一职责的多文件必须收敛进独立子目录（`<module>/mod.rs` + 子文件），严禁在父目录平铺多个同前缀文件（如 `gesture.rs` + `gesture_arena/` 应收敛为 `gesture/{mod,recognizer,arena,physics,tests}.rs`）。
5. **测试归位、严禁 `#[path = "..."]`**：子目录模块的单元测试统一放进该子目录内部的 `tests.rs`；仅单文件模块的伴生测试命名为同级 `<file>_tests.rs`；避免在接近 400 行的生产文件末尾继续堆积内联 `#[cfg(test)] mod tests`；全仓严禁 `#[path = "..."]`。
6. **规则与技能单一真源**：仓库规则放 `.agents/rules/*.md`（软链至 `.claude/rules/`）；公开 Skills 放 `skills/<name>/`（软链至 `.agents/skills` 与 `.claude/skills`）。

> 每次修改完 `crates/` 代码，提交前必须核查行数与结构红线（`<= 500` 行、零 `module_inception`、零 `#[path]`）。

## 🧭 新 Session 启动流程（跨 Agent 统一协议）

无论使用哪款 Coding Agent（Antigravity、Claude Code、Codex、Cursor 等），开启新会话后按以下顺序建立上下文：

1. **`AGENTS.md`**（本文件）：先遵守语言红线与通用编码行为准则。
2. **`CONTEXT.md`**：必读，快速获取 Mise 五层单向跨端架构（`crates/` + `apps/` + `platforms/` + `tools/`）、当前进度与质量门禁。
3. **`.agents/rules/`**：改任何 `crates/`、`apps/`、`platforms/` 或 `tools/` 代码前必读 `.agents/rules/mise-architecture.md`。
4. **`docs/`（按需下钻，禁止全量盲读）**：核对术语看 `GLOSSARY.md`，涉及架构设计查 `docs/adr/`（`0001`–`0010`），核对 V1 需求看 `docs/specs/v1-mise-foundation.md`。
5. **会话收尾沉淀**：凡产出重要架构决策（新 ADR）、核心功能落地、平台能力状态升级、红线或门禁变化等关键里程碑时，务必在收尾前评估并同步更新 `CONTEXT.md`，确保跨 Session / 跨 Agent 不丢上下文。

# AGENTS.md

Guidance for agents working in this repository.

## AI agent 行为准则

# [CLAUDE.md](https://github.com/forrestchang/andrej-karpathy-skills/blob/main/CLAUDE.md)

Behavioral guidelines to reduce common LLM coding mistakes. Merge with project-specific instructions as needed.

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:

- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:

- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:

- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:

- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:

```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

---

**These guidelines are working if:** fewer unnecessary changes in diffs, fewer rewrites due to overcomplication, and clarifying questions come before implementation rather than after mistakes.

> ⚠️ Reminder: Always respond in Simplified Chinese.
