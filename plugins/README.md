# Mise 独立外部插件目录（`plugins/`）

本目录存放与 Mise 核心仓库解耦的官方外部插件包，供 `DiscoveryIndex` 懒发现与 `is plugin` 工具链校验、打包和审计。

## 目录规范

每个独立插件位于 `plugins/<package-dir>/` 下，至少包含：

- `plugin.toml`：严格遵循 `ironside_plugin_abi::LazyPluginManifest` 契约的声明式清单，包含顶层 `capabilities`、`[plugin]`、`[[contributes]]` 与 `[[activation_events]]`。
- `README.md`：说明插件用途、扩展点、能力声明与验证命令。
- 运行时入口产物（打包发布时由构建流水线产出，如 `component.wasm` 或 `slot.json`）。

当前包含的官方外部插件包：

| 目录 | Plugin ID | Runtime | 扩展点 | 适用平台 |
| --- | --- | --- | --- | --- |
| [`org-mise-cooklikehoc/`](./org-mise-cooklikehoc/) | `mise.official.cooklikehoc` | `wasm` | `mise.importer` (`cooklikehoc`) | `macos`, `linux`, `windows` |
| [`org-mise-nutrition-lens/`](./org-mise-nutrition-lens/) | `mise.builtin.nutrition_lens` | `declarative` | `mise.ui_slot` (`recipe_detail_footer`) | 全六端 |
| [`org-mise-cookbook-tools/`](./org-mise-cookbook-tools/) | `mise.builtin.cookbook_tools` | `declarative` | `mise.ui_slot` (`library_sidebar_tab`) | 全六端 |
| [`org-mise-kitchen-assist/`](./org-mise-kitchen-assist/) | `mise.builtin.kitchen_assist` | `declarative` | `mise.ui_slot` (`cook_session_overlay`) | 全六端 |

## 零核心耦合原则

1. **核心零硬编码**：`crates/mise-core` 与 `crates/mise-kernel` 不直接依赖任何插件源码、第三方菜谱格式或具体 UI 卡片实现，仅定义稳定扩展点与 `LazyPluginManifest` 协议。
2. **懒发现与按需激活**：宿主启动时仅通过 `DiscoveryIndex` 读取 `plugin.toml` 索引元数据，直到命中 `activation_events`（如 `on_extension_point`）才触发对应插件加载。
3. **最小权限与草稿守卫**：所有插件能力必须在 `capabilities` 中显式声明；涉及菜谱变更的操作必须走 `RecipeDraft` 审批守卫，禁止静默覆写用户菜谱库。

## 多端合规矩阵

| Runtime | macOS / Linux / Windows | iOS / Android / HarmonyOS | 说明 |
| --- | --- | --- | --- |
| `declarative` | 支持 | 支持（App Store 2.5.2 合规） | 零本地动态代码执行，原生 Token 渲染声明式 UI 槽位与数据规则 |
| `mcp-http` | 支持 | 支持（App Store 2.5.2 合规） | 通过远程或局域网 Streamable HTTP `/mcp` 协议协作 |
| `wasm` | 支持 | 不加载 | 桌面端 WASI 0.2/0.3 沙箱组件，隔离执行本地解析与转换任务 |
| `mcp-stdio` | 支持 | 不加载 | 桌面端独立子进程 sidecar，按标准 JSON-RPC / MCP stdio 通信 |

## 使用 `is plugin` CLI 验证

可在仓库根目录通过 Ironside CLI（`is`）对任意插件清单执行校验、打包、合规审计与 CTK 测试：

```bash
# 1. 校验清单结构、SemVer、SPDX 许可证、Host API 兼容性与扩展点格式
is plugin check plugins/org-mise-cooklikehoc/plugin.toml
is plugin check plugins/org-mise-nutrition-lens/plugin.toml
is plugin check plugins/org-mise-cookbook-tools/plugin.toml
is plugin check plugins/org-mise-kitchen-assist/plugin.toml

# 2. 打包为可分发 .ispkg 归档（含确定性清单与校验和）
is plugin pack plugins/org-mise-nutrition-lens --out dist/org-mise-nutrition-lens.ispkg

# 3. 审计权限边界、多端商店合规性与供应链元数据
is plugin audit plugins/org-mise-nutrition-lens/plugin.toml

# 4. 运行插件兼容性测试套件（CTK）
is plugin test plugins/org-mise-nutrition-lens/plugin.toml
```
