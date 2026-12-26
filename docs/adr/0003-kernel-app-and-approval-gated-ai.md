# 全部业务状态沉淀于 Ironside KernelApp，AI 写入强制走 Draft / Approval 守卫

Mise 基于 Ironside 构建，且定位同时包含“App 内置 AI 厨师”与“外部 AI Agent 通过 MCP 协作”。我们决定将全部食谱状态、检索、份量计算、烹饪会话与计时器状态沉淀在无 UI 的 `KernelApp` 中，所有人类操作与 AI 调用统一收敛为类型化 `Action`；内置 AI 采用可插拔 `AiProvider`（支持 BYOK OpenAI 兼容接口、本地模型、苹果端侧 FoundationModels 及未来托管服务），且任何 AI 发起的创建或修改菜谱操作必须先产出 `RecipeDraft` 或触发 Ironside `Approval`，禁止静默篡改用户已有菜谱。

## Considered Options

- **仅将 Ironside 用作 UI 渲染层，业务状态散落在视图组件中**：丧失无头端到端测试、确定性 `Action Log` 撤销/重放与开箱即用的 MCP 接入能力，违反 Ironside 语义优先原则。
- **允许 AI 直接写入正式菜谱库**：大模型幻觉或解析误差会静默破坏用户反复调校好的私房配方，信任风险过高。

## Consequences

- 所有核心交互与数据变更均需先定义 `SemanticKey`、类型化 `Action` 与权限等级，前期建模略多一步，但天然获得无头测试与跨六端一致行为。
- 需要在 UI 中提供清晰的草稿对比与一键采纳/丢弃交互，承接内置 AI 与外部 MCP Agent 的修改提议。
