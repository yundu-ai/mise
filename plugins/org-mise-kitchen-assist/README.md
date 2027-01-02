# Kitchen Copilot (`mise.builtin.kitchen_assist`)

Mise 官方声明式烹饪辅助插件，在烹饪会话浮层（`cook_session_overlay`）展示火候/节奏提示与 `RecipeDraft` 审批守卫状态，所有菜谱修改均须经人工审阅确认，全平台合规运行。

## 插件清单概要

| 字段 | 值 |
| --- | --- |
| Plugin ID | `mise.builtin.kitchen_assist` |
| Version | `1.0.0` |
| Host API | `^0.1` |
| Runtime | `declarative`（全平台及 App Store 2.5.2 合规） |
| Targets | `macos`, `ios`, `linux`, `windows`, `android`, `harmonyos` |
| Extension Point | `mise.ui_slot` (`slot = "cook_session_overlay"`) |
| Activation | `on_extension_point:mise.ui_slot`（懒发现与按需激活） |
| License | `Apache-2.0` |

## 能力声明（Capabilities）

- `extension.register.mise.ui_slot`：向宿主注册声明式 UI 槽位扩展点。
- `mise.ui_slot.contribute`：向 `cook_session_overlay` 槽位提交声明式节点数据。

## 验证命令

```bash
is plugin check plugins/org-mise-kitchen-assist/plugin.toml
is plugin audit plugins/org-mise-kitchen-assist/plugin.toml
is plugin test plugins/org-mise-kitchen-assist/plugin.toml
```
