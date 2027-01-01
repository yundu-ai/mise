# macOS & iPhone Release 真机性能测试

## macOS Release 真机测试

在仓库根目录运行。需要 macOS 图形会话、Xcode 工具链、Rust 与 Python 3。脚本会短暂前置 800 × 580 的测试窗口。保持屏幕解锁、无遮挡，不操作这些窗口。请避开编译和系统升级。

```sh
caffeinate -d python3 tools/performance/mac.py > mac.jsonl
python3 tools/performance/report.py < mac.jsonl
```

## iPhone 独立进程测试

安装含 `MiseProcessRun.swift` 的 Release 测试包，保持设备解锁，关闭其他针对同一应用的测试。驱动会结束已运行的 Mise，请先保存更改。只写新的输出文件。

```sh
python3 tools/performance/process_ios.py --device "$UDID" --app "$SIGNED_APP_PATH" --out-file cold.jsonl --trials 30
python3 tools/performance/report.py < cold.jsonl
```

每批先在手机临时目录创建一个 UUID 标记的隔离库目录，生成三档数据。随后每轮单独启动进程并复制相应档位。冷启动从系统提供的本进程创建时刻计至首个有效 Metal 帧，包含 UIKit 启动和测试库复制，不含造数、USB 命令、点按图标前的等待或设备重启。保留系统缓存。主机传入的 git 值仅标识采集工作树，设备在每轮采样结束后计算正在运行的主程序 SHA-256，与 --app 指向的本地签名包逐轮核对。

每轮记录进程号和启动标识，跨档检查重复。失败照录，连续三次失败停止。结束时只清理本批标记目录。每次重绘保留原始起点，layout_retries 统计测试宿主在前台触发的首帧重排次数。若全部提交均已回调且未呈现，等待 40、80、160、320、640 ms 依次重试，否则每次至少等 150 ms。总计最多五次，8 秒超时不变。若清理未确认，终端打印测试批次 UUID。保持同一测试包，用 `xcrun devicectl device process launch --device "$UDID" --console com.mise.app.yonjay -- --mise-perf-bench --process-run "$SESSION" finish 0 0` 只重试该批清理。检查流程可运行 `python3 -m unittest discover -s tools/performance`。在 Mac 上可用以下命令验证进程计时、参数边界与重排等待。

```sh
work=$(mktemp -d)
swiftc apps/mobile/ios/App/MiseProcessRun.swift tools/performance/test_recovery.swift -o "$work/recovery"
"$work/recovery"
```

## iPhone 同进程重挂载测试

在仓库根目录运行。需要通过 USB 连接已解锁并开启开发者模式的物理 iPhone、有效 Apple Development 签名证书与 Xcode 工具链。

```sh
python3 tools/performance/ios.py 30 --out-file ios.jsonl
python3 tools/performance/report.py < ios.jsonl
```

脚本会自动编译 `aarch64-apple-ios` Release 静态库与 `MiseApp.app`，安装到物理设备，仅在 `--mise-perf-bench` 启动参数下运行隔离临时目录 SQLite 样本库（绝不触碰用户真实厨房库），通过 `CAMetalLayer.nextDrawable` 与 `MTLDrawable.addPresentedHandler` 采集同口径 4 / 340 / 3,000 条 × 30 轮数据并拉回主机由 `report.py` 输出诊断。重挂载和缺少程序 SHA-256 的历史记录不能通过独立进程门禁，报告会返回非零。

## 采集和统计口径

默认每档 30 轮，传入数字可缩短预检。已执行 `cargo build --release -p mise-desktop --example performance` 时可传 `30 --built` 使用该构建。只给测试子进程加载用于观察 CAMetalLayer 的动态库。每档先在系统临时目录建立固定样本，使用 4 道内置菜和一餐采购，两端通过同一 Rust 编辑器动作创建其余菜谱，包含编号标题、青菜 200 g 和一个步骤。每轮使用全新数据库副本，Rust 端要求当前目录位于临时目录内且带有专用标识。脚本退出清理。样本不代表真实多图大库。

测试使用桌面组件、WinitHost、Metal 和磁盘 SQLite，入口为 `apps/desktop/examples/performance.rs`。它使用测试驱动替换常规启动器的计时线程与平台回调，不能覆盖签名包启动器、外设或系统输入法延迟。

- 第一行含软件、硬件和构建信息。后续每行是一轮。时间来自 CACurrentMediaTime，同一单调时钟，单位秒。marks 是发出请求前的时间，receipts 是父进程收到业务处理回执的时间。frames 依次为取得 drawable、Metal presentedTime、进程截至回调的最大 RSS 字节数。0 表示没有呈现，保留原始值，不将它当作成功。超过 250 ms 无回调会请求额外绘制，耗时仍累计，超时和无效轮次保留在 JSONL，并在 stderr 提示。
- cold 从创建进程到首个有效呈现，保留系统缓存。operable 从创建进程到首次切页回执，包含首帧后主动等待的 40 ms，也包含完成切页的时间，是可操作时间的上界。
- shop 和 check 按控件布局坐标派发鼠标按下及抬起，断言页面和勾选状态。restore 在进程内重新打开同一 SQLite，检查已购，再替换窗口状态。input 向语义键定位的搜索控件提交 IME 文字「面」并断言查询已更新。均自请求发出算到该操作回执之后新取得且成功呈现的首帧。测试进程按同一输出流中的 ACK 和 ACQUIRE 顺序标记操作，以取得时间关联 FRAME，排除回执前已在绘制的旧帧。该口径包含进程间通信，连续重绘时无法逐像素证明该帧已经含目标变化。带 ack 的指标只算到业务回执。
- scroll 在菜谱页中心附近按 60 Hz 连发 60 个滚轮事件，每次 80 像素，每三次换向。记录引擎内纵向滚动偏移发生变化的事件数和一秒内实际呈现的帧数。800 × 580 保证三档样本均有滚动空间。以输入周期 T=1/60 s 为基准，连续呈现间隔大于 1.5T + 0.5 ms 时累计超过 T 的部分，再除以滚动开始至结束的完整时长。手势首尾任一等待超过 100 ms 时均计入。scroll_zero 是滚动阶段呈现时间为零的回调数。scroll_head_ms 与 scroll_tail_ms 分别记录两端的等待。动态刷新率下，系统可合并事件，页面到边界可能停止滚动，原生系统卡顿指标须另测。
- P50、P95 使用最近秩，内存用每轮所有帧回调中最高值。报告检查轮次、动作回执、输入和样本数量。样本不足或任何一轮未完成均退出非零，重试不会抹去失败。门槛判断另见本次验收记录。

Mac 采集在连续三轮未完成后自动停止，已写入的轨迹保留。Mac 的 windows 数组记录初次取得 drawable 或收到零呈现回调后，主线程采样时的窗口状态。visible 为窗口可见标志，unoccluded 表示至少部分无遮挡，active_space 表示处于当前桌面，key 为键盘焦点。它们是异步诊断信号，不改变通过标准，也不能证明某一次丢帧的原因。
