# 07: 苹果双端（macOS + iOS）真机原生收口、视觉回归与 TestFlight 验收

**What to build:** 完成 macOS + iOS 苹果双端的 1.0 原生能力收口：统一桥接 iOS `PHPicker`、做菜态防锁屏常亮、后台计时本地通知、Apple Reminders 导出、Share Sheet 接收、Vision 本地 OCR、StoreKit 2 权益与摄像头扫码（并将通用能力按需回馈至 Ironside），完成 Light / Warm Charcoal Dark 双主题 2x Retina 无头视觉回归、依赖红线审计与双端构建验收。

**Blocked by:** 05: 局域网扫码跨设备同步（DeviceSyncSession）与双通道协同, 06: 免费版类 X/Twitter 原生信息流广告位、Mise Pro 权益门控与三条铁律守卫

**Status:** ready-for-agent

- [ ] iOS 原生桥接完整覆盖防锁屏常亮、后台计时通知、`PHPicker`、Reminders 导出、Share Sheet、本地 OCR、StoreKit 2 与二维码扫描，桌面端与移动端均可稳定编译运行
- [ ] 移动桥接依赖审计通过（零 `winit` / WebView / Web DOM），全仓生产 `.rs` 文件严格满足 ≤500 行、零 `A/A.rs` 套娃、零 `#[path = "..."]` 红线
- [ ] 运行 `mdsg check` 通过静态 Design Token 审计与 Light/Dark 双主题 2x Retina 截图视觉回归，全工作区 `fmt` / `clippy -D warnings` / `test` 全绿
- [ ] 同步更新 `CONTEXT.md` 并产出最终验收 Walkthrough
