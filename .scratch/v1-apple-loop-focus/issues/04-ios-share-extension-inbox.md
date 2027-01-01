# 04: iOS 系统分享扩展（Share Extension）接入与待消费队列闭环

**What to build:** 让 iPhone 与 iPad 用户能直接从浏览器、社交应用或相册通过系统分享面板将链接、纯文本或菜谱截图一键发往 Mise，无需手动切换应用复制粘贴即可在主应用 `RecipeInbox` 中审阅入库。

**Blocked by:** 01 清理冗余 `mise-ui` 资产与 `MiseUiState` 孤儿状态

**Status:** ready-for-human

对应规格中的用户故事 1–3，覆盖持久化界面状态接缝与 iOS 扩展 Target 接缝。

- [x] 将系统分享扩展控制器正式注册为 iOS 工程的独立 App Group Share Extension 构建目标，并为主应用与扩展统一配置共享 App Group 容器与支持的内容类型（URL、纯文本、图片）。
- [x] 从系统分享面板发送公开链接、纯文本或菜谱截图（扩展内执行本地中英文文字识别）时，在离线或弱网状态下均能原子写入共享容器待消费队列并及时结束分享面板。
- [x] 主应用启动与切回前台时自动扫描共享待消费队列，经 `MiseRuntime` 将每条记录提交至 `RecipeInbox` 转为待审 `RecipeDraft`；落盘成功后原子删除对应队列文件，写入失败时保留文件并在下次恢复重试。
- [x] 在持久化界面状态测试中模拟写入 URL、纯文本与 OCR 文本三类队列项，验证全部正确转为隔离的待审 `RecipeDraft` 且重复扫描不产生重复草稿。
- [ ] iOS 工程同时成功编译打包主应用与 Share Extension 目标（已通过 `xcodebuild -target MiseApp -sdk iphonesimulator` 内嵌 `MiseShareExtension.appex`），**待在模拟器或真机完成从 Safari/系统分享发送内容到主应用 `RecipeInbox` 看见对应草稿的端到端实测**。
