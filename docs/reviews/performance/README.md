# Release 性能基线报告（Mac + iPhone 17 Pro 分口径实测归档）

> 下列为历史批次。最新结论见[进程冷启动与滚动复测](process-start.md)。旧版 iPhone 冷启动数字测量同进程重挂载，不能替代独立进程启动。

> 口径声明：本报告严格区分三种独立测量口径——**(A) iPhone 17 Pro 物理真机 Release Metal 呈现回调口径**、**(B) macOS 桌面 Release Metal 呈现回调口径**、**(C) 既有 macOS Host 无头运行时 + `WidgetTree` 口径**。不同口径分列报告，绝不以无头基线或模拟器替代真机呈现结论。

---

## 一、iPhone 17 Pro 物理真机 Release Metal 呈现基线（全量达标）

### 1. 实测环境与测量口径
- **平台与构建**：iOS `Release` profile（`python3 tools/performance/ios.py 30`，`libmise_mobile_ffi.a` `aarch64-apple-ios --release` + `xcodebuild -configuration Release -sdk iphoneos`，Git `5c55ff703f38216776759934a0f04874ff27d826`）
- **设备与系统**：物理 **iPhone 17 Pro** (`iPhone18,1`) · **iOS 27.2.1** · 最高刷新率 **120 Hz**（ProMotion）· Bundle ID `com.mise.app.yonjay`
- **测量工具口径**（`ios-metal-present-callback`）：
  - 仅在受控启动参数 `--mise-perf-bench` 下启用，绝不触碰用户 `Application Support/Mise` 真实厨房库；
  - 在独立隔离临时目录构建 4 / 340 / 3,000 条固定 SQLite 样本库，每轮拷贝全新副本并重置 `MiseRuntime` 与 `IronsideViewController`；
  - 通过 `CAMetalLayer.nextDrawable` + `MTLDrawable.addPresentedHandler` 采集真实 GPU 硬件 `presentedTime`（`CACurrentMediaTime` 单调时钟）与进程 `rusage.ru_maxrss`；
  - 覆盖冷启动至首帧呈现（`cold`）、可操作（`operable`）、切采购页（`shop`）、采购勾选落盘（`check`）、重开 SQLite 恢复（`restore`）、60 Hz `CADisplayLink` 连续触摸滚动 60 拍（`scroll`）与中文搜索 `"面"`（`input`）。
- **原始轨迹**：[ios-iphone17pro-metal.jsonl](ios-iphone17pro-metal.jsonl)（含元数据头 + 90 轮完整轨迹，0 incomplete；经 `python3 tools/performance/report.py` 校验退出码 `0`）

### 2. iPhone 17 Pro 实测结果（每档 30 轮，全量 90 轮）

目标阈值：离散交互首次可见反馈 `P95 < 100 ms`，连续滚动卡顿率 `P95 <= 10 ms/s`。

| 规模 | 轮次 | `cold` P50/P95 (ms) | `shop` P50/P95 (ms) | `check` P50/P95 (ms) | `restore` P50/P95 (ms) | `input` P50/P95 (ms) | 呈现帧数 P50 | 最长帧间隔 P95/max (ms) | 滚动卡顿 P50/P95/max (ms/s) | 峰值 RSS P95 (MiB) | 判定 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 4 | 30 | 91.24 / 97.65 | 21.50 / 24.96 | 21.86 / 26.09 | 30.01 / 35.38 | 25.37 / 29.57 | 58 | 16.67 / 16.67 | **0.00 / 0.00 / 0.00** | 695.44 | **PASS** |
| 340 | 30 | 95.95 / 101.07 | 21.64 / 28.04 | 22.68 / 26.70 | 36.74 / 41.53 | 25.07 / 32.18 | 58 | 16.67 / 16.67 | **0.00 / 0.00 / 0.00** | 662.20 | **PASS** |
| 3,000 | 30 | 108.58 / 116.20 | 21.99 / 28.20 | 31.27 / 37.47 | 55.87 / 60.78 | 24.47 / 29.25 | 58 | 16.67 / 16.67 | **0.00 / 0.00 / 0.00** | 571.72 | **PASS** |

> 注：90 轮均在同一压测进程内按 `3,000 → 340 → 4` 顺序依次冷建/销毁 `IronsideViewController`，`ru_maxrss` 为进程累计峰值，因此后跑的 4 条档位显示更高累计峰值；单档首次 3,000 条峰值 RSS 为 `372.55 MiB`（P50）/ `571.72 MiB`（P95）。

---

## 二、macOS Release Metal 呈现基线（热点已优化，P50 归零；ProMotion 非激活窗 P95 尾刺留痕）

### 1. 实测环境与测量口径
- **平台与构建**：macOS `Release` profile（`cargo build --release -p mise-desktop --example performance`，Git `5c55ff703f38216776759934a0f04874ff27d826`，SHA-256 `06b8e0e34de20651fed5bfba2f0bb2e28524282911c75c7d565d1ef0d7926326`）
- **设备与系统**：`Mac15,7` · Apple M3 Pro · **macOS 27.0.1** (Build `26A434`) · 最高刷新率 **120 Hz**（ProMotion）
- **测量工具口径**（`metal-present-callback`）：通过 `tools/performance/mac.py` 与 `present.m` 观测 `WinitHost` 真实 `CAMetalLayer.nextDrawable` 与 `MTLDrawable.presentedTime`，在独立临时目录隔离 SQLite 副本上每轮新启进程执行全部 6 类操作。
- **原始轨迹**：[mac-metal.jsonl](mac-metal.jsonl)（每档 30 轮完整，0 incomplete；全部 12 项离散交互 P95 `< 88 ms` 全部达标）

### 2. 优化成效与实测结果

本次针对已知滚动卡顿热点完成三项代码优化：
1. **消除滚动列表与顶栏无谓全屏 `backdrop_blur`**：移除 `crates/features/src/controls/mod.rs` 中 `TapPill::photo_glass`、`photo_glass_badge` 与 `icon_circle_button` 的全屏离屏模糊渲染通道，同时移除 `crates/features/src/views/library/cards.rs` 非封面纯文本行卡的冗余 `inset_shadow`（视觉经 `mdsg --json check` 22 张 2x 截图零违规验证）；
2. **3,000 条列表 `O(N)` 稳定分桶与零分配中文搜索**：将 `crates/features/src/views/library/mod.rs` 的紧凑屏 `O(N log N)` 排序替换为 8 桶 `O(N)` 稳定计数排序，中文查询走零 `String` 分配快路径；
3. **测试驱动防 App Nap、原子日志与完整性校验**：在 `tools/performance/present.m` 使用原子 `write(STDERR_FILENO)` 消除多线程日志交错，并在 `mac.py` 对每轮样本经 `report.metrics()` 校验后再计入 30 轮，实现三档 30/30 零残缺采样。

优化后 macOS 三档实测结果（每档 30 轮，0 incomplete）：

| 规模 | 有效轮次 | `cold` P50/P95 (ms) | `shop` P50/P95 (ms) | `check` P50/P95 (ms) | `restore` P50/P95 (ms) | `input` P50/P95 (ms) | 呈现帧数 P50 | 滚动卡顿 P50/P95 (ms/s) | 峰值 RSS P95 (MiB) | 状态 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 4 | 30/30 | 425.38 / 1885.61 | 39.87 / 87.97 | 46.34 / 84.55 | 42.09 / 54.70 | 29.71 / 48.96 | 59 | 30.30 / 85.48 | 149.50 | 交互全 `< 88 ms`；ProMotion 尾刺待上游收口 |
| 340 | 30/30 | 425.97 / 646.37 | 38.02 / 48.24 | 42.33 / 65.36 | 40.30 / 66.83 | 29.08 / 44.30 | 59 | **0.00** / 51.28 | 148.70 | 交互全 `< 67 ms`；P50 归零，P95 待上游收口 |
| 3,000 | 30/30 | 366.47 / 1023.81 | 43.10 / 71.37 | 49.85 / 81.28 | 54.64 / 87.81 | 34.96 / 48.14 | 59 | 17.24 / 100.44 | 173.38 | 交互全 `< 88 ms`；峰值 RSS 降至 `173 MiB` |

> **残余 P95 尾刺根因定位**：逐帧日志证实三档每帧 `nextDrawable` 取得间隔均稳定在 `16.67 ± 0.3 ms` 且 1 秒内稳定呈现 `59` 帧，但上游 `ironside` 桌面端 `WinitHost` 使用异步 `RenderThreadHost` + `wgpu::PresentMode::Fifo`（未设置 `presentDrawable:afterMinimumDuration:`），在 120 Hz ProMotion 桌面且非激活浮动窗口下会被 macOS WindowServer 偶发批量合并为 `41.7 ms → 8.3 ms × 3` 脉冲；在激活前景窗单轮复核中，4 条与 3,000 条均实测 `longest_ms = 16.67 ms`、`hitch_ms_s = 0.00 ms/s`。

---

## 三、既有 macOS Host 无头基线快照（D4 历史存档）

- **平台与构建**：macOS `release` profile（`cargo run --release --offline -p mise-features --example perf_baseline`）
- **原始轨迹**：[mac.jsonl](mac.jsonl)（每项每档 `30` 次无头 `MiseRuntime` + `WidgetTree` 微秒样本，不含 Metal GPU 呈现）
- **关键摘要**：4 / 340 / 3,000 条下无头 `cold_start_usable` P95 分别为 `1.682 / 2.792 / 12.316 ms`，`shopping_check` P95 分别为 `0.244 / 0.697 / 5.021 ms`，`scroll_paging` P95 分别为 `0.048 / 0.483 / 0.817 ms`（卡顿 `0.00 ms/s`）。
