# 02: OS 语言探测、设备级本地持久化与运行期无重启切换闭环

**What to build:** 打通首条从操作系统首选语言探测、本地元数据持久化到运行期无重启 UI 切换的端到端垂直链路。应用冷启动时按「本机手动选择 → OS 首选语言协商 → 兜底 `en-US`」确定当前界面语言；用户可在单台设备的设置入口随时切换“跟随系统 / 简体中文 / English”并立即刷新界面，偏好仅保存在本机 `app_meta["device_locale"]` 中，绝不写入 `KitchenProfile` 或触发跨设备 HLC-LWW 同步。

**Blocked by:** 01 (`mise-i18n` 基础翻译引擎、Fluent 资源校验与轻量格式化)

**Status:** done

- [x] 在 `PlatformCapabilities` 端口新增 `preferred_locales(&self) -> Vec<String>`（提供向后兼容的默认空实现），在桌面端接入系统首选语言探测，并在 `NoopPlatformBridge` 补充可配置的测试桩字段
- [x] 在本地持久化层支持读写设备级元数据键 `app_meta["device_locale"]`（取值 `"system"` 或规范 BCP-47 标签），确认该键不写入 `KitchenProfile` 且不产生任何 HLC-LWW 同步 outbox 记录
- [x] 在 `MiseAppState` 挂载当前 `I18nContext`（与 `ThemeAppearance` 采用一致的显式状态管理模式），支持初始化协商与运行期切换语言命令：更新 `I18nContext` 与 `LayoutDirection`、持久化至 `app_meta["device_locale"]` 并触发无重启视图重绘
- [x] 在界面设置入口提供“跟随系统 / 简体中文 / English”三态切换控件，切换后立即生效且重启后保持本机选择
- [x] 基于 `NoopPlatformBridge` + `MiseRuntime` / `MiseAppState` 接缝编写无头端到端测试，覆盖：冷启动 OS 语言协商、手动覆盖优先级、切回“跟随系统”、重启持久化恢复、以及切换语言时 `KitchenProfile` 与同步 outbox 零变化
- [x] 遵守仓库红线并通过全工作区离线质量门禁
