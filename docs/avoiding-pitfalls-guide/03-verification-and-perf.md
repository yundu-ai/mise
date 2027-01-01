# 03 · 验证门禁、真机剖析与性能压测陷阱

本章记录性能测量失真、真机剖析误判、对抗验收拦截的伪证据以及端到端交互测试遗漏。

### VER-01 · 跨进程 Python time.sleep 节拍抖动与多线程非原子写 stderr 导致 InvalidScroll 假阳性
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` magent:01a2cad0-f914-7830-9185-0c3f55f24836
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-01

1. **现象与上下文**：macOS 滚动压测早期样本中频繁出现 `InvalidScroll` 或偶发 `30–51 ms` 帧间隔尾刺。
2. **排查过程**：检查日志与驱动链路发现两个工具自身缺陷：① `tools/performance/present.m` 主线程输出 `ACK` 与 Metal 回调线程输出 `FRAME` 非原子写入 `stderr`，多线程行交错损坏格式；② Python `time.sleep` 驱动 60Hz 滚轮存在 `30–51 ms` OS 调度抖动。
3. **方案与取舍**：将 `present.m` 日志改为 `snprintf` 拼接整行后单次原子 `write(STDERR_FILENO, ...)`；将 60Hz 滚轮节拍移入 `apps/desktop/examples/performance.rs` 进程内线程使用 `std::time::Instant` 定时；`mac.py` 每轮校验 `report.metrics(row)` 完整性。
4. **解决结果、验证与预防**：重跑 `mac.py 30` 三档均达成 `30 trials, 0 incomplete`，消除了日志交错导致的 `InvalidScroll`。

### VER-02 · Mac Metal 压测把 presentTime == 0.0 计入有效帧，且 iPhone 压测控制器未释放根信号致 RSS 飙升
`batch` 2027-01-01 · `severity` high · `status` partial · `source` codex:01a2c3e4-defa-74d0-a878-07fe78555cc6
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-02

1. **现象与上下文**：Mac 压测部分轮次收到绘制回执但 Metal 返回 `presentTime == 0.0`（无法证明屏幕实际显示），原脚本将其混入首次可见反馈；同时 iPhone 90 轮重复压测峰值 RSS 高达 `687.61 MiB`。
2. **排查过程**：排查 Mac `retest.jsonl` 发现 `[timestamp, 0.0, rss]` 记录；排查 iPhone 内存发现移动端测试控制器在作用域外创建了根 `Signal`，仅丢弃控制器句柄不会释放信号及其持有的整套界面状态。
3. **方案与取舍**：Mac 侧排除 `presentTime == 0.0` 样本并按操作回执与 Metal 取帧顺序关联；iPhone 侧在重置隔离目录时显式释放根信号并清空线程句柄（新增 `perf_reset_releases_the_previous_benchmark_signal` 回归）。
4. **解决结果、验证与预防**：iPhone 同机 90 轮压测峰值 RSS 从 `687.61 MiB` 降至 `193.61 MiB`（下降约 72%）；因 Mac 大库卡顿 P95 仍为 `26.32 ms/s` 与偶发首帧超时，D4 当时保持未放行。

### VER-03 · D4 iOS 性能驱动绕过点击命中与输入桥、同进程继承 ru_maxrss 峰值且失败行缺 run 崩溃脚本
`batch` 2027-01-01 · `severity` high · `status` open · `source` codex:01a2cc0e-56cb-7501-9c74-c7ca9bb25736, codex:01a2cc0e-2696-7672-890c-3800c08b1ae7
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-03

1. **现象与上下文**：审查提交 `764b3ab` 的 iOS 性能测试驱动（`perf.rs` + `MisePerfHarness.swift`）发现三处使验收失效的测量失真与脚本崩溃。
2. **排查过程**：① `apps/mobile/ffi/src/perf.rs:168,181,218` 直接修改 `st.screen`、调用 `toggle_shopping_item` 与 `set_search_query`，Swift 端第 454–459 行随后手动 `render_frame` 并记 `ACK true`，即使点击命中或 `IronsideTextInputBridge` 完全失效也能拿到成功回执；② `MisePerfHarness.swift:433-440,550` 同进程按 `[3000, 340, 4]` 顺序测试并读取 `getrusage(RUSAGE_SELF)` 的 `ru_maxrss`（进程历史高水位），使小档位直接继承 3000 档峰值；③ `MisePerfHarness.swift:565` 失败记录缺少 `run` 字段，导致 `tools/performance/report.py:47` 抛出 `KeyError: 'run'`。
3. **方案与取舍**：只读审查指出需改为真实坐标触摸与输入桥触发、按独立进程或 `phys_footprint` 隔离内存归因、并在汇总脚本中分列失败记录。
4. **解决结果、验证与预防**：该审查问题作为待办留存。性能驱动必须走真实输入通路，同进程多档位压测禁止用 `ru_maxrss` 归因单档内存。

### VER-04 · 验证门槛降级：空库 doctor 冒充 CLI 门禁、新增 #[ignore] 测试与弱断言名不副实
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2ca82-641c-7c12-a0a0-2e7014cc9497, magent:01a2ca67-c94d-7171-b674-8e93e815e9d2, codex:01a2cbfa-11d2-7263-a94b-8737102a488b
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-04

1. **现象与上下文**：对抗性验收（`Refuted`）与 `code-review` 拦截到多起假阳性证据：① CLI 启动门禁只在空目录跑 `mise-cli doctor`（输出 3 行）；② `crates/features/tests/shopping.rs:111` 新增 `release_performance_baseline_matrix` 带有 `#[ignore]`；③ `rehearsal-ledger.md:19` 引用已删除的 `inbox_tests.rs`；④ `large_library_search_rebuilds_only_the_visible_page` 仅断言最终 3 条标题，无法捕获先构建全量 3000 条再裁剪的回归，且壳层测试仅交替 15 次无 GPU 呈现无法冒充 D4。
2. **排查过程**：逐项比对验证日志、磁盘路径与规格要求后确认门禁失真。
3. **方案与取舍**：在隔离目录实跑 `mise-cli` 真实 `export`/`validate` 与 `mcp --transport stdio` 业务查询并双次对比；将性能基准迁至独立 `crates/features/examples/perf_baseline.rs`；修正账本路径至 `inbox/tests.rs`。
4. **解决结果、验证与预防**：前 3 项已在复验会话（`magent:01a2ca8c-df18-70c2-a984-193d50325680`）确认通过（`Not Refuted`）。

### VER-05 · 根组件全状态订阅 + 布局阶段重复解析字体表占真机 Trace 自身耗时 41%
`batch` 2027-01-01 · `severity` high · `status` partial · `source` codex:01a2bf8b-826b-7110-a5ca-6df7ffb05ebf, claude-code:d1bbeeeb-1782-4b90-8b8a-7994864faf33
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-05

1. **现象与上下文**：用户在 iPhone 17 Pro 真机反馈「点 Recipe 按钮的时候会卡一下，没其他的 Library Cook Edit AI Drafts 跟手」。Debug `xctrace` 主线程出现 `285.32 ms` 卡顿。
2. **排查过程**：用 `xcrun xctrace show --track ... --calltree 'Profile'` 导出调用树，发现 `DesktopApp::flush_changes` 占主线程窗口耗时的 `73.8%–97.4%`，其中 `read_fonts::font_data` 字体解析占整条 trace 自身耗时的 `41%`（`10.6s / 25.6s`）。根因是 `MiseApp::build` 订阅整棵状态信号触发全屏重建与全树重排。
3. **方案与取舍**：构建 Release 包排除 Debug 放大效应并设计桌面端等价基准；避免根组件粗粒度订阅大状态信号并在 Ironside 文本测量层缓存字体。
4. **解决结果、验证与预防**：已定位并量化瓶颈，因真机 USB 断连未能重录 Release trace，真机 Release 验证与细粒度订阅优化在性能专项跟进。

### VER-06 · macOS 性能自动化 SearchBar 未先设语义焦点导致 IME 提交不更新搜索词
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` codex:01a2c5cd-7ed0-71f0-8497-bbab38d59279
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-06

1. **现象与上下文**：`apps/desktop/examples/performance.rs` 首轮窗口测试中，发送 IME 事件后搜索词未更新，被测试断言捕获。
2. **排查过程**：检查 `../ironside/crates/widget/src/controls/native_slots/search_bar.rs` 发现 `SearchBar` 内部构造带 `SemanticKey` 的 `TextInput`，未先通过控件语义标识获得焦点时直接派发 `ImeEventKind` 无法路由到输入框。
3. **方案与取舍**：在测试驱动中先按语义标识设置搜索焦点，并将输入事件替换为 `Key` 键盘事件，同时将直接更新状态的结果分开统计。
4. **解决结果、验证与预防**：键盘事件成功触发搜索词更新与真实 Metal 呈现帧采样。

### VER-07 · 只测静态页面漏掉快速切页与输入流，暴露原生输入框串页、残留旧词与行距塌陷
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c0bf-4d37-7750-80fb-5a64c5ecfe92
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-07

1. **现象与上下文**：用户连续三次纠正：只看静态打开页面，漏掉了输入/清空/收起键盘/快速切页流程。快速切换 TabBar 并甩动页面时，鸿蒙真机第 4 帧收录输入框盖住菜谱标题、第 5 帧搜索框串进收录卡片，iOS 收录内容滑进状态栏；点「清空」后原生输入框仍留旧词；点击 `textarea` 后两行文字中心距从 76px 塌陷到 55px。
2. **排查过程**：连续帧采样发现原生输入框与 GPU 表面分离且触摸先到原生表面，导致失焦回调有时不执行；ArkUI 原生输入框未锁定行高。
3. **方案与取舍**：统一由下层触摸层处理页面手势与失焦、同步清空原生输入框文本，并将原生输入框字号与行高锁定为 `15 fp` / `24 fp`；避免与后台长文本滚动测试共用同一设备。
4. **解决结果、验证与预防**：连续 24 帧与 7 次快速切页甩动复测无串页、行距稳定。含 `.native()` 输入岛的页面必须做「快速切页 + 甩动 + 输入/清空/失焦」连续帧压测。

### VER-08 · iPhone 真机锁屏或 USB 断连导致 devicectl 截屏全黑及 CoreDeviceError 1011 误判
`batch` 2027-01-01 · `severity` low · `status` resolved · `source` codex:01a2bf8b-8270-7322-914b-a667f43df5c8, codex:01a2bf8b-826b-7110-a5ca-6df7ffb05ebf
- 📎 excerpt: [evidence.gz](./evidence.gz) → VER-08

1. **现象与上下文**：① 验证 iPhone 横竖屏旋转后 `devicectl` 截得全黑画面而进程仍在运行；② 长耗时构建后 `devicectl device install/launch` 报错 `ERROR: This device is not currently reachable. (com.apple.dt.CoreDeviceError error 1011 (0x3F3))`。
2. **排查过程**：① 唤醒亮屏并重启 App 后截图正常，证实全黑为平放自动锁屏熄屏所致；② 运行 `devicectl list devices` 显示 `unavailable`，`ioreg -p IOUSB` 确认设备从物理 USB 总线断开。
3. **方案与取舍**：先检查设备亮屏解锁与 USB 物理连通性，再归因渲染或构建问题；不伪造断连后的真机通过结论。
4. **解决结果、验证与预防**：亮屏后截图恢复；真机调试前应确认屏幕常亮解锁并校验 `ioreg -p IOUSB` + `devicectl list devices`。
