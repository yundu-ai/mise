# Mise 1.0 Apple 双端核心闭环放行核验报告（Ticket 13）

- **核验日期**：2026-12-31
- **基线范围**：`.scratch/v1-apple-loop-focus/spec.md` 与 `issues/01`–`13`（落实 ADR-0012 / ADR-0013 / ADR-0014）
- **当前放行结论**：**工程自动化接缝、iOS 扩展 Target 编译打包、双语视觉审计与 25 样本外部收录压测均已通过；待补齐 30 轮完整 macOS 性能矩阵及滚动卡顿定位、真机 iPhone 性能/锁屏灵动岛与双机离线接续实测后，即可正式发放首批 10 户家庭试用包。**

---

## 一、三大工程接缝实测状态汇总（按平台如实分级）

| 接缝 / 验收项 | 覆盖平台 | 状态 | 实测证据摘要 |
| :--- | :--- | :---: | :--- |
| **接缝 1：持久化界面状态与领域契约**（`MiseUiState` + 真实临时 SQLite） | 共享 Rust 核心（macOS / iOS 共用） | **通过** | `cargo test --workspace --offline` 全量零失败通过：覆盖自然行 `IngredientLine` 中英文解析与无竖线往返、`RecipeDraft` 三态隔离与原文不串项、25 条外部菜谱样本压测（零补录直接 `Ready` **15/25 = 60.0%**，轻度补录端到端可用 **21/25 = 84.0%**，4/25 纯链接诚实标为 `SourceOnly` 零臆造，详见 `evidence/inbox-25-sample-benchmark.md`）、`StarterPack` 双语 8 菜步骤用料精确绑定、中餐别名可撤销归组（含洋葱与小葱防误合并）、两隔离 SQLite 同步收敛与失败保留 outbox。 |
| **接缝 2a：无头组件树与 `mdsg` 静态/2x Retina 视觉审计** | macOS 桌面 + iPhone + iPad 横屏（中/英、深/浅） | **通过** | 连续两次 `mdsg --json check` 均返回 `ok: true`、`violation_count: 0`、全部 22 张 2x PNG（含新增 `mobile-cooking-dark.png`）一致产出并逐张目视核验：默认/预置食物摄影封面恢复、深色主按钮零红晕、桌面零双重合集导航与左缘对齐、做菜页步骤用料与互斥计时状态机准确、买菜页数量列右对齐且底栏零遮挡、Mac 横向多日周 `MealPlan` 与 `Cmd+F/N/Z/Esc` 键盘流及 iPad `599/600/601 pt` 断点状态连续通过。 |
| **接缝 2b：Apple SwiftPM 与 iOS 扩展 Target 编译打包** | macOS SwiftPM + iOS Simulator Xcode 工程 | **通过** | `swift build` 与 `swift test --package-path platforms/apple/MiseAppleKit` 4/4 通过（覆盖 `PendingInbox` URL/文本/OCR 入队清理/重试/去重、并发 `CookingTimer` 实时活动协调与深链、通知被拒降级及 CloudKit 重试）；`xcodebuild -target MiseApp -sdk iphonesimulator` 构建成功，产出的 `MiseApp.app/PlugIns/` 已实际内嵌 `MiseShareExtension.appex` 与 `MiseTimerWidgetExtension.appex`。 |
| **接缝 2c：真窗 `.native()` 合成截图与 VoiceOver 真机读屏** | macOS 真窗 / iOS 模拟器与真机 | **未验证（待交互桌面/已启动模拟器）** | 当前会话无已启动的 iOS 模拟器实例（`xcrun simctl list devices booted` 为空），`.native()` 控件数量/顺序/可见性/主题同步已由 `desktop_edit_recipe_exposes_seven_native_controls...` 自动化断言覆盖，真窗合成截图与 VoiceOver 人工读屏待在交互桌面与真机补齐。 |
| **接缝 3a：macOS Release Metal 性能基线** | macOS（Apple M3 Pro / 120Hz / macOS 27.0.1） | **部分验证（预检 3 轮；滚动卡顿待优化）** | 已在真实 Metal 呈现回调下完成 4 / 340 / 3,000 条三档各 3 轮预检：离散交互 P95 全部达标（3,000 条下 `shop 41.33 ms`、`check 70.37 ms`、`restore 71.36 ms`、`input 38.47 ms`，均 `< 100 ms`，峰值 RSS `194.11 MiB`）；连续 60Hz 合成滚轮卡顿 `hitch_ms_s` 测得 `28.28–73.37 ms/s`（高于 `<= 10 ms/s` 目标），且完整 30 轮矩阵待执行并定位滚动帧间隔。 |
| **接缝 3b：iPhone Release 真机性能与锁屏/灵动岛真机实测** | iPhone 真机 | **未验证（待真机）** | 当前环境无连接物理 iPhone，待真机执行 4/340/3,000 条三档 30 轮压测及锁屏/灵动岛/拒绝通知实操。 |
| **接缝 3c：Mac ↔ iPhone 双机 CloudKit 与局域网扫码实测** | Mac + iPhone 双机 | **未验证（待双机硬件）** | 双隔离 SQLite 离线并发修改、推送失败重试、重连收敛与离线导出已在 `crates/runtime/tests/sync_continuity.rs` 全量通过；真实双 Apple 设备硬件接续待双机实测留痕。未验收通道在默认正式路径中保持隐藏。 |

---

## 二、质量门禁与首发红线核对

- **代码与结构门禁**：`cargo fmt --check` 通过、`cargo clippy --workspace --all-targets --offline -- -D warnings` 零警告、`crates/`/`apps/`/`tools/` 全量生产 `.rs` 文件严格 `<= 500` 行（最长 `491` 行）、零 `module_inception`、零 `#[path]`、`mise-mobile-ffi` 依赖树零 `winit`/WebView/DOM、`crates/ui` 已移出默认 Workspace 构建链路。
- **ADR-0012 免费首发边界**：默认持久化启动路径零商业广告、零自家推广卡片、零公开购买入口（由 `persistent_kitchen_never_offers_promotions_or_checkout` 与 `localized_exports_timers_and_plugins_keep_live_ads_disabled` 锁定）。
- **家庭试用与 Pro 调研材料**：已完备于 [`trial-protocol-and-pro-research.md`](./trial-protocol-and-pro-research.md)，严格遵循 `docs/agents/pm-skills.md`（零菜谱正文上传、《The Mom Test》访谈提纲、去重次周复用口径、Van Westendorp 三层 Pro 调研与单户净毛利核算模板、4 条转向与止损红线）。
