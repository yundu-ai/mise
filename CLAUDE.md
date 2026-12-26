# Project Instructions

@AGENTS.md
@CONTEXT.md

> 若当前 Agent 不支持 `@file` 自动展开，请按顺序手动读取根目录 `AGENTS.md` → `CONTEXT.md` → `.agents/rules/` → 按需查阅 `docs/`。

## 🔴 核心红线（防呆备忘）

- **必须用简体中文回答所有问题。**

## Agent skills

### Issue tracker

Issue 与 spec 以 markdown 文件存放在本仓库 `.scratch/<feature>/` 下。See `docs/agents/issue-tracker.md`.

### Triage labels

使用 5 个默认角色标签（needs-triage / needs-info / ready-for-agent / ready-for-human / wontfix），记录在 issue 文件的 `Status:` 行。See `docs/agents/triage-labels.md`.

### Domain docs

Single-context：根目录 `GLOSSARY.md` + `docs/adr/`。See `docs/agents/domain.md`.

### Xcode tooling

Apple 平台（iOS / macOS）Xcode Skills 分档适配、Xcode CLI 与 `xcrun mcpbridge` 接入规范。See `docs/agents/xcode-tooling.md`.
