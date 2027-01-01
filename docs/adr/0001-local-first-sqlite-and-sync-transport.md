# Local-First SQLite 与平台无关 SyncTransport（苹果端挂 CloudKit 适配器）

> 修订说明：Local-First SQLite 单一真源与 `SyncTransport` 边界长期有效；文中提及的“V3 中心化社区评论后端”已由 [ADR-0008](0008-household-meal-planning-and-native-feed-monetization.md) 取消，双通道同步由 [ADR-0009](0009-dual-channel-sync-with-lan-qr-session.md) 扩展。

Mise 优先支持 iOS 和 macOS，随后扩展至 Windows、Linux、Android 与 HarmonyOS，且在 V3 开放社区评论前不引入重型中心化后端。我们决定以 Rust 侧本地 SQLite 作为全平台单一真源，在内核层维护增量变更日志并通过平台无关的 `SyncTransport` trait 驱动同步；iOS/macOS 通过极薄 Swift 适配器对接 CloudKit Private Database，非苹果端未来对接自建同步服务或 WebDAV。

## Considered Options

- **直接使用 CoreData / SwiftData + NSPersistentCloudKitContainer**：iOS/macOS 接入最快，但数据模型与状态机被迫脱离 Rust `KernelApp`，后续支持 Windows/Linux/Android/HarmonyOS 时必须重写整套存储与冲突合并逻辑，无法满足跨六端单一真源要求。
- **V1 即建设全套云端账号与中心化同步后端**：显著拉长 V1 交付周期并引入持续运维成本，而在开放社区评论（V3）之前离线本地 + 个人云同步已完全满足体验。

## Consequences

- Rust 内核必须自己负责记录级变更追踪与确定性冲突合并策略，不能依赖 CloudKit 自动合并对象图。
- V3 引入云端评论与社区后端时，个人库仍保持 Local-First 离线秒开，云端仅作为社区广场、互动与跨端账号同步的增量能力接入。
