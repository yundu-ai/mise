---
name: mise-design
description: Mise 跨端 UI 设计系统（Apple HIG + Apple Fluid Interfaces + Material Design 3 响应式断点）与多端视觉验收工作流。凡涉及 Mise 前端/UI 页面新建、改版、组件开发、Design Tokens、排版动效、布局适配或视觉回归检查时都必须使用本 Skill——包括 1.0 核心页面（KitchenProfile 首次引导、MealPlan 周计划、ShoppingList 采购清单、RecipeInbox 收件箱、DeviceSyncSession 扫码同步）、RecipeDraft 过敏原安全警示、免费版类 X/Twitter 原生信息流广告卡片、折叠屏/多窗口 app-resizability 适配与离线 CLI `mdsg`（doctor / tokens / screens / audit / screenshots / check / raw）截图闭环，即使用户未显式提及设计系统或 `mdsg`。
license: MITNC-1.1
compatibility: Offline local CLI requiring Rust cargo and Python 3 standard library. No network access or credentials required.
metadata:
  author: mise
  version: "1.0.0"
  design-system: apple-hig-fluid-m3
  spec: agentskills.io/specification
---

# Mise Design (`mise-design`)

> **唯一设计真源**：[docs/designs/DESIGN.md](../../docs/designs/DESIGN.md) 与 [crates/features/src/theme/](../../crates/features/src/theme/mod.rs)。
> 本 Skill 按 Agent 实际执行顺序组织；CLI 遵循 `clig.dev`（默认人类可读、TTY/`NO_COLOR` 感知、诊断走 `stderr`、`--json` 纯数据走 `stdout`、语义化退出码）与 `cli-creator`（`noun + verb` 可组合原语）。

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

### 编码硬约束与 1.0 设计原则

以下红线守护 Mise 温暖编辑杂志风、厨房实操安全与跨端原生手感，修改任何视图代码时必须遵守：

1. **零硬编码 Design Tokens**：禁止在 `crates/features/src/`、`apps/desktop/src/shell/` 与 `apps/mobile/shell/src/` 视图代码中硬编码 `Color::rgb`、`font_size`、`corner_radius`、`gap`、`Insets`、`line_height` 数值字面量；所有视觉度量必须来自 `theme` Token，以确保 Light/Dark 双主题与光学比例一致。
2. **流体触控与即时反馈**：所有交互控件高度 `>= 44pt`（厨房 `CookSession` 主按钮 `>= 48pt`），并在 `pressed`（pointer-down）瞬间触发 `Motion::PRESS_SCALE (0.97)` 反馈，防止湿手/油手误触或点击迟钝。
3. **免费版类 X/Twitter 原生信息流广告三条铁律**（产品与代码不可突破的红线）：
   - **`CookSession`（沉浸做菜态）与冷启动开屏永远零广告**，守住厨房安全与启动速度底线。
   - **严禁强制弹窗与全屏插屏广告**，绝不打断菜谱阅读或步骤操作。
   - **纯原生稀疏穿插 + 清晰标识**：仅以与菜谱卡片高度融合的纯原生卡片（零 WebView）稀疏穿插在「菜谱库卡片流」与「`CookLog` 时间线末尾」；必须展示清晰「推广 / Sponsored」角标，且绝不伪装成用户食材、菜谱或操作按钮。
4. **过敏原与忌口安全警示**：当菜谱或草稿中的食材命中 `KitchenProfile.dietary_tags` 时，必须在 `RecipeDraft` 审阅页与食材区块以高对比度安全警示条/标签醒目提示命中项，避免家庭成员误食。
5. **按 `KitchenProfile` 渐进式披露**：面向 C1（家庭备餐主厨）与 A（品质生活者）的默认界面必须隐藏 `MCP`、`WASM`、`JSON-LD`、`CLI`、`.native` 等技术与内部实现术语，一律使用直白的日常厨房标签；仅在 B 画像或设置开启「开发者模式」后逐步披露极客能力。
6. **多窗口、折叠屏与非对称 Safe Area（`app-resizability`）**：所有布局必须由 `WindowSizeClass` 与实时容器可用宽高驱动，原生适配 macOS 自由缩放、iPad Split View / Stage Manager 及折叠屏 iPhone Duo，并正确消费上下/左右非对称 Safe Area Insets；严禁写死设备型号、固定屏幕宽高或横竖屏方向分支。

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

打开返回的全部 PNG 路径，对照 [references/visual-checklist.md](references/visual-checklist.md) 逐项检查**对齐、留白、视觉层级、光学排版、多窗口/折叠屏适配、1.0 新页面、过敏原警示与广告铁律**；发现任何瑕疵立即自动修正并重新渲染复查。

## 5. Raw Escape Hatch & Safety Boundaries

- **只读逃生舱**：仅当高层命令未覆盖时，用 `raw run` 执行白名单只读 cargo 诊断（`test` / `check` / `clippy` / `metadata` / `tree`）：
  ```bash
  skills/mise-design/scripts/mdsg --json raw run test -p mise-features --offline
  ```
- **禁止事项**：未经用户明确批准，不得修改品牌主色（陶土橙 / 米纸 / 炭底）、不得移除 `.native()` 原生表单控件绑定，也不得通过 `raw run` 执行发布或破坏性写入命令（CLI 已在代码层拒绝非只读 cargo 命令）。

## 6. Copy-Pasteable Command Examples

```bash
# 1. 环境自检（人类可读 / 机器 JSON 均可）
skills/mise-design/scripts/mdsg --json doctor

# 2. 确定性静态审计（0 违规退出 0，有违规退出 5）
skills/mise-design/scripts/mdsg --json audit run

# 3. 完整闭环：静态审计 + mise-features/desktop/mobile-shell 单测 + 渲染 2x Retina 截图
skills/mise-design/scripts/mdsg --json check
```

## References (Progressive Disclosure)

- 视觉验收清单与 1.0 缺陷对照：[references/visual-checklist.md](references/visual-checklist.md)
- CLI 命令面、退出码与 JSON 信封契约：[references/cli-contract.md](references/cli-contract.md)
- 场景评估样例集：[evals/evals.json](evals/evals.json)
