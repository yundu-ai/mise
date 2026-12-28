# 04: 领域展示层去硬编码（`ShoppingList` 动线/导出、`CookingTimer` 通知、广告标识与 `MisePlugin` 槽位）

**What to build:** 清理散落在 `mise-core` 中的展示型硬编码中文，确保 `mise-core` 与 `mise-kernel` 严格保持零翻译依赖；在业务展示层完成 `ShoppingList` 超市动线标签、缺省非数值备注（“适量” / “to taste”）、纯文本及 Apple 提醒事项导出、`CookingTimer` 系统通知标题、免费版推广标识以及内建 `MisePlugin` 槽位文案的双语本地化，同时严守“显示语言与计量单位制解耦”不变量。

**Blocked by:** 02 (OS 语言探测、设备级本地持久化与运行期无重启切换闭环)

**Status:** done

- [x] 将原 `mise-core` 中直接返回硬编码中文的展示方法（超市动线标签、购物清单纯文本导出、示例广告中文文案）迁移或重构至展示层/格式化入口，确认 `mise-core` 与 `mise-kernel` 零依赖 `mise-i18n` 且 `mise-kernel` / `mise-cli` / MCP 协议输出继续保持稳定英文
- [x] 实现 `ShoppingList` 双语展示与导出：超市动线 5 大分组名、缺省非数值备注（“适量” / “to taste”）、“常备已有”状态、纯文本分享及导出至 Apple 提醒事项的清单标题与条目均随当前 `I18nContext` 格式化
- [x] 严守计量单位制解耦：切换语言时 `IngredientLine` 与 `ShoppingList` 中的原始数值与单位（如 `g`/`kg`/`ml`/`L`/`cup`/`oz`）保持忠实原样，不自动执行公英制换算
- [x] `CookingTimer` 通过 `PlatformCapabilities` 调度后台系统通知时，先经业务层按当前 `I18nContext` 格式化通知标题后再传入原生桥
- [x] 免费版原生信息流广告标识随当前语言显示（`zh-CN` 为“推广”、`en-US` 为“Sponsored”），并维持 `CookSession` 与冷启动开屏永远零广告守卫
- [x] 让内建示例 `MisePlugin` 在 3 个原生槽位（`recipe_detail_footer`、`library_sidebar_tab`、`cook_session_overlay`）能够按当前语言返回对应标题与展示文案
- [x] 基于 `NoopPlatformBridge` 接缝编写端到端测试，校验双语提醒事项导出、双语计时器通知录制、原始单位制零改写及插件槽位双语输出
- [x] 遵守仓库红线并通过全工作区离线质量门禁
