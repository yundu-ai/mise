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
| **接缝 3a：macOS Release Metal 性能基线** | macOS（Apple M3 Pro / 120Hz / macOS 27.0.1） | **部分通过（三档 30/30 轮交互全 `< 88 ms`；ProMotion 上游节拍 P95 待收口）** | 消除滚动卡片无谓全屏 `backdrop_blur`、优化 3,000 条列表分桶并修复原子日志后，落盘 `docs/reviews/performance/mac-metal.jsonl`（三档各 **30 轮、0 incomplete**）：全部 12 项离散交互 P95 达标（3,000 条 `shop 71.37 ms`、`check 81.28 ms`、`restore 87.81 ms`、`input 48.14 ms`，峰值 RSS `173.38 MiB`），呈现帧数稳定 `59/60`；因上游 `../ironside` `RenderThreadHost` 在 macOS 120 Hz ProMotion 非激活浮动窗下受 `wgpu::PresentMode::Fifo` WindowServer 批处理影响，P95 滚动卡顿率为 `51.28–100.44 ms/s`（激活前景单轮复核已测得 `0.00 ms/s`），详见 `docs/reviews/performance/README.md`。 |
| **接缝 3b：iPhone Release 真机性能与锁屏/灵动岛真机实测** | 物理 iPhone 17 Pro (`iPhone18,1`, iOS 27.2.1, 120Hz) | **性能基线全量通过（90/90 轮）；锁屏/灵动岛待人工实操** | 已在 USB 连接的物理 iPhone 17 Pro 上通过 `tools/performance/ios.py` 完成 4 / 340 / 3,000 条三档各 **30 轮**（90/90 完整）Release Metal 呈现回调实测，落盘 `docs/reviews/performance/ios-iphone17pro-metal.jsonl` 并通过 `report.py` 退出码 `0` 校验：三档全部离散交互 `P95 < 61 ms`（3,000 条 `shop 28.20 ms`、`check 37.47 ms`、`restore 60.78 ms`、`input 29.25 ms`），90 轮连续滚动全部 **`hitch_ms_s P50/P95/max = 0.00 / 0.00 / 0.00 ms/s`**（`longest_ms = 16.67 ms`）。锁屏灵动岛与拒绝通知人工体验待 issue 09 补齐。 |
| **接缝 3c：Mac ↔ iPhone 双机 CloudKit 与局域网扫码实测** | Mac + iPhone 双机 | **未验证（待双机硬件）** | 双隔离 SQLite 离线并发修改、推送失败重试、重连收敛与离线导出已在 `crates/runtime/tests/sync_continuity.rs` 全量通过；真实双 Apple 设备硬件接续待双机实测留痕。未验收通道在默认正式路径中保持隐藏。 |

---

## 二、质量门禁与首发红线核对

- **代码与结构门禁**：`cargo fmt --check` 通过、`cargo clippy --workspace --all-targets --offline -- -D warnings` 零警告、`crates/`/`apps/`/`tools/` 全量生产 `.rs` 文件严格 `<= 500` 行（最长 `491` 行）、零 `module_inception`、零 `#[path]`、`mise-mobile-ffi` 依赖树零 `winit`/WebView/DOM、`crates/ui` 已移出默认 Workspace 构建链路。
- **ADR-0012 免费首发边界**：默认持久化启动路径零商业广告、零自家推广卡片、零公开购买入口（由 `persistent_kitchen_never_offers_promotions_or_checkout` 与 `localized_exports_timers_and_plugins_keep_live_ads_disabled` 锁定）。
- **家庭试用与 Pro 调研材料**：已完备于 [`trial-protocol-and-pro-research.md`](./trial-protocol-and-pro-research.md)，严格遵循 `docs/agents/pm-skills.md`（零菜谱正文上传、《The Mom Test》访谈提纲、去重次周复用口径、Van Westendorp 三层 Pro 调研与单户净毛利核算模板、4 条转向与止损红线）。
