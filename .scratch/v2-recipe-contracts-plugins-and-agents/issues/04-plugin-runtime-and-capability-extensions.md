# 04: MisePlugin 运行时接入与数据/能力扩展点（mise.importer / mise.transformer / mise.tool）

**What to build:** 为 Mise 建立开放、安全、可沙箱隔离的 **MisePlugin** 扩展底座。直接复用 Ironside 插件运行时（静态 Rust 与 WASM Component Model / WIT 沙箱、双层权限策略）及内核桥接，让用户和第三方能够以插件形式扩展自定义食谱导入器、自动化菜谱改写器（强制经 **RecipeDraft** 审批）与厨房派生工具，且任何插件异常或卸载都能被安全隔离与自动回收。

**Blocked by:** 02 — .mise RecipeBundle v2（含 Collection）与同源幂等/冲突转 RecipeDraft 导入

**Status:** ready-for-agent

- [ ] 接入 Ironside 插件运行时与内核桥接，默认采用最小权限拒绝策略（default-deny），支持静态插件与 WASM 沙箱插件加载、能力预检及运行期撤权。
- [ ] 正式定义并注册三个契约化数据/能力扩展点：`mise.importer`（输出标准 **RecipeContract** 或 `.mise` 包）、`mise.transformer`（输出强制走 **RecipeDraft** 审批守卫，禁止静默直写正式库）、`mise.tool`（经受控宿主服务调用已授权内核动作）。
- [ ] 在内核暴露带 JSON Schema Draft 2020-12 的 `mise.list_plugins` 与 `mise.invoke_plugin_tool` 动作。
- [ ] 在主内核 + 插件运行时测试接缝下验证：未授权能力调用被拦截、`mise.transformer` 输出必经审批、WASM 沙箱资源超限/异常被隔离为失败态，且停用或卸载后所有贡献自动幂等回收。
