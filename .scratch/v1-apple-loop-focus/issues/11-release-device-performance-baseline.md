# 11: Mac 与 iPhone 三档 Release 真机性能基线实测

**What to build:** 在 macOS 与 iPhone Release 真机上用小、中、大三档菜谱规模实测真实启动、交互与滚动帧节奏，建立可复测的性能基线并消除任何卡顿或高延迟热点。

**Blocked by:** 05 食物摄影封面恢复与视觉文案纯度收口、07 `ShoppingList` 数量列固定对齐、底栏避让与中餐别名可撤销归组、10 macOS 横向多日周 `MealPlan` 视图与全键盘规划流

**Status:** ready-for-human

最新验收以[独立进程与窗口记录](../../../docs/reviews/performance/process-start.md)为准。下列勾选记录保留原批次口径。新 iPhone 独立进程 90 轮达到数值门槛，程序校验值仅留存于主机。Mac 滚动 P95 达标，另有两次冷启动未呈现。暂不关闭本工单。

对应规格中的用户故事 31，落地工程接缝 3（Release 性能压测）。

- [x] 在 iPhone 17 Pro (`iPhone18,1`, iOS 27.2.1, 120 Hz) Release 真机建立同口径隔离 SQLite 测量链路（`tools/performance/ios.py` + `MisePerfHarness.swift` + `apps/mobile/ffi/src/perf.rs`），完成 4 / 340 / 3,000 条三档各 30 轮实测并落盘 `docs/reviews/performance/ios-iphone17pro-metal.jsonl`：三档全部离散交互 `P95 < 61 ms`（远低于 `< 100 ms` 门槛），90 轮 5,220 帧连续滚动全部达成 `hitch_ms_s P50/P95/max = 0.00 / 0.00 / 0.00 ms/s`（`longest_ms = 16.67 ms`），`report.py` 退出码 `0`。
- [x] 定位并消除共享滚动渲染热点（移除滚动列表卡片与顶栏的无谓全屏 `backdrop_blur` 通道及纯文本行冗余 `inset_shadow`；优化 3,000 条列表 `O(N)` 稳定分桶与零分配中文搜索），同步通过 `mdsg --json check` 22 张 2x 截图零违规审计。
- [x] 完整记录平台、构建标识、系统版本、机型、刷新率、测量工具口径、P50、P95、滚动卡顿率与峰值内存，并将 Host 无头、macOS Release Metal、iPhone 17 Pro Release Metal 三种口径分列归档至 `docs/reviews/performance/README.md`。
- [ ] macOS Release Metal 真机三档完整 30 轮滚动 P95 收口：已完成三档各 **30 轮（0 incomplete）**实测并落盘 `docs/reviews/performance/mac-metal.jsonl`，三档全部 12 项离散交互 P95 均达标（`< 88 ms`，其中 3,000 条 `shop 71.37 ms`、`check 81.28 ms`、`restore 87.81 ms`、`input 48.14 ms`，峰值 RSS `173.38 MiB`），呈现帧数稳定 `59/60`；但受限于上游 `../ironside` `RenderThreadHost` 在 macOS 120 Hz ProMotion 下使用异步 `wgpu::PresentMode::Fifo`（未设 `presentDrawable:afterMinimumDuration:`）且浮动窗口不抢占前景焦点导致的 WindowServer 批次合并（`41.7–58.3 ms → 8.3 ms × 3`），当前 P95 滚动卡顿率为 `51.28–100.44 ms/s`（需在上游 `ironside` 桌面渲染后端补齐 ProMotion 呈现节拍或在独占前台会话下复测达标）。
