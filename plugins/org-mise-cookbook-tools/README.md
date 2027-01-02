# Cookbook Toolbox (`mise.builtin.cookbook_tools`)

Mise 官方声明式工具箱插件，在菜谱库侧边栏（`library_sidebar_tab`）提供扩展清单与食材库检索工具入口，支持跨桌面与移动端全平台合规运行。

## 插件清单概要

| 字段 | 值 |
| --- | --- |
| Plugin ID | `mise.builtin.cookbook_tools` |
| Version | `1.0.0` |
| Host API | `^0.1` |
| Runtime | `declarative`（全平台及 App Store 2.5.2 合规） |
| Targets | `macos`, `ios`, `linux`, `windows`, `android`, `harmonyos` |
| Extension Point | `mise.ui_slot` (`slot = "library_sidebar_tab"`) |
| Activation | `on_extension_point:mise.ui_slot`（懒发现与按需激活） |
| License | `Apache-2.0` |

## 能力声明（Capabilities）

- `extension.register.mise.ui_slot`：向宿主注册声明式 UI 槽位扩展点。
- `mise.ui_slot.contribute`：向 `library_sidebar_tab` 槽位提交声明式节点数据。
- `extension.register.mise.tool`：向宿主注册语义工具扩展点。
- `mise.tool.invoke`：按能力白名单调用工具动作。

## 验证命令

```bash
is plugin check plugins/org-mise-cookbook-tools/plugin.toml
is plugin audit plugins/org-mise-cookbook-tools/plugin.toml
is plugin test plugins/org-mise-cookbook-tools/plugin.toml
```
