# 05 · 工具链、模块拆分与构建环境陷阱

本章记录 Rust 模块拆分、Xcode/Apple 工具链、Cargo 并发锁、跨仓依赖、前端包管理与 HarmonyOS 构建过程中的典型故障。

### TOOL-01 · 拆分子目录模块后漏删或未暂存旧 .rs 引发 E0761，且 zsh glob 掩盖 HEAD 冲突
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2ca9d-b770-7f82-956d-8f9cc56b8757, magent:01a2caa1-7d1c-70d0-bf7e-f735ac20df67, magent:01a2c9a8-f47b-7ff2-9264-5b7826aec99a
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-01

1. **现象与上下文**：将 `crates/features/src/views/editor.rs` 拆分为 `views/editor/{mod,rows}.rs` 并提交 `f81a975` 后，工作区已删除 `editor.rs` 导致本地 `cargo test` 全绿，但 `git status` 仍留有未暂存的 ` D crates/features/src/views/editor.rs`；`git ls-tree HEAD` 中 `editor.rs` 与 `editor/mod.rs` 并存，干净检出必报 `error[E0761]`。
2. **排查过程**：对抗核验 Agent 最初运行 `git ls-tree -r --name-only HEAD crates/features/src/views/editor*` 时，zsh 将 `editor*` 展开为工作区仅存的 `editor/` 目录，险些漏判；改用不带 glob 的 `git ls-tree --name-only HEAD crates/features/src/views/` 才抓出冲突。
3. **方案与取舍**：通过提交 `4ecee00` / `234791e` 正式 `git rm` 清理旧 `views/editor.rs`。
4. **解决结果、验证与预防**：全仓 `git ls-tree -r HEAD --name-only` 零重复模块文件。拆分 `<module>.rs` 后提交前务必检查 `git status` 并用无 glob 的 `git ls-tree` 校验 `HEAD`。

### TOOL-02 · Xcode pbxproj 硬引用外部已删文件、build.rs 漏编 Swift 依赖且 C 头文件双份声明
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2ca6a-7a99-70c2-8c5c-c0792eab5774, magent:01a2ca67-c94d-7171-b674-8e93e815e9d2, codex:01a2cc21-887f-7070-9932-dc93b5bbaf65
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-02

1. **现象与上下文**：① `xcodebuild` 报错 `Build input file cannot be found: '.../ironside/platform-shells/ios/IronsideGlassTabBar.swift'`，或新增 `MiseAppleKit` 文件未同步进 target 报 `cannot find 'MiseShareInboxBridge' in scope`；② `apps/desktop/build.rs` 独立维护 `swiftc` 文件清单，加入 `CloudKitSyncTransport` 后因漏编 `MiseRustSyncBridge` 导致 `cargo test` 失败；③ `MiseBridge.h:55` 与 `build-ios.sh:76` 重复声明 C-ABI 签名。
2. **排查过程**：核查 `project.pbxproj` 确认残留了上游绝对/相对引用；核查 `apps/desktop/build.rs` 确认其脱离了 `Package.swift` 依赖图。
3. **方案与取舍**：`project.pbxproj` 改为引用本仓 `MiseGlassTabBar.swift` 与本地 SwiftPM `MiseAppleKit`；补全 `apps/desktop/build.rs` 的 Swift 源文件清单；记录 `build-ios.sh` 复用 `MiseBridge.h` 的去重建议。
4. **解决结果、验证与预防**：`xcodebuild` 与 `mise-desktop` 均编译通过。Xcode 工程禁止直接引用兄弟仓库 `.swift` 源文件。

### TOOL-03 · Apple 工具链命令坑：xctrace 附加真机必须用 PID、devicectl 截图参数与 Bundle ID 冲突
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` codex:01a2bf8b-826b-7110-a5ca-6df7ffb05ebf, claude-code:78f8bd84-411d-4c93-931f-f8f92a14a874, codex:01a2bf8b-825c-7700-aa95-97df422c58a2
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-03

1. **现象与上下文**：① `xctrace record --attach MiseApp` / `--attach com.mise.app.yonjay` 均报 `Cannot find process matching name`；② `xcrun devicectl device screenshot --device $D` 报 `Unknown option '--device'`；③ 真机签名 `com.mise.app` 报 `cannot be registered to your development team because it is not available`；④ 模拟器脚本写死旧 Bundle ID 导致新版未启动。
2. **排查过程**：实测确认 `xctrace` 需先用 `devicectl device info processes` 查 PID 后传 `--attach <PID>`；截图子命令为 `devicectl device capture screenshot`；`com.mise.app` 已被外部账号占用。
3. **方案与取舍**：脚本统一改为动态查询 PID 与 Bundle ID，并将 `PRODUCT_BUNDLE_IDENTIFIER` 替换为团队可用的 `com.mise.app.yonjay`。
4. **解决结果、验证与预防**：真机签名、安装、`devicectl` 截图与 `xctrace` 录制全部跑通。

### TOOL-04 · 本地路径依赖 ../ironside 并发变更与多 Agent 同改一 crate 阻塞编译
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` claude-code:b8539d53-5fc6-4bcf-bc91-074ec9f89be6, claude-code:agent-ac955eee78311b982, magent:01a2b319-5cda-7781-8c1a-8ef9d81c6ab3
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-04

1. **现象与上下文**：① 多会话并行修改 `../ironside` 期间，Mise 突然报 `E0432`（`TaskbarProgressState`、`AdaptiveFramePacer`）、`E0592` 重复定义或 `E0603` 可见性错误；② 多子代理按子目录并行开发同一 `mise-ui` crate 时，一方 `mod.rs` 已声明尚未落盘的子模块导致另一方 `cargo clippy` 持续报 `E0583` 阻塞。
2. **排查过程**：通过 `stat -f '%Sm'` 与 `git status` 确认 `../ironside` 处于他方重构中间态；确认同 crate 兄弟子目录并发无法隔离编译。
3. **方案与取舍**：不在 Mise 会话中盲目越界修改 `../ironside`，等待上游稳定或复制到 `/tmp` 隔离副本验证；多代理并发按 crate 边界切分所有权。
4. **解决结果、验证与预防**：上游落盘后原始依赖构建恢复通过。

### TOOL-05 · 多 Agent 并发抢占 Cargo target/ 构建锁及 rust-analyzer 缓存滞后误报
`batch` 2027-01-01 · `severity` medium · `status` open · `source` codex:01a2c5cd-9f1d-7101-9f6a-4f98e4229d5f, magent:01a2ca6a-ed5a-7962-8e93-597b4ac64179
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-05

1. **现象与上下文**：① 近 10 个并发 Cargo 进程竞争主工作区 `target/` 目录锁，持续卡在 `Blocking waiting for file lock on build directory`（超 6–11 分钟），迫使 Agent 临时手拼 `rustc --test` 并一度因漏链 `jsonschema`/`mise_plugins` 报错；② 重构删除符号 `AnimClockState` 后，IDE `rust-analyzer` 缓存未刷新仍报 `unresolved import` 假报错。
2. **排查过程**：`ps` 确认多 `cargo` 进程排队占锁；全仓 `grep` 与 `cargo check --workspace` 核实源码已无 `AnimClockState`。
3. **方案与取舍**：在验证文档如实注明绕过方式；建议只读/独立验证进程使用隔离 `CARGO_TARGET_DIR`（如 `/tmp/mise-target-<id>`），遇到疑似滞后报错先以 `cargo check` 为准再重启 LSP。
4. **解决结果、验证与预防**：52 项回归跑通，假报错核实排除。

### TOOL-06 · macOS 弹窗压测脚本 mac.py 30 干扰用户交互与自动锁屏中断
`batch` 2027-01-01 · `severity` medium · `status` partial · `source` magent:01a2cad0-f914-7830-9185-0c3f55f24836
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-06

1. **现象与上下文**：后台运行 `mac.py 30` 每轮冷启桌面窗口并置顶，导致用户使用 Mac 时屏幕持续弹窗闪烁（被用户多次打断质问）；随后自动锁屏触发 `Metal capture stopped: unlock the active Mac session before measuring.` 退出。
2. **排查过程**：`mac.py` 依赖可见 Metal 图形会话与前台独立窗口，与日常桌面操作冲突。
3. **方案与取舍**：立即 `kill` 压测进程，并约定未获用户明确授权独占桌面窗口期前禁止自动启动弹窗压测。
4. **解决结果、验证与预防**：弹窗进程已停止。涉及拉起前台 GUI 窗口的桌面压测必须在启动前向用户申请独占窗口期。

### TOOL-07 · mdsg 拦截 Insets::new 字面量、zsh 变量未分词及内网 npm 源供应链策略拦截
`batch` 2027-01-01 · `severity` low · `status` resolved · `source` magent:01a2bb43-b36b-7bf1-952c-6d6e1e27bdde, magent:01a2ba3e-b54b-7962-9e02-3db604cdde60
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-07

1. **现象与上下文**：① `mdsg --json check` 报 `no-raw-insets`（`exit: 5`）拦截了 `crates/features/src/adaptive.rs:102` 的 `Insets::new(...)` 字面量；② zsh 中 `MISE_CRATES="-p mise-core ..."; cargo fmt $MISE_CRATES` 报错 `package ' mise-core -p mise-store ...' is not a member`；③ `apps/web` 执行 `pnpm add` 在内网镜像 `r.npm.sankuai.com` 报 `ERR_PNPM_NO_MATCHING_VERSION: No matching version found for cf@^1.4.0` 与供应链策略校验失败。
2. **排查过程**：`mdsg` 禁止非 `theme/` 模块出现 `Insets::new` 字面量；zsh 默认关闭 `SH_WORD_SPLIT`；内网 npm 镜像 `cf` 最高版本为 `1.0.0-rc.7`。
3. **方案与取舍**：将 `Insets::new` 封装为 `LayoutMetrics::master_pane_insets(self)`；多 crate 参数改用 zsh 数组 `"${MISE_CRATES[@]}"`；安装前先用 `pnpm view <pkg> versions` 核对可用版本。
4. **解决结果、验证与预防**：`mdsg`、`cargo fmt` 与 `apps/web` 构建均通过。

### TOOL-08 · HarmonyOS wgpu Debug EGL 崩溃、缺失 EGL_PLATFORM_OHOS_KHR 与 SONAME 丢包
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` dsh:session-84a3f858-7816-4a7e-9116-3af1dfad8213
- 📎 excerpt: [evidence.gz](./evidence.gz) → TOOL-08

1. **现象与上下文**：① HarmonyOS 模拟器 Debug 包在 `eglCreateContext` 段错误，Huawei nova 17 真机报 `eglCreateWindowSurface error` 并触发 `MISE_PANIC: In Surface::configure: Invalid surface`；② HAP 启动在 `aboutToAppear` 崩溃，`llvm-readelf -d` 显示 `DT_NEEDED` 写死了宿主机绝对路径，改用 `IMPORTED_NO_SONAME` 后 hvigor 漏打包 `libironside_ui.so`（HAP 从 36MB 骤降至 1.5MB）。
2. **排查过程**：分析 `cppcrash`/`hilog` 发现模拟器软件 GL 触发 `wgpu` Debug EGL 上下文空指针，且上游 `wgpu-hal 26.0.6` 未请求 `EGL_PLATFORM_OHOS_KHR (0x34E0)`；Rust `cdylib` 产物缺少 `SONAME` 导致 CMake `IMPORTED_SONAME` 失效。
3. **方案与取舍**：通过 `[patch.crates-io]` 引入 `third_party/wgpu-hal` 补丁在 OHOS 请求 `EGL_PLATFORM_OHOS_KHR`；联调使用 Release 构建并补充 `prime_surface_frame()`；构建阶段为 `libironside_ui.so` 注入 `-Wl,-soname,libironside_ui.so`。
4. **解决结果、验证与预防**：真机与模拟器稳定运行且 `libironside_ui.so` 正常打入 HAP。升级 `wgpu` 时须核验 OHOS 补丁。
