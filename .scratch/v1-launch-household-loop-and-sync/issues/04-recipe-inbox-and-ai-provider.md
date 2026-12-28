# 04: RecipeInbox 极速多源收件箱与 AiProvider 嵌入式微工具

**What to build:** 引入最小新增接缝 `AiProvider`（支持 BYOK OpenAI 兼容 / 本地模型 / 托管额度及离线确定性 Mock）与 **RecipeInbox** 三条合规收录通道（文本粘贴 / 系统分享面板、公开网页优先零成本解析 Schema.org JSON-LD 后降级 AI 抽取、拍照或截图本地 OCR + AI 抽取），所有收录与嵌入式 AI 微工具（按 **KitchenProfile** 忌口或余料改编、营养估算、一键智能排本周菜单）产生的写提议均强制经 **RecipeDraft** 与 `Approval` 守卫审阅落盘。

**Blocked by:** 01: KitchenProfile 首次引导、持久化同步与按画像渐进式披露

**Status:** ready-for-agent

- [ ] `RecipeInbox` 持久化收录记录与状态机（待解析 / 已生成 `RecipeDraft` / 失败），标准 Schema.org JSON-LD 网页零 AI 成本直取
- [ ] `AiProvider` 抽象支持可确定性 Mock，驱动非标准文本/OCR 抽取、忌口与余料改编、营养估算及智能周计划提议，且任何写操作均不绕过 `RecipeDraft` 审批守卫
- [ ] UI 在对应场景提供克制的嵌入式收件箱与 AI 微工具入口（无聊天框污染杂志风），并支持配置 BYOK / 本地模型提供方
- [ ] 离线自动化测试覆盖 JSON-LD 直取、Mock `AiProvider` 正常解析、异常降级、额度耗尽提示与审批拦截
