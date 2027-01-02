# CookLikeHOC Importer (`mise.official.cooklikehoc`)

Mise 官方外部导入器插件，用于将 CookLikeHOC 风格的 Markdown 菜谱目录（`markdown-dir`）解析为标准 Schema.org Recipe 与 `.mise` RecipeBundle v2 菜谱包。

## 插件清单概要

| 字段 | 值 |
| --- | --- |
| Plugin ID | `mise.official.cooklikehoc` |
| Version | `1.0.0` |
| Host API | `^0.1` |
| Runtime | `wasm`（WASI 0.2/0.3 沙箱组件） |
| Targets | `macos`, `linux`, `windows` |
| Extension Point | `mise.importer` (`id = "cooklikehoc"`, `formats = ["markdown-dir"]`) |
| Activation | `on_extension_point:mise.importer`（懒发现与按需激活） |
| License | `MIT` |

## 能力声明（Capabilities）

- `extension.register.mise.importer`：向宿主注册菜谱导入器扩展点。
- `mise.importer.run`：执行本地 Markdown 目录解析与结构化菜谱抽取。

## 验证命令

```bash
is plugin check plugins/org-mise-cooklikehoc/plugin.toml
is plugin audit plugins/org-mise-cooklikehoc/plugin.toml
is plugin test plugins/org-mise-cooklikehoc/plugin.toml
```

> 移动端（iOS / Android / HarmonyOS）遵循应用商店安全政策不加载本地 WASM 字节码；如需跨端导入，请通过桌面端导出 `.mise` 包扫码同步或接入远程 `mcp-http` 服务。
