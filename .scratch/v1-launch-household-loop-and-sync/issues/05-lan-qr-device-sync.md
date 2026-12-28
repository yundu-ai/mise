# 05: 局域网扫码跨设备同步（DeviceSyncSession）与双通道协同

**What to build:** 在现有 `SyncTransport` 与 HLC-LWW 增量同步底座上实现 **DeviceSyncSession** 局域网扫码同步（体验类比微信局域网历史消息同步）：发送端生成包含局域网地址、端口、协议版本、一次性端到端加密会话密钥与短时效过期时间的二维码，接收端扫码后高速同步 **KitchenProfile**、菜谱、合集、**MealPlan**、**ShoppingList**、**CookLog** 与去重后的 **MediaAsset**，与 CloudKit 自动同步通道混用零冲突，网络受限时给出诊断提示并支持一键降级 `.mise` 互传。

**Blocked by:** 01: KitchenProfile 首次引导、持久化同步与按画像渐进式披露, 02: MealPlan 周计划编排与一键直达 CookSession, 03: ShoppingList 安全合并采购清单、超市动线分组与外部导出

**Status:** ready-for-agent

- [ ] 二维码配对载荷支持短时效过期校验与一次性端到端加密会话握手，拒绝过期或篡改载荷
- [ ] 双独立 `MiseStore` 通过本地回环完成全量/增量历史同步（含 `KitchenProfile`、菜谱、`MealPlan`、`ShoppingList`、`CookLog` 与 SHA-256 去重媒体），并与模拟 CloudKit 增量通道混用后 HLC-LWW 零冲突收敛
- [ ] `MiseKernelApp` 与 UI 提供发起扫码同步、扫码加入、实时进度显示、取消会话及失败降级 `.mise` 导出提示
- [ ] 全流程离线自动化测试覆盖配对校验、加密互传、断点/失败诊断与双通道混用一致性
