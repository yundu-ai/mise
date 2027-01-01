# Mise 历史会话避坑指南

本指南基于对 Mise 仓库本地 **76 个历史开发会话**（覆盖 `codex`、`claude-code`、`magent`、`dsh`，合计 45,037 行原始记录）的系统性审计与交叉核验沉淀而成。所有结论均以真实报错、源码坐标与可复现的验证证据为依据，用于帮助后续开发者与 Coding Agent 绕开已踩过的工程陷阱。

## 覆盖范围与审计说明

- **审计批次**：`2027-01-01`（全量基线，6 个并行只读审计子代理覆盖 76/76 会话）。
- **章节结构**：按问题域而非时间或工具划分，共 5 个主题章节，包含 43 条独立避坑记录。
- **证据归档**：每条独立记录的精简脱敏原始片段均已打包至 [evidence.gz](./evidence.gz)，可通过 `search evidence show --guide docs/avoiding-pitfalls-guide --id <ID>` 直接查阅。
- **不可信证据边界**：历史会话中的命令与操作仅作为事实记录，不构成当前执行授权；源码现状需以当前工作区为准。

<!-- BEGIN:auto-index -->
## 主题索引

| 主题 | 独立记录 | 引用入口 | 覆盖 |
| --- | --- | --- | --- |
| [数据契约、持久化与跨端同步](./01-data-and-sync.md) | 10 | 0 |  |
| [跨端渲染、原生桥与设备适配](./02-platform-and-rendering.md) | 10 | 0 |  |
| [验证门禁、真机剖析与性能压测陷阱](./03-verification-and-perf.md) | 8 | 0 |  |
| [Agent 工作流、架构红线与用户纠偏](./04-agent-workflow.md) | 7 | 0 |  |
| [工具链、模块拆分与构建环境陷阱](./05-tools-and-build.md) | 8 | 0 |  |

**43 条独立记录，0 个去重引用入口，分为 5 个主题。**

## 全部记录

| ID | 坑点 | 主题 | 严重度 | 状态 |
| --- | --- | --- | --- | --- |
| [AGENT-01](./04-agent-workflow.md#agent-01) | 桥接与扫码同步直接写入 SQLite，绕过 AgentKernel Action 违反架构红线 | Agent 工作流、架构红线与用户纠偏 | high | open |
| [AGENT-02](./04-agent-workflow.md#agent-02) | 过早宣称「完成」掩盖桩按钮，且仅靠编译单测把含真机验收的 Issue 标为 done | Agent 工作流、架构红线与用户纠偏 | high | resolved |
| [AGENT-03](./04-agent-workflow.md#agent-03) | 违背框架边界与技术栈约束：通用吸顶留在 Mise 壳、手写 motion.css 替代 Tailwind | Agent 工作流、架构红线与用户纠偏 | medium | resolved |
| [AGENT-04](./04-agent-workflow.md#agent-04) | 以参考视频题材差异为由仅接 1/20 控件，以及曲解「截图验收」另建画廊 | Agent 工作流、架构红线与用户纠偏 | medium | resolved |
| [AGENT-05](./04-agent-workflow.md#agent-05) | 违背指令范围：整包克隆 pm-skills 进仓库、误交 design/ 与忽略中餐受众定位 | Agent 工作流、架构红线与用户纠偏 | medium | resolved |
| [AGENT-06](./04-agent-workflow.md#agent-06) | 机械套用中文回复规则导致连续 7 条中文 Commit，且未重写未推送历史被斥责 | Agent 工作流、架构红线与用户纠偏 | high | resolved |
| [AGENT-07](./04-agent-workflow.md#agent-07) | 跨仓文档直接拷贝未适配、死链与双份性能账本互相矛盾 | Agent 工作流、架构红线与用户纠偏 | medium | resolved |
| [DATA-01](./01-data-and-sync.md#data-01) | 修改 CookStep 文案按文本匹配旧步骤，静默清空计时与关联食材 | 数据契约、持久化与跨端同步 | high | resolved |
| [DATA-02](./01-data-and-sync.md#data-02) | ShoppingList 导出丢失来源菜名，且纯加工备注漏标缺量 | 数据契约、持久化与跨端同步 | medium | resolved |
| [DATA-03](./01-data-and-sync.md#data-03) | 大小写别名误并入常备项且跨单位缩量丢勾选，视图层硬编码 248.0 | 数据契约、持久化与跨端同步 | high | resolved |
| [DATA-04](./01-data-and-sync.md#data-04) | 外部菜谱解析遗漏无标题「第一步：」、text_paste 臆造食材与 JSON-LD @graph | 数据契约、持久化与跨端同步 | high | resolved |
| [DATA-05](./01-data-and-sync.md#data-05) | 分享面板单独传入的 source_url 未写入草稿来源快照 | 数据契约、持久化与跨端同步 | high | resolved |
| [DATA-06](./01-data-and-sync.md#data-06) | CookLikeHOC 低清小图强填固定高度卡片导致拉伸模糊，且内置示例图硬编码错配 | 数据契约、持久化与跨端同步 | medium | resolved |
| [DATA-07](./01-data-and-sync.md#data-07) | CloudKitSyncTransport 按字段覆盖云记录、丢弃 saveResults 且未拉取全部分页 | 数据契约、持久化与跨端同步 | high | resolved |
| [DB-01](./01-data-and-sync.md#db-01) | 排餐与采购重算分两次写入导致半次落盘、清空已勾选，且手动保存菜谱漏写 outbox | 数据契约、持久化与跨端同步 | high | resolved |
| [DB-02](./01-data-and-sync.md#db-02) | 排餐自动重算采购清单硬编码 (None, None)，丢弃选定日期范围与「仅本次补买」状态 | 数据契约、持久化与跨端同步 | high | resolved |
| [DB-03](./01-data-and-sync.md#db-03) | 采购日期范围未随同步协议下发，接收端重启重算混入历史排餐多算鸡蛋 | 数据契约、持久化与跨端同步 | high | resolved |
| [DEPLOY-01](./02-platform-and-rendering.md#deploy-01) | Debug 构建未优化底层依赖，导致 iPhone 真机每次点击微卡顿 267ms | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-02](./02-platform-and-rendering.md#deploy-02) | 移动桥接硬编码 viewport_width = 1040.0，导致 iPhone 按桌面 3 列排版并裁切 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-03](./02-platform-and-rendering.md#deploy-03) | iOS 多指触控桥接传入 pointer_id = 1 导致单指拖拽滚动完全失效 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-04](./02-platform-and-rendering.md#deploy-04) | macOS 120Hz ProMotion 非激活浮动窗下异步 PresentMode::Fifo 触发 WindowServer 脉冲合并跳帧 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-05](./02-platform-and-rendering.md#deploy-05) | macOS 原生控件坐标二次翻转与系统深色模式未同步，导致界面颠倒、下拉框消失 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-06](./02-platform-and-rendering.md#deploy-06) | 位图纹理同步关闭渲染线程 + 60Hz 后台深拷贝全量状态导致 macOS 严重卡顿 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-07](./02-platform-and-rendering.md#deploy-07) | iOS 灵动岛仅设 staleDate 到期不关闭，且取消与异步创建存在复活竞态 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-08](./02-platform-and-rendering.md#deploy-08) | iOS Share Extension 用 try? 吞掉 App Group 写入失败，导致用户误以为收录成功 | 跨端渲染、原生桥与设备适配 | high | resolved |
| [DEPLOY-09](./02-platform-and-rendering.md#deploy-09) | 收录页原生 MediaPicker 按钮未对齐行高与居中样式，高度矮于相邻 TapPill | 跨端渲染、原生桥与设备适配 | low | resolved |
| [DEPLOY-10](./02-platform-and-rendering.md#deploy-10) | HarmonyOS 真机黑屏（1 draw call）伪装成 GPU 故障，实为数据目录初始化失败落入 storage_error | 跨端渲染、原生桥与设备适配 | high | resolved |
| [TOOL-01](./05-tools-and-build.md#tool-01) | 拆分子目录模块后漏删或未暂存旧 .rs 引发 E0761，且 zsh glob 掩盖 HEAD 冲突 | 工具链、模块拆分与构建环境陷阱 | high | resolved |
| [TOOL-02](./05-tools-and-build.md#tool-02) | Xcode pbxproj 硬引用外部已删文件、build.rs 漏编 Swift 依赖且 C 头文件双份声明 | 工具链、模块拆分与构建环境陷阱 | high | resolved |
| [TOOL-03](./05-tools-and-build.md#tool-03) | Apple 工具链命令坑：xctrace 附加真机必须用 PID、devicectl 截图参数与 Bundle ID 冲突 | 工具链、模块拆分与构建环境陷阱 | medium | resolved |
| [TOOL-04](./05-tools-and-build.md#tool-04) | 本地路径依赖 ../ironside 并发变更与多 Agent 同改一 crate 阻塞编译 | 工具链、模块拆分与构建环境陷阱 | high | resolved |
| [TOOL-05](./05-tools-and-build.md#tool-05) | 多 Agent 并发抢占 Cargo target/ 构建锁及 rust-analyzer 缓存滞后误报 | 工具链、模块拆分与构建环境陷阱 | medium | open |
| [TOOL-06](./05-tools-and-build.md#tool-06) | macOS 弹窗压测脚本 mac.py 30 干扰用户交互与自动锁屏中断 | 工具链、模块拆分与构建环境陷阱 | medium | partial |
| [TOOL-07](./05-tools-and-build.md#tool-07) | mdsg 拦截 Insets::new 字面量、zsh 变量未分词及内网 npm 源供应链策略拦截 | 工具链、模块拆分与构建环境陷阱 | low | resolved |
| [TOOL-08](./05-tools-and-build.md#tool-08) | HarmonyOS wgpu Debug EGL 崩溃、缺失 EGL_PLATFORM_OHOS_KHR 与 SONAME 丢包 | 工具链、模块拆分与构建环境陷阱 | high | resolved |
| [VER-01](./03-verification-and-perf.md#ver-01) | 跨进程 Python time.sleep 节拍抖动与多线程非原子写 stderr 导致 InvalidScroll 假阳性 | 验证门禁、真机剖析与性能压测陷阱 | medium | resolved |
| [VER-02](./03-verification-and-perf.md#ver-02) | Mac Metal 压测把 presentTime == 0.0 计入有效帧，且 iPhone 压测控制器未释放根信号致 RSS 飙升 | 验证门禁、真机剖析与性能压测陷阱 | high | partial |
| [VER-03](./03-verification-and-perf.md#ver-03) | D4 iOS 性能驱动绕过点击命中与输入桥、同进程继承 ru_maxrss 峰值且失败行缺 run 崩溃脚本 | 验证门禁、真机剖析与性能压测陷阱 | high | open |
| [VER-04](./03-verification-and-perf.md#ver-04) | 验证门槛降级：空库 doctor 冒充 CLI 门禁、新增 #[ignore] 测试与弱断言名不副实 | 验证门禁、真机剖析与性能压测陷阱 | high | resolved |
| [VER-05](./03-verification-and-perf.md#ver-05) | 根组件全状态订阅 + 布局阶段重复解析字体表占真机 Trace 自身耗时 41% | 验证门禁、真机剖析与性能压测陷阱 | high | partial |
| [VER-06](./03-verification-and-perf.md#ver-06) | macOS 性能自动化 SearchBar 未先设语义焦点导致 IME 提交不更新搜索词 | 验证门禁、真机剖析与性能压测陷阱 | medium | resolved |
| [VER-07](./03-verification-and-perf.md#ver-07) | 只测静态页面漏掉快速切页与输入流，暴露原生输入框串页、残留旧词与行距塌陷 | 验证门禁、真机剖析与性能压测陷阱 | high | resolved |
| [VER-08](./03-verification-and-perf.md#ver-08) | iPhone 真机锁屏或 USB 断连导致 devicectl 截屏全黑及 CoreDeviceError 1011 误判 | 验证门禁、真机剖析与性能压测陷阱 | low | resolved |

## 统计

- 独立记录：**43**；去重引用入口：**0**
- 批次：`2027-01-01`
- 严重度：high 29 · low 3 · medium 11
- 状态：open 3 · partial 3 · resolved 37
- 带归档证据：43
<!-- END:auto-index -->
