# 01: `mise-i18n` 基础翻译引擎、Fluent 资源校验与轻量格式化

**What to build:** 建立 Mise 业务层独立的国际化基础模块（`mise-i18n`），不依赖 `mise-core`、底层 UI 框架翻译模块或任何 UI 组件。基于 Project Fluent 管理 `zh-CN` 与 `en-US` 双语 `.ftl` 资源，提供 BCP-47 语言协商与回退（兜底 `en-US`）、`I18nContext`（含派生布局方向 `LayoutDirection`）、轻量本地化数字/日期/星期/烹饪时长格式化，以及覆盖全语言键集合与占位符一致性的黑盒契约测试。

**Blocked by:** None (can start immediately)

**Status:** done

- [x] 新增独立 `mise-i18n` crate 并接入工作区，验证其零依赖 `mise-core`、`ironside-*` 与任何 UI crate
- [x] 引入最小纯 Rust Fluent 依赖集（`fluent-bundle`、`unic-langid`、`fluent-langneg`）并锁定到锁文件，满足 `rust-version = 1.85` 与合规许可证要求，之后全仓恢复 `--offline` 门禁通过
- [x] 实现 BCP-47 语言协商与回退链：精确匹配（`zh-CN` / `en-US`）、区域变体协商（如 `zh-Hans-SG` / `zh-Hant-TW` 协商至 `zh-CN`，`en-GB` 协商至 `en-US`）、未知语言稳定兜底 `en-US`
- [x] 实现不可变/可克隆的 `I18nContext`（封装当前规范语言标识、派生 `LayoutDirection` 与预解析 Fluent 消息束），支持无参数的键查找、带变量插值与复数选择器格式化，且不依赖全局静态状态或 `thread_local!`
- [x] 提供轻量本地化格式化能力（数字、日期、星期、相对或烹饪时长），预留未来按需挂接 ICU4X 的抽象边界
- [x] 编写黑盒契约测试：验证编译期嵌入的 `zh-CN` 与 `en-US` `.ftl` 资源语法零报错、两套语言的翻译键集合完全一致、同一键的变量占位符完全对齐、缺键有安全兜底
- [x] 遵守仓库红线（所有生产源文件 `<= 500` 行、零模块套娃、零 `#[path]`）并通过 `cargo fmt`、`cargo clippy --offline -D warnings` 与 `cargo test --offline`
