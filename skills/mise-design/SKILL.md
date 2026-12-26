---
name: mise-design
description: Mise 跨端 UI 设计系统（Apple HIG + Apple Fluid Interfaces + Material Design 3 响应式断点）与多端视觉验收工作流。新建或修改 Mise 前端/UI 页面、组件、Design Tokens、排版、动效或布局时使用；配套符合 clig.dev 与 cli-creator 的可组合离线 CLI `mdsg`（doctor / tokens / screens / audit / screenshots / check / raw）与截图自动修正闭环。
license: MITNC-1.1
compatibility: Offline local CLI requiring Rust cargo and Python 3 standard library. No network access or credentials required.
metadata:
  author: mise
  version: "0.3.0"
  design-system: apple-hig-fluid-m3
  spec: agentskills.io/specification
---

# Mise Design (`mise-design`)

> **唯一设计真源**：[docs/designs/DESIGN.md](../../docs/designs/DESIGN.md) 与 [crates/app/src/theme/](../../crates/app/src/theme/mod.rs)。
> 本 Skill 按未来 Agent 实际执行顺序组织；CLI 遵循 `clig.dev`（默认人类可读、TTY/`NO_COLOR` 感知、诊断走 `stderr`、`--json` 纯数据走 `stdout`、语义化退出码）与 `cli-creator`（`noun + verb` 可组合原语）。

---

## 1. Verify CLI & Run `doctor` First

优先使用已安装到 PATH 的 `mdsg`（通过 `make -C skills/mise-design install-local` 安装到 `~/.local/bin/mdsg`），也可直接调用脚本路径：

```bash
command -v mdsg || test -x skills/mise-design/scripts/mdsg
skills/mise-design/scripts/mdsg --json doctor
```

离线模式免鉴权（`auth_required: false`）。从外部目录运行时，追加 `--repo /path/to/mise` 或设置 `MISE_REPO_ROOT`。

## 2. Discover Screens & Design Tokens Before Editing

修改 UI 前，先阅读 `docs/designs/DESIGN.md`，并用只读发现命令查询页面 Canonical Layout 与已注册 Tokens（支持 `--category`、`--limit` 与精确 `tokens get`）：

```bash
skills/mise-design/scripts/mdsg --json screens list
skills/mise-design/scripts/mdsg --json tokens list --category space
skills/mise-design/scripts/mdsg --json tokens get Typography::DISPLAY
```

**编码硬约束（严禁违反）**：
- 禁止在 `crates/app/src/` 视图代码中硬编码 `Color::rgb`、`font_size`、`corner_radius`、`gap`、`Insets`、`line_height` 数值字面量。
- 交互控件高度 `>= 44pt`（厨房主按钮 `>= 48pt`），并在 `pressed`（pointer-down）瞬间触发 `Motion::PRESS_SCALE (0.97)` 反馈。
- 禁止向用户界面暴露 `.native` 等内部实现术语；使用直接具体的用户标签。

## 3. Run Deterministic Static Audit (`audit run`)

完成代码编辑后，先跑静态审计确保 0 违规（有违规返回退出码 `5`）：

```bash
skills/mise-design/scripts/mdsg --json audit run
```

## 4. Preview & Render Screenshots (`screenshots render`)

先可用 `--dry-run` 预演，再实际渲染 2x Retina 桌面与移动端 Light/Dark PNG 截图：

```bash
skills/mise-design/scripts/mdsg --json screenshots render --dry-run
skills/mise-design/scripts/mdsg --json check --out .scratch/visual-audit
```

打开返回的全部 PNG 路径，对照 [references/visual-checklist.md](references/visual-checklist.md) 逐项检查**对齐、留白、视觉层级、光学排版与移动端适配**；发现任何瑕疵立即自动修正并重新渲染复查。

## 5. Raw Escape Hatch & Safety Boundaries

- **只读逃生舱**：仅当高层命令未覆盖时，用 `raw run` 执行白名单只读 cargo 诊断（`test` / `check` / `clippy` / `metadata` / `tree`）：
  ```bash
  skills/mise-design/scripts/mdsg --json raw run test -p mise-app --offline
  ```
- **禁止事项**：未经用户明确批准，不得修改品牌主色（陶土橙 / 米纸 / 炭底）、不得移除 `.native()` 原生表单控件绑定，也不得通过 `raw run` 执行发布或破坏性写入命令（CLI 已在代码层拒绝非只读 cargo 命令）。

## 6. Copy-Pasteable Command Examples

```bash
# 1. 环境自检（人类可读 / 机器 JSON 均可）
skills/mise-design/scripts/mdsg --json doctor

# 2. 确定性静态审计（0 违规退出 0，有违规退出 5）
skills/mise-design/scripts/mdsg --json audit run

# 3. 完整闭环：静态审计 + mise-app 单测 + 渲染 2x Retina 截图
skills/mise-design/scripts/mdsg --json check
```

## References (Progressive Disclosure)

- 视觉验收清单与缺陷对照：[references/visual-checklist.md](references/visual-checklist.md)
- CLI 命令面、退出码与 JSON 信封契约：[references/cli-contract.md](references/cli-contract.md)
