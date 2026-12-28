# 06: 免费版类 X/Twitter 原生信息流广告位、Mise Pro 权益门控与三条铁律守卫

**What to build:** 建立免费版与 Mise Pro（支持订阅、买断与 Apple Family Sharing）权益门控；免费版在菜谱卡片流与 **CookLog** 时间线/采购清单底部以类 X/Twitter 风格稀疏穿插与周边视觉融合、带清晰「推广 / Sponsored」标识的纯原生信息流卡片（零 WebView），Pro 全局零广告并解锁嵌入式 AI 微工具、智能排菜与高级主题；通过类型系统与自动化测试强制守卫「**CookSession** 沉浸做菜态与冷启动开屏永远零广告、严禁弹窗与全屏插屏」。

**Blocked by:** 03: ShoppingList 安全合并采购清单、超市动线分组与外部导出, 04: RecipeInbox 极速多源收件箱与 AiProvider 嵌入式微工具

**Status:** ready-for-agent

- [ ] 领域类型系统仅声明允许的原生广告位（菜谱流 / 日志时间线 / 采购清单底部 / AI 额度提示），不提供 `CookSession` 或开屏广告位
- [ ] 免费版按低频间隔渲染带清晰「推广」标识与一键升级入口的纯原生信息流广告卡片，绝不伪装成用户食材或菜谱；切换至 Pro 后全应用广告节点为零
- [ ] 平台桥接暴露权益查询与购买恢复接缝（支持 StoreKit 2 接入与离线模拟切换），AI 微工具受免费体验额度 / Pro / BYOK 权益门控
- [ ] 自动化语义树与无头状态测试强制断言 `CookSession` 与冷启动开屏在任何权益档位下均严格零广告
