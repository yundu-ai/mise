# Nutrition Lens (`mise.builtin.nutrition_lens`)

Mise 官方声明式 UI 槽位插件，在菜谱详情页底部（`recipe_detail_footer`）提供营养均衡概览与双态份量缩放摘要卡片，使用 Mise 原生 Design Tokens 渲染，零 WebView、零本地动态代码执行。

## 插件清单概要

| 字段 | 值 |
| --- | --- |
| Plugin ID | `mise.builtin.nutrition_lens` |
| Version | `1.0.0` |
| Host API | `^0.1` |
| Runtime | `declarative`（全平台及 App Store 2.5.2 合规） |
| Targets | `macos`, `ios`, `linux`, `windows`, `android`, `harmonyos` |
| Extension Point | `mise.ui_slot` (`slot = "recipe_detail_footer"`) |
| Activation | `on_extension_point:mise.ui_slot`（懒发现与按需激活） |
| License | `Apache-2.0` |

## 能力声明（Capabilities）

- `extension.register.mise.ui_slot`：向宿主注册声明式 UI 槽位扩展点。
- `mise.ui_slot.contribute`：向 `recipe_detail_footer` 槽位提交声明式节点数据。

## 验证命令

```bash
is plugin check plugins/org-mise-nutrition-lens/plugin.toml
is plugin audit plugins/org-mise-nutrition-lens/plugin.toml
is plugin test plugins/org-mise-nutrition-lens/plugin.toml
```
