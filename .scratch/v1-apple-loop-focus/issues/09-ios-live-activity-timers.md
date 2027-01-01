# 09: iOS 锁屏与灵动岛 `CookingTimer` 扩展接线与真机验证

**What to build:** 让 iPhone 用户在做菜期间锁屏或切出应用时，能在锁屏实时活动与灵动岛随时掌握多口锅的倒计时进度，并一键回到对应 `CookSession`。

**Blocked by:** 06 `CookSession` 精确步骤用料与互斥 `CookingTimer` 交互重塑

**Status:** ready-for-human

对应规格中的用户故事 23、24，覆盖 iOS 扩展 Target 接缝。

- [x] 将计时器实时活动小组件正式注册为 iOS 工程独立 Widget Extension 构建目标，配置实时活动所需权限与属性声明，确保主应用与扩展目标同步编译打包通过。
- [ ] 打通 `MiseRuntime` 并发 `CookingTimer` 与 iOS 实时活动宿主生命周期（启动创建、多路并发独立标识、剩余时间更新、取消或完成立即清理），点击实时活动回到目标 `Recipe` 与对应 `CookStep`。
- [ ] 验证应用退至后台与锁屏期间多路并发 `CookingTimer` 准确走时、后台恢复后无空闲时间误扣，并触发清晰的到期系统提醒。
- [ ] 分别实测允许通知与拒绝通知两种权限状态：拒绝通知时清晰提示后台提醒受限并保持前台计时正常运行，不出现崩溃或虚假成功提示。
