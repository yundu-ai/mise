# Mise 1.0 Apple 双端核心闭环放行核验报告（Ticket 13）

- **核验日期**：2027-01-01，含此前各批次记录
- **基线范围**：`.scratch/v1-apple-loop-focus/spec.md` 与 `issues/01`–`13`（落实 ADR-0012 / ADR-0013 / ADR-0014）
- **继续内部联调，暂不邀请 10 户家庭试用。** [发布规格](../../docs/specs/v1-household-release-readiness.md)要求逐项验收。D4 未通过，Mac 实际滚动和输入超标，iPhone 仍有首帧超时。还需补齐共享容器签名与分享入库、相机扫码和 CloudKit、计时异常场景、真窗与读屏。

---

## 一、三大工程接缝实测状态汇总（按平台如实分级）

| 接缝 / 验收项 | 覆盖平台 | 状态 | 实测证据摘要 |
| :--- | :--- | :---: | :--- |
| **接缝 1：持久化界面状态与领域契约**（`MiseUiState` + 真实临时 SQLite） | 共享 Rust 核心（macOS / iOS 共用） | **通过** | `cargo test --workspace --offline` 全量零失败通过：覆盖自然行 `IngredientLine` 中英文解析与无竖线往返、`RecipeDraft` 三态隔离与原文不串项、25 条外部菜谱样本压测（零补录直接 `Ready` **15/25 = 60.0%**，轻度补录端到端可用 **21/25 = 84.0%**，4/25 纯链接诚实标为 `SourceOnly` 零臆造，详见 [样本报告](evidence/inbox-25-sample-benchmark.md)）、`StarterPack` 4 道菜的中英文版本步骤用料精确绑定、中餐别名可撤销归组（含洋葱与小葱防误合并）、两隔离 SQLite 同步收敛与失败保留 outbox。 |
| **接缝 2a：无头组件树与 `mdsg` 静态/2x Retina 视觉审计** | macOS 桌面 + iPhone + iPad 横屏（中/英、深/浅） | **通过** | 连续两次 `mdsg --json check` 均返回 `ok: true`、`violation_count: 0`、全部 22 张 2x PNG（含新增 `mobile-cooking-dark.png`）一致产出并逐张目视核验：默认/预置食物摄影封面恢复、深色主按钮零红晕、桌面零双重合集导航与左缘对齐、做菜页步骤用料与互斥计时状态机准确、买菜页数量列右对齐且底栏零遮挡、Mac 横向多日周 `MealPlan` 与 `Cmd+F/N/Z/Esc` 键盘流及 iPad `599/600/601 pt` 断点状态连续通过。 |
| **接缝 2b：Apple 扩展与系统分享** | SwiftPM、iOS 模拟器、iPhone 17 Pro | **编译打包通过，分享入库未验证** | 模拟器构建和[真机签名测试包](../../docs/reviews/ios-navigation.md)均含分享与计时扩展。三个本地开发描述文件的应用组为空，测试副本移除了共享容器声明。需在主程序和分享扩展均获 `group.com.mise.shared` 授权后验证系统分享、取消、重试与去重。 |
| **接缝 2c：真窗与 VoiceOver** | macOS、iOS | **部分通过** | [模拟器底栏与断点](../../docs/reviews/ios-navigation.md)已验证安全区、选中和隐藏语义。桌面自动化检查原生控件树。仍缺真窗合成截图、实际分屏、大字号、减少动态效果及 VoiceOver 完成选菜、改人数、采购勾选和启停计时的记录。 |
| **接缝 3a：Mac Release 性能** | M3 Pro，120 Hz | **未通过** | [统一造数后的 800 × 580 窗口复测](../../docs/reviews/performance/household-window.md#统一造数后的复测)确认滚动偏移发生变化。4、340、3,000 道各 30 轮有效，滚动卡顿 P95 分别为 687.82、68.37、26.32 ms/s，均超 10 ms/s。4 道输入 P95 达 8,087.07 ms。另有 30 次输入、8 次首帧超时。同期有并发编译，原因未定，需隔离复测。 |
| **接缝 3b：iPhone Release 性能** | iPhone 17 Pro，120 Hz | **有效样本达标，D4 未通过** | [统一造数后收窄查询批次](../../docs/reviews/performance/household-window.md#统一造数后的复测)三档各 30 轮有效，状态操作到呈现最高 P95 为 66.39 ms，模拟滚动卡顿 P95 均为 0。3,000 道重挂载首帧 P95 为 476.89 ms，另有两次首帧超时。尚缺物理点击、系统输入法与进程冷启动实测。 |
| **接缝 3b：锁屏、通知与灵动岛** | iPhone 17 Pro | **60 秒场景部分通过** | [真机复测](../../docs/reviews/ios-navigation.md#灵动岛复测)确认锁屏及通知操作、计时结束前返回第 2 步、36 pt 紧凑数字完整。前台到期后两秒活动已关闭，再激活时活动数为零，测试人员确认灵动岛消失。持续挂起时无法保证准点关闭。仍需验证小时级、并发、取消、拒权和进程终止后的回跳。 |
| **接缝 3c：Mac ↔ iPhone 双机 CloudKit 与局域网扫码实测** | Mac + iPhone 双机 | **局域网自动配对通过，扫码和 CloudKit 待验** | [Mac 与 iPhone 17 Pro 双机复测](../../docs/reviews/lan-continuity.md)使用新隔离库，两轮传输、独立修改和重启后逐字段一致。云端失败重试仅通过模拟测试。发送副本仍需单独验收。 |

---

## 二、质量门禁与首发红线核对

- **代码与结构门禁**。本轮工作区测试 242 项通过，2 项性能测试按配置跳过。格式与 Clippy 检查通过。此次变更的 Rust 文件均未超过 500 行，未引入 `module_inception` 或 `#[path]`。
- **ADR-0012 免费首发边界**：默认持久化启动路径零商业广告、零自家推广卡片、零公开购买入口（由 `persistent_kitchen_never_offers_promotions_or_checkout` 与 `localized_exports_timers_and_plugins_keep_live_ads_disabled` 锁定）。
- **家庭试用与 Pro 调研材料**：已完备于 [`trial-protocol-and-pro-research.md`](./trial-protocol-and-pro-research.md)，严格遵循 `docs/agents/pm-skills.md`（零菜谱正文上传、《The Mom Test》访谈提纲、去重次周复用口径、Van Westendorp 三层 Pro 调研与单户净毛利核算模板、4 条转向与止损红线）。
