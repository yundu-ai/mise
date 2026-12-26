# 目标：把 mise-ui 控件接入 crates/app 并完成截图验收

> 立于 2026-12-26。本文件是跨 session 的目标真源；每完成一步就在「进度」里勾选并补一句证据。

## 背景

- 参考视频里的 20 个控件已做成与业务无关的公共 crate `packages/ui`（`mise-ui`）。
- 另一个 session 之后把它重构并扩充为 9 个目录（`calendar` / `cards` / `charts` / `feedback` /
  `navigation` / `pickers` / `showcase` / `surfaces` / `inputs` / `overlays`），导出名已变化。
- 用户要求：不要单独做画廊示例，直接把控件用进 `crates/app`，再用现有
  `apps/desktop/examples/render_audit.rs` 截图验收。

## 完成标准

1. `crates/app` 的视图里实际用到 `mise-ui` 控件，且语义合理（不是为用而用）。
2. `cargo run -p mise-desktop --example render_audit --offline` 能跑通，7 张截图已生成并逐张看过。
3. 截图中发现的视觉问题已修正并复拍。
4. 门禁全绿：
   - `cargo fmt -p mise-core -p mise-store -p mise-kernel -p mise-app -p mise-ui -- --check`
   - `cargo clippy --workspace --all-targets --offline -- -D warnings`
   - `cargo test --workspace --offline`
5. 结构红线：`packages/ui` 与 `crates/app` 下 `.rs` ≤ 500 行、零 `#[path]`、零 `module_inception`。

## 进度

- [x] 修复 `mise-ui` 测试编译 —— 另一个 session 已自行修复，65 项通过
- [x] 把 `crates/app/src/views/library.rs` 对到 `mise-ui` 新导出 —— 旧导出被保留，`mise_ui::surfaces::{PlateGrid, PlateItem}` 仍有效
- [x] 跑 `render_audit` 并逐张核对截图 —— 7 张全部看过
- [x] 修正视觉问题并复拍
  - `PlateGrid` 网格容器缺明确宽度，`1fr` 轨道被标题撑开，手机端第二道菜被裁掉；
    已在 `packages/ui/src/surfaces/plates.rs` 的容器上加 `width_percent: 100.0`，复拍确认两列完整显示。
- [x] 复跑质量门禁（2026-12-26 02:33）
  - fmt：通过
  - clippy `--workspace --all-targets -D warnings`：无代码警告（仅 `block v0.1.6` 的 future-incompat 提示，与本次无关）
  - test `--workspace`：86 通过 / 0 失败
  - 结构红线：全部 `.rs` ≤ 500 行、零 `#[path]`、零 `module_inception`

## 截图里看到但未修的既有问题

- 计时托盘（`views/chrome.rs`）的文字换行后被底栏裁掉。
- 做菜页（`views/cooking.rs`）的「+ Start 3m Timer」按钮文字换行。
- 无头渲染用的是等宽 fallback 字体，真实字体下的排版无法从截图判断。

## 不做的事

- 不改 `packages/ui` 的公开 API（那是另一个 session 的产出，只修编译错误）。
- 不动 `../ironside`。

## 追加（2026-12-26 03:40–05:00）：真机联调

- 目标文件之外的新增工作：15 个 Apple skill 评估见 `.scratch/skills-review/REVIEW.md`；
  iPhone 17 Pro 真机联调见 `.scratch/device-audit/NOTES.md`。
- 真机发现并修复：移动端按 1040pt 排版（3 列溢出）→ 桥接改为 390pt 启动，复拍为 2 列。
- Bundle ID 因 `com.mise.app` 被他人注册，改为 `com.mise.app.yonjay`（用户确认）。
- 未完成：横屏渲染（设备熄屏 / 锁屏，无法命令行解锁）、真机触摸交互。

- [x] 20 个控件全部以菜谱语义接入 `crates/app`（2026-12-26）—— `tests.rs::all_twenty_mise_ui_controls_mount_across_mise_screens` 按语义键逐屏断言；移动端看板磁贴与备料清单改为随视口宽度铺满；fmt / clippy / test / 行数 / 依赖树门禁与 `mdsg check`（0 违规）全绿
- [x] 真机 Recipe 点击卡顿定位并处理（2026-12-26）—— Debug 构建 26 次 microhang（均 267ms）、Release 构建零 hang；根因是 ironside 每次输入都全树重排 + 文本重新整形（`read-fonts` 占 41%）叠加未优化依赖；已在根 `Cargo.toml` 加 `[profile.dev.package."*"] opt-level = 3`，桌面探针切屏 124ms → 7.8ms；真机复测 `tap-recipe-debug-opt.trace` 零 hang。详见 `.scratch/device-audit/NOTES.md`
- [ ] 真机横屏验证（截图曾为黑屏）
