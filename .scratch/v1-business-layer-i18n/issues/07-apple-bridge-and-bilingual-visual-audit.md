# 07: Apple 原生双端语言桥接（`MiseAppleKit` + 移动 FFI）与跨端双语视觉审计收口

**What to build:** 打通 macOS 与 iOS 原生生态的语言感知与系统级本地化，并在跨端视觉审计管线中完成 `zh-CN` 与 `en-US` 双语三端（桌面、iPhone、iPad）视觉验收与全工作区离线质量门禁收口。

**Blocked by:** 03 (双语原创 `StarterPack` 播种与重新导入语义), 06 (核心业务视图全面双语迁移（引导、周计划、买菜、菜谱、做菜、收件箱与扫码同步）)

**Status:** done

- [x] 在移动 FFI 桥接层新增语言偏好同步接口（在零 `winit` / 零 Web DOM 约束下），由 `MiseAppleKit` 在启动与系统语言变更时向 Rust 运行时注入 `Locale.preferredLanguages`
- [x] 为 `MiseAppleKit` 与 iOS 宿主壳中不经 Rust 的系统级文案（`AppIntents` 快捷指令短语与参数描述、EventKit 提醒事项/相机等系统权限说明）补齐标准 Apple 本地化资源（`zh-Hans` 与 `en`）
- [x] 扩展 `tools/visual-audit` 与 `mdsg check`，支持在同一进程内分别以 `zh-CN` 与 `en-US` 渲染 `DesktopApp`、`MobileApp`（iPhone 390×844 与 iPad 横屏 1024×768）关键场景并产出 2x Retina 对比截图
- [x] 人工及自动化核查英文模式截图：确认导航栏、底部 4-Tab、卡片标题、按钮与过敏原警示无硬编码中文残留、无文案溢出截断或重叠
- [x] 同步更新 `CONTEXT.md` 中 1.0 多语言国际化落地状态与工作区 crate 列表（新增 `crates/i18n`）
- [x] 全工作区离线质量门禁全绿：`cargo fmt --check`、`cargo clippy --workspace --all-targets --offline -- -D warnings`、`cargo test --workspace --offline`、文件行数 `<= 500` 行及结构红线检查全部通过
