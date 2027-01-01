# 02 · 跨端渲染、原生桥与设备适配

本章记录 iOS、macOS 与 HarmonyOS 端壳在渲染管线、视口同步、手势桥接、原生控件与系统扩展上的工程陷阱。

### DEPLOY-01 · Debug 构建未优化底层依赖，导致 iPhone 真机每次点击微卡顿 267ms
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2bf8b-8270-7322-914b-a667f43df5c8, claude-code:531a3011-a44c-4f5c-a45a-0cf2d8c88d64
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-01

1. **现象与上下文**：物理 iPhone 17 Pro 运行 Debug 构建时点击与切屏明显卡顿，`xctrace` Time Profiler 录得 26 次微卡顿（平均 `267ms`），`touchesBegan` 最大 `285ms`；同代码切换 Release 构建后 hang 次数归零（`No Data`）。
2. **排查过程**：分析调用树发现每次点击触发整屏重建与全树布局，`ironside`、`taffy`、`cosmic-text`、`harfrust` 在 `opt-level = 0` 下字体表解析与文本整形开销极高。
3. **方案与取舍**：在根 `Cargo.toml` 增加 `[profile.dev.package."*"] opt-level = 3`，仅优化第三方与底层引擎依赖，保持 `mise-*` 自身 crate 为 `opt-level = 0` 以保留增量编译速度。
4. **解决结果、验证与预防**：真机重装带依赖优化的 Debug 版重录 40 秒 `xctrace`，hang 次数从 26 次降至 0 次（`touchesBegan` 最大 `82ms`）。注意 Debug 优化结果不能替代 ADR-0013 的 Release 真机最终基线。

### DEPLOY-02 · 移动桥接硬编码 viewport_width = 1040.0，导致 iPhone 按桌面 3 列排版并裁切
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2bf8b-8270-7322-914b-a667f43df5c8, claude-code:78f8bd84-411d-4c93-931f-f8f92a14a874
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-02

1. **现象与上下文**：App 在 iPhone 17 Pro 真机首次启动后，`devicectl` 截图显示菜谱库出现了 3 列布局且第 3 道菜被右边界裁切（桌面 `mdsg` 截图正常）。
2. **排查过程**：排查发现移动桥接调用 `MiseApp::with_demo_library()` 启动时，内部将 `viewport_width` 硬编码为桌面默认 `1040.0`，且首帧前未同步宿主真实逻辑宽度。
3. **方案与取舍**：在移动 FFI 初始化改用移动端安全占位宽度，并在宿主页 `viewDidLayoutSubviews` 通过 `mise_mobile_set_viewport_width` 实时回传逻辑宽度到 Rust 状态。
4. **解决结果、验证与预防**：真机重装截图复验，iPhone 竖屏恢复为 2 列完整显示。跨端共享状态严禁以桌面 `1040.0` 作为移动端冷启动默认值。

### DEPLOY-03 · iOS 多指触控桥接传入 pointer_id = 1 导致单指拖拽滚动完全失效
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2bf8c-a0fa-7271-bbeb-3f7217e09e63
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-03

1. **现象与上下文**：在 iPhone 模拟器验证列表连续下滑按需加载时界面完全滑不动，`MiseAppDelegate.swift` 调用了 `ironside_app_on_multi_touch(h, 1, phase, ...)`。
2. **排查过程**：排查 `../ironside/crates/ui/src/app_controller/mobile/input/touch.rs` 发现，`on_multi_touch` 仅当 `active_touch_count() <= 1 && pointer_id == 0` 时才转发给 `on_touch_at(...)` 执行单指滚动；传入 `pointer_id = 1` 使 `single_changed` 恒为 `false`。
3. **方案与取舍**：将 `MiseAppDelegate.swift` 中主指 `pointer_id` 修正为 `0`，并在单指主链路直接调用 `ironside_app_on_touch_at`。
4. **解决结果、验证与预防**：iPhone 模拟器跑通连续下滑手势，第 12/13/17 道菜顺利触发按需加载。

### DEPLOY-04 · macOS 120Hz ProMotion 非激活浮动窗下异步 PresentMode::Fifo 触发 WindowServer 脉冲合并跳帧
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2cad0-f914-7830-9185-0c3f55f24836
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-04

1. **现象与上下文**：在 `Mac15,7`（Apple M3 Pro · macOS 27.0.1 · 120Hz ProMotion）运行 `mac.py 30` 时，三档滚动卡顿 P95 达 `51.28–100.44 ms/s`，且 4 条轻载（`85.48 ms/s`）比 340 条（`51.28 ms/s`）更卡；相同代码在物理 iPhone 17 Pro 120Hz 下 `90/90` 轮卡顿均为 `0.00 ms/s`。
2. **排查过程**：逐帧日志显示 `nextDrawable` 间隔稳定在 `16.67 ± 0.3 ms`，排除 Rust 计算耗时；定位根因在于上游 `../ironside` 在 macOS 使用异步 `wgpu::PresentMode::Fifo`（默认 3 个在途 drawable），在非激活浮动窗下被 WindowServer 合并为 `41.7–58.3 ms → 8.3 ms × 3` 脉冲。
3. **方案与取舍**：在 `../ironside/crates/render/gpu/src/renderer/mod.rs` 针对 macOS 将 `desired_maximum_frame_latency` 设为 `1`。
4. **解决结果、验证与预防**：3 轮预检（`mac-pacer-check3.jsonl`）中，4 条与 340 条滚动卡顿 `P50/P95/max` 均降至 `0.00 / 0.00 / 0.00 ms/s`，3,000 条中位数 `0.00 ms/s`。

### DEPLOY-05 · macOS 原生控件坐标二次翻转与系统深色模式未同步，导致界面颠倒、下拉框消失
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2bb87-0dbe-7f83-9c76-9c79d3795d1f
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-05

1. **现象与上下文**：macOS 编辑页底部 `Keep Screen Awake` 开关跑到最上方，`Title`/`Base Servings` 掉到下方；浅色界面出现深色输入框，`Visibility` 下拉框（`NSPopUpButton`）完全消失，备注框呈纯黑无边框矩形且响应延迟。
2. **排查过程**：`winit` 的 macOS `WinitView` 重写了 `isFlipped == true`（左上角原点），而 `../ironside` 的 `MacOsNativeViewHost` 无条件按 Cocoa 左下角原点执行 `content_height - (y + h)` 翻转，造成二次翻转；同时 AppKit 子视图未同步 `NativeControlDescriptor.is_dark`，且 `NSTextView` 裸挂无 `NSScrollView` 边框及事件循环唤醒回调。
3. **方案与取舍**：在 Ironside 新增 `logical_to_view_rect` 按 `parent_view.isFlipped()` 自动选择坐标映射；为 6 类 AppKit 控件统一同步 `NSAppearanceNameAqua`/`DarkAqua`；将 `TextArea` 包进带 `BezelBorder` 的 `NSScrollView` 并接入 `MacOsControlObserver`。
4. **解决结果、验证与预防**：新增 6 个编辑页原生控件坐标顺序与明暗外观回归测试全部通过。修改 `../ironside` 后须同步推送兄弟仓库以免 CI 缺失修复。

### DEPLOY-06 · 位图纹理同步关闭渲染线程 + 60Hz 后台深拷贝全量状态导致 macOS 严重卡顿
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2bb87-0dbe-7f83-9c76-9c79d3795d1f
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-06

1. **现象与上下文**：用户在 macOS 桌面端操作时明显卡顿（「快给我卡死了」），且英文粗体/半粗体字距异常宽（如 `Save  Recipe`）。
2. **排查过程**：定位三大热点：① `mise-desktop` 传入内置菜谱纹理后，Ironside 关闭了解耦渲染线程退回主线程同步 `WindowRenderer::Direct`，每帧阻塞等待 Metal VSync `get_current_texture()`；② `apps/desktop/src/main.rs` 后台线程常驻 60Hz 唤醒主循环并调用 `get_untracked()` 深拷贝整份 `MiseUiState`；③ `CosmicTextMeasurer::measure()` 无缓存且 `sans-serif` 在 SemiBold 回退到带宽空格字体。
3. **方案与取舍**：为 `RenderThreadHost` 新增高优先级 `SyncTextures` 命令保持解耦渲染线程；`main.rs` 改用 `with_untracked` 零拷贝读取与 `Effect` + `Condvar` 按需唤醒；`CosmicTextMeasurer` 增加 1024 项缓存，macOS 优先选用 `Helvetica Neue` 与 `Menlo`。
4. **解决结果、验证与预防**：活体进程 `sample` 采样显示空闲 CPU 降至 `0.0%`（1702/1702 采样全在睡眠）。

### DEPLOY-07 · iOS 灵动岛仅设 staleDate 到期不关闭，且取消与异步创建存在复活竞态
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c3e4-defa-74d0-a878-07fe78555cc6
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-07

1. **现象与上下文**：iPhone 真机实测发现：（1）计时器在系统创建 Live Activity 异步挂起期间若收到取消或 `endAll()`，迟到的创建回调仍写入 `tracked[timerId]` 把已取消的灵动岛复活；（2）`MiseTimerLiveActivity.swift` 仅设 `staleDate` 而未主动调用 `activity.end(..., dismissalPolicy: .immediate)`，到期后主屏与锁屏灵动岛持续不消失。
2. **排查过程**：在 `ExtensionsAndTimersTests.swift` 注入 `beforeStart` 钩子复现取消竞态（6 failures）；真机跑 65 秒计时查询 `Activity<MiseCookingTimerAttributes>.activities` 确认到期后系统仅标 stale。
3. **方案与取舍**：引入 `pendingStarts: [String: UUID]` 令牌并在迟到回调中立即 `endActivity`；按最早截止时间调度结束任务，并在 `MiseAppDelegate` 恢复前台时清理已到期非暂停活动。
4. **解决结果、验证与预防**：AppleKit 全部测试与 iPhone 17 Pro 真机复测通过（`visibleAfterDeadline=false`、`afterActivation count=0`）。ActivityKit 不能依赖 `staleDate` 自动退场。

### DEPLOY-08 · iOS Share Extension 用 try? 吞掉 App Group 写入失败，导致用户误以为收录成功
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c3e4-defa-74d0-a878-07fe78555cc6
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-08

1. **现象与上下文**：`apps/mobile/ios/Extensions/ShareExtension/MiseShareViewController.swift` 的 `deliver` 执行 `_ = try? store.enqueue(...)` 后无条件调用 `finish()` 关闭扩展窗口。当 App Group 容器不可用（如 Personal Team 签名无权限）或磁盘写入失败时，窗口直接关闭，用户误以为菜谱已收录。
2. **排查过程**：排查隔离签名包 App Group 空列表问题时发现异常路径静默吞错，随后在 `ExtensionsAndTimersTests.swift` 新增 `testShareRetainsSourceAcrossUnavailableContainerAndWriteFailure` 固化失败场景。
3. **方案与取舍**：改为仅当 `store.enqueue` 成功落盘才自动关闭；失败时保留原始内容与来源 URL，在扩展界面提示失败原因并提供「重试」「复制原文」「取消」。
4. **解决结果、验证与预防**：`MisePendingInboxStore` 相关单测通过。系统扩展跨进程队列写入严禁 `try?` 吞错后直接关闭视图。

### DEPLOY-09 · 收录页原生 MediaPicker 按钮未对齐行高与居中样式，高度矮于相邻 TapPill
`batch` 2027-01-01 · `severity` low · `status` resolved · `source` magent:01a2ca9c-b184-7f31-806d-5be0a8588c9c, magent:01a2ca8d-f88f-7810-ad8a-d319c3846ca8
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-09

1. **现象与上下文**：`desktop-inbox-sync-en-light.png` 截图中，「Scan Photo / Screenshot」原生 `MediaPicker` 按钮明显矮于两侧的「Save and review」与「Review Drafts」`TapPill` 按钮，且在 `TOUCH_MIN_HEIGHT` 容器内偏上对齐。
2. **排查过程**：静态审计与单元测试未报错，目视检查 `mdsg` 真实截图并对照 `crates/features/src/views/capture_sync/mod.rs:81-106` 定位外层包装容器缺少居中与尺寸约束。
3. **方案与取舍**：为 `MediaPicker` 外层容器补齐 `Flex(Row, Center, Center)`、陶土橙背景、`Radius::MD` 与 `ControlSize::TOUCH_MIN_HEIGHT`（44pt）。
4. **解决结果、验证与预防**：重跑 `mdsg` 22 张截图并目视确认三个按钮高度、圆角与垂直基线一致。`.native()` 控件与自绘控件混排必须目视核验 `mdsg` 截图。

### DEPLOY-10 · HarmonyOS 真机黑屏（1 draw call）伪装成 GPU 故障，实为数据目录初始化失败落入 storage_error
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` dsh:session-84a3f858-7816-4a7e-9116-3af1dfad8213
- 📎 excerpt: [evidence.gz](./evidence.gz) → DEPLOY-10

1. **现象与上下文**：Huawei nova 17 真机修复 EGL 后进程存活、`present`/`swap_buffers` 均返回成功，但手机屏幕与 `hdc` 截屏仍全黑。
2. **排查过程**：排查一度聚焦于 `EGLConfig` 与 sRGB FBO `glBlitFramebuffer`，直到在渲染层统计 draw call 数量，发现模拟器首帧 96 个 draw call 而真机连续 4 帧只有 1 个 draw call；随即排查应用状态，发现真机未能打开 `/data/storage/el2/base/files/mise`，回落到仅渲染单背景节点的 `storage_error` 空场景。
3. **方案与取舍**：补齐可写数据目录路径与 `Mise runtime opened: recipes=4` 启动日志并验证重启持久化。
4. **解决结果、验证与预防**：真机恢复 92–103 个 draw call 并完整跑通首页、详情页、买菜 Tab 与中文搜索。「GPU 提交成功但黑屏」时应先查 draw call 数以区分渲染失败与业务空/错误页。
