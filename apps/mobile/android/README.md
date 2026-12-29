# Mise Android 壳

`apps/mobile/android` 是 Mise 的 Android 宿主工程（Gradle 多模块），复用 Ironside 的 Android shell 模板
（`ai.yundu.ironside.IronsideActivity`：SurfaceView + Choreographer 渲染循环 + 触摸/IME/无障碍/控制面 JNI），
并在其上接入 Mise 自己的 Rust 移动 FFI（`mise-mobile-ffi`）。

## 目录结构

```
apps/mobile/android/
├── settings.gradle.kts            # 模块：:ironside-shell、:app
├── build.gradle.kts               # AGP 8.7.2 / Kotlin 2.0.21
├── gradle.properties
├── local.properties               # 本机 SDK 路径（不入库）
├── jni/
│   ├── ironside_jni.c             # 来自 Ironside 模板的 Layer A 热路径 JNI（未改动）
│   └── IronsideBridge.h           # 同上
├── ironside-shell/                # com.android.library，产物 libmise_jni.so
│   └── src/main/
│       ├── AndroidManifest.xml
│       ├── java/ai/yundu/ironside/
│       │   ├── IronsideActivity.kt        # 仅改 companion init：loadLibrary("mise_jni")
│       │   ├── IronsideAccessibilityProvider.kt / IronsideOsCapabilities.kt
│       │   ├── IronsideNativeIslandHost.kt
│       │   └── generated/IronsideControlPlane.kt
│       └── cpp/
│           ├── CMakeLists.txt             # 链接 libmise_mobile_ffi.a + ironside JNI + mise_bridge_jni.c
│           ├── ironside_control_jni_gen.c # 来自 Ironside 模板（未改动）
│           ├── mise_bridge.h              # mise_mobile_* 的 C 声明
│           └── mise_bridge_jni.c          # Mise 新增的 JNI 包装
└── app/                           # com.mise.app，可安装的 APK
    └── src/main/
        ├── AndroidManifest.xml
        └── java/com/mise/app/MiseActivity.kt  # Mise 入口：数据目录、工厂注册、viewport、100ms tick
```

## 与 Ironside 模板的差异

| 项 | Ironside 模板 | Mise Android 壳 |
| --- | --- | --- |
| 共享库加载 | `loadLibrary("ironside_ui")` + `loadLibrary("ironside_jni")` | 仅 `loadLibrary("mise_jni")`（`libironside_ui.so` 已不再需要） |
| Rust FFI 形态 | `ironside-mobile-ffi` cdylib（`libironside_ui.so`） | `mise-mobile-ffi` staticlib，直接链入 `libmise_jni.so` |
| 入口 Activity | `ai.yundu.ironside.IronsideActivity` | `com.mise.app.MiseActivity`（继承 IronsideActivity） |
| Mise 专属桥接 | — | `mise_bridge_jni.c` → `mise_mobile_register / set_viewport_width / tick / handle_back / set_preferred_locales` |
| 数据目录 | JNI 默认解析 | Kotlin 在 `onCreate` 前设置 `MISE_DATA_DIR=filesDir/mise-data` |

说明：

- Kotlin 包名仍保持 `ai.yundu.ironside`，因为 JNI 函数名由 `Java_ai_yundu_ironside_...` 绑定，无需改动。
- 选用静态库链接的原因：Rust cdylib 的导出表只包含本 crate 的符号；`ironside-ui` 里 `ironside_app_*`
  等依赖符号不会从 `mise_mobile_ffi` 的 cdylib 导出。静态链入同一个 `.so` 可保证只存在一份 Rust 全局状态。
- `mise_mobile_tick(dt_ms)` 驱动做菜计时器与草稿动画，`MiseActivity` 以 100 ms 间隔在主线程调用，
  返回 `true` 时立即请求重绘与无障碍同步。
- `MiseActivity` 还会在 surface 变化时调用 `mise_mobile_set_viewport_width(width / density)` 维持响应式布局宽度。
- 系统返回键：`MiseActivity.onBackPressed()` 先调用 `nativeMiseBack()` → `mise_mobile_handle_back()`
  （`apps/mobile/ffi/src/lib.rs`），在应用内按 `RecipeDetail → Library`、`EditRecipe/Cooking → 详情或 Library`、
  `DraftReview → InboxSync` 回退并请求重绘；无应用内可退路径时交还系统（回桌面）。
- 硬件键注入：`IronsideActivity.dispatchKeyEvent()` 在 IME 激活时把物理键盘 / `adb shell input text`
  的字符、删除、回车、Tab、Esc 转交引擎（软键盘仍走 `IronsideInputConnection`），`adb shell input text` 现在可直接输入到聚焦的文本框。
- 图标矢量化：界面图标不再依赖系统字体符号。Mise 侧 `crates/features/src/icons.rs`（`MiseIcon` + `icon_node`）
  用 Ironside `VectorGraphicData` 绘制主题切换（月/日/半圆对比度）、底部 Tab（时钟/菜篮/书本/收件箱）、
  引导角色图标、退出 ✕、计时器时钟等；Ironside `crates/widget/src/controls/chevron.rs` 绘制日期/下拉选择器箭头
  （改动了本地 `D:\Codes\github\ironside` 的 `widget` crate：`controls/chevron.rs` 新增、`forms/select.rs`、`pickers/date.rs` 使用）。

## 构建

前置（一次性）：

- JDK 17+（本机验证 JDK 21）
- Android SDK：`platforms;android-35`、`build-tools;35.0.0`、`platform-tools`、`cmake;3.22.1`、`ndk;27.2.12479018`
- Rust 目标与工具：`rustup target add aarch64-linux-android`、`cargo install cargo-ndk`
- Gradle 8.9（可用仓库内 Wrapper）

环境变量：

```powershell
$env:ANDROID_HOME = 'D:\DevelopmentTools\android-sdk'
$env:ANDROID_NDK_HOME = 'D:\DevelopmentTools\android-sdk\ndk\27.2.12479018'
$env:JAVA_HOME = 'D:\DevelopmentTools\jdks\jdk-21.0.12.1'
```

构建并安装：

```powershell
cd apps/mobile/android
.\build-android.ps1 -Install        # 交叉编译 Rust 静态库 + Gradle 打包 + adb 安装并启动
```

或手动分步：

```powershell
# 1) 仓库根目录：Rust 侧交叉编译（产物在 target/aarch64-linux-android/release/libmise_mobile_ffi.a）
cargo ndk -t arm64-v8a build -p mise-mobile-ffi --release --target aarch64-linux-android

# 2) Android 工程：打包 Debug APK
cd apps/mobile/android
.\gradlew.bat :app:assembleDebug

# 3) 安装与启动
adb install -r app\build\outputs\apk\debug\app-debug.apk
adb shell am start -n com.mise.app/.MiseActivity
adb logcat -s MiseIronside:I ironside_ui:I AndroidRuntime:E
```

荣耀 / MagicOS 真机安装同样可走设备侧方式（部分批次可少弹几次确认，但实测仍可能触发系统安装确认 / 指纹验证，无法从命令行绕过）：

```powershell
adb push app\build\outputs\apk\debug\app-debug.apk /data/local/tmp/mise.apk
adb shell pm install -r /data/local/tmp/mise.apk
```

产物：`apps/mobile/android/app/build/outputs/apk/debug/app-debug.apk`（仅 `arm64-v8a`）。

## 真机验证记录（2026-12-29，荣耀 90 GT / MAG-AN00，Android 16 / MagicOS，1200×2664 @524dpi ≈ 366dp，arm64-v8a）

- 安装引导：`adb install -r` 首次会依次弹出荣耀系统确认（「继续」→「知道了」→ 勾选风险确认 →「继续安装」，短时间窗口内二次安装可能追加屏内指纹验证），需人工在手机上操作。
- 验证通过：引导 3 步（角色 / 人数 / 口味，标签选中与换行）、进入首页、四个底部 Tab（今天 / 买菜 / 菜谱 / 收录）切换、菜谱详情、开始做菜与 10 分钟计时（倒计时递减并跨进程恢复）、主题切换（Light ⇄ Dark）、新建菜谱（标题为空 → 系统软键盘输入英文 → 保存生成第 5 条菜谱，原内置菜谱未被覆盖）、强制停止冷启后引导状态与数据持久化、`mise.editor.*` 控件的无障碍节点 / 聚焦 / IME / 删除链路。
- 编辑器控件：Android 壳未嵌入 Ironside Native View Island，`crates/features/src/views/editor.rs` 通过 `PlatformNative` 在 Android 上回退为引擎自绘的 6 类同形控件（iOS / 桌面仍走 `.native()`）。
- 自动化提示：`adb shell input text` 属硬件键盘注入；本轮已在 `IronsideActivity.dispatchKeyEvent()` 中接入 IME 激活时的工程按键（ASCII 字符 / DEL / ENTER / TAB / ESC），真机可直接输入标题；中文等软键盘输入仍可用 `adb shell input tap` 点软键盘（先切 QWERTY / 中文 9 键）或 ADBKeyboard。
- 2026-12-29 第二轮修复后在真机复验通过：矢量图标（主题切换月/日、底部 4 个 Tab 图标、引导角色图标、做菜页退出 ✕ 与计时器时钟、编辑页日期/可见范围下拉箭头）均正常渲染，无 tofu 方框；系统返回键在菜谱详情、菜谱编辑页按应用内路径返回，菜谱库根页面按返回回桌面；`adb shell input text 'AdbTest123'` 成功写入聚焦的标题输入框。
- 2026-12-29 第三轮修复：草稿页生成卡片的「重播」动作栏在真机上点击卡片不出现——根因是 `ActionRail` 根容器使用 `Position::Absolute` 叠在卡片 Stack 上，在移动壳的滚动裁剪容器内会漂到卡片边界之外（无障碍树可见 `action-0` 节点但画面被裁掉、触摸命中不到）。改为普通 Stack 子层填满卡片后，真实 `MobileApp` 视口回归测试与真机复验均通过：点击 Done 态卡片右下角出现圆形「重播」按钮，点击后重置回生成中状态。

## 已知限制

- 仅打包 `arm64-v8a`（与 iOS 端设备一致；其他 ABI 可在 `build.gradle.kts` 的 `abiFilters` 与 `cargo ndk -t` 中扩展）。
- 图标矢量化改动了本地 `ironside` 仓库的 `crates/widget`（chevron + select/date 使用），升级 Ironside 时需保留或上游合并这些改动；`GenerationCard` 动作的 `↻` 已换成文字「重播」（`crates/features/src/views/drafts.rs`）。`mise-ui` 的 `micro_widgets` / `Dock` 组件与测试里的符号字符未在移动端使用，未改动。
- 编辑已有菜谱时大标题已改为「编辑菜谱」（新增 `nav-edit-recipe-existing` 文案与 `MiseUiState::screen_title()`，移动端与桌面工具栏共用；新建仍显示「新建菜谱」）。
- 荣耀 / MagicOS 的 `adb install` 与 `adb push` + `pm install -r` 均会触发系统安全确认（继续 → 知道了 → 勾选风险确认 → 继续安装，有时追加屏内指纹验证），需人工在手机上操作；其他厂商安装器行为未验证。
- 渲染管线为 Ironside 的 WGPU / GPU surface 方案；本机真机未做帧率基准，其余机型 / GPU 仍待验证。
- Debug 构建使用默认 debug 签名，发布需配置 release 签名与构建档位。
