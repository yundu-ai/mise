# Mise 商业体验评审 · 2026-12-29

> 历史评审快照（基线 `ad8810f`）：文中源码行号仅对应评审当时提交；当前生效决策与放行状态请看 [ADR-0012](../adr/0012-household-release-and-monetization.md)、[ADR-0014](../adr/0014-focus-apple-loop-and-prune-unused-surface.md) 与 [readiness-report.md](../../.scratch/v1-apple-loop-focus/readiness-report.md)。

**发布建议：暂缓收费和公开推广。** 当前适合内部联调。先让一个家庭把自己选的三顿晚饭排对、买齐、做完，再验证第二周是否主动回来。最危险的体验是用户看到成功提示，下一台设备、下一次打开或系统应用却找不到对应结果。

范围为 ad8810f 加本次评审时工作区内的未提交改动。执行了 mdsg check、审阅 21 张无头截图、追踪入口到平台实现，并用独立 SQLite 数据目录做了本机实验。未操作用户数据，未做 iPhone 真机、商店沙盒、CloudKit 双机或真实家庭测试。下文目标均为建议，不能当成已有转化数据。

## 哪些体验值得做

美区 App Store 展示值与评论摘意，评分和数量会变化。评论只用于发现问题，不能代表用户占比。

| 样本 | 用户为何回来 | 对 Mise 的取舍 |
|---|---|---|
| [Paprika 4，约 4.9 分，5.5 万份评分](https://apps.apple.com/us/app/paprika-recipe-manager-4/id1303222868?platform=iphone&see-all=reviews) | 评论提到在电脑整理、手机随身查、平板放在厨房用，网页收录节省重录时间 | 同一道菜在不同设备上应保留份量、来源、修改结果。先保证用户能取回自己的菜谱 |
| [Mealime，4.8 分，5.4 万份评分](https://apps.apple.com/us/app/mealime-meal-plans-recipes/id1079999103) | 评论描述从前要搜菜、抄清单、做饭时再找原文。另有用户希望伴侣能同步，暂用文字分享 | 先验证一键分享可买的清单，记录伴侣是否仍要反复追问，再决定多人协作优先级 |
| [Pestle，4.7 分，约 1,900 份评分](https://apps.apple.com/us/app/pestle-recipe-manager/id1574776971) | 分步烹饪、免手操作、查看用量和多个计时器降低做饭时的操作成本。[评论](https://apps.apple.com/us/app/pestle-recipe-manager/id1574776971?platform=iphone&see-all=reviews)也反映低频收录用户对订阅有顾虑 | 每步就地给出用量和时间，提前提示腌制。用每周节省的工作量检验订阅价值 |

建议聚焦 **2–4 人家庭工作日晚餐**。让主厨在 Mac 排三顿，家人在手机拿到按货架分组、可追溯到菜名的清单，回家在 iPad 直接按实际人数做。对中国家庭尤其要实测「葱一根」与「葱 20 克」能否并列保留、常备调料能否排除、中文截图中的用量能否校正。这些是待验证的差异化假设。

## 高星项目提供哪些可复用的工程经验

GitHub API 查询当日快照。星数用于筛选关注度。各项目没有在相同设备和负载下跑分，也没有可比的可读性排名。

| 项目 | Stars | 可借鉴的具体做法 |
|---|---:|---|
| [Immich](https://github.com/immich-app/immich) | 124,691 | 大型照片库是封面浏览的压力参照。对 Mise 分开测元数据查询、缩略图解码、纹理驻留和滚动，避免只看首批十张图 |
| [LocalSend](https://github.com/localsend/localsend) · [协议](https://github.com/localsend/protocol) | 107,055 | 把本地传输协议与界面分开验收。发现设备、接受、传输、接收端确认和失败重试都要可观察 |
| [Zed](https://github.com/zed-industries/zed) · [异步执行模型](https://zed.dev/blog/zed-decoded-async-rust) | 97,794 | 研究 Rust 前后台执行边界。计时更新不应等待菜谱库读取，后台完成后只向界面交付变化的内容 |
| [AppFlowy](https://github.com/AppFlowy-IO/AppFlowy) | 81,050 | 对照 Flutter 与 Rust 跨平台分工，保留 Mise 共享领域层和独立端壳。无需为对标而更换框架 |
| [Now in Android](https://github.com/android/nowinandroid) · [架构导读](https://github.com/android/nowinandroid/blob/main/docs/ArchitectureLearningJourney.md) | 22,247 | 用一个实际操作讲清数据流，把启动和运行性能单独做成可执行基准。Mise 应从「勾选一项」开始 |
| [Mealie](https://github.com/mealie-recipes/mealie) | 14,323 | 同品类的菜谱、排餐、清单一体化参照。以换菜后清单能否正确更新检验领域边界 |

## 发布阻断项

| 优先级及证据 | 现在的行为与影响 | 通过条件 |
|---|---|---|
| P0 · [引导](../../crates/features/src/state/commands.rs#L37)、[列表](../../crates/features/src/views/library/cards.rs#L97)、[详情](../../crates/features/src/views/detail/mod.rs#L182) | **实测**全新库从 0 餐、0 项开始，调用跳过引导，关闭重开后仍有 12 月 28–30 日三顿饭和 12 项采购。两处列表按钮和详情把「今晚」写死为 2026-12-28 | 跳过后仍为 0，推荐需用户明确加入。可选日期、改人数、撤销、换菜，跨年和本地午夜测试通过 |
| P0 · [今天](../../crates/features/src/views/meal_plan.rs#L27)、[系统意图](../../crates/runtime/src/bridge/intents.rs#L105) | 界面取第一条，空时回退第一道菜。系统意图取所有晚餐，无晚餐时返回所有餐。两者都无法可靠回答「今晚吃什么」 | 共用按当地日期和餐次查询的逻辑。昨晚、明早、今晚两道菜混排时两端只显示今晚两道。无计划时标明推荐 |
| P0 · [保存](../../crates/features/src/state/commands.rs#L166)、[审阅](../../crates/features/src/views/drafts.rs#L214) | 编辑保存只传标题、副标题、份量和可见性。草稿扫描用样例，前两项检查固定通过，确认状态全页共用。用户无法据此核对每道菜的真实原料 | 可录入和改正食材、用量、步骤。逐稿显示原文、提取结果和待核字段，按草稿隔离确认状态。用两份不同草稿验证互不影响 |
| P0 · [状态命令](../../crates/features/src/state/commands.rs#L75) | 排菜、勾选、接受草稿等路径在运行时写入未成功后仍可能修改内存。下次刷新结果可能消失 | 仅显式演示模式允许内存模拟。注入写入失败后保持原值或回滚，保留输入，提供重试。重启后与界面一致 |
| P0 · [扫码](../../crates/features/src/views/capture_sync.rs#L168)、[导出](../../crates/runtime/src/controller/commands.rs#L127)、[平台默认值](../../crates/core/src/capabilities.rs#L27) | 二维码按钮只设置就绪横幅。Swift 有 EventKit 实现，但 [iOS](../../apps/mobile/ffi/src/lib.rs#L76) 和 [Mac](../../apps/desktop/src/platform/macos.rs#L14) 当前适配未覆盖默认返回成功的导出方法 | 未接通就隐藏或明确说明，提供可用的系统文本分享。真机查到清单条目、第二台设备收到数据后才报告成功，拒绝权限、超时与重复操作可恢复 |
| P0 · [移动时钟](../../apps/mobile/ffi/src/lib.rs#L308)、[完成按钮](../../crates/features/src/views/cooking.rs#L313) | 无计时器时仍累积时间，启动后可能把此前空闲时间扣掉。末步只关闭常亮、提示并跳页，未调用[结束会话](../../crates/kernel/src/actions/cooking.rs#L200) | 空闲 60 秒再开 5 分钟，首秒仍约 4:59。锁屏、后台恢复、双计时器、结束其中一餐分别验收。结束只移除目标会话 |
| 收费前 P0 · [付费墙](../../crates/features/src/views/paywall.rs#L134)、[文案](../../crates/i18n/locales/zh-CN/views.ftl#L188)、[Mac](../../apps/desktop/src/platform/macos.rs) | 价格和试用天数来自翻译文件。iOS 已有购买调用，Mac 购买和恢复沿用空实现。共享购买权益容易被误解为共同编辑家庭菜谱 | 读取 StoreKit [本地价格](https://developer.apple.com/documentation/storekit/product/displayprice)、实际优惠和[试用资格](https://developer.apple.com/documentation/storekit/product/subscriptioninfo/iseligibleforintrooffer)。沙盒验证取消、恢复、过期、跨设备权益。明确共享范围 |

计时问题为代码推断。iOS [每 250 毫秒调用一次](../../apps/mobile/ios/App/MiseAppDelegate.swift#L143)，前台空闲 60 秒后下一次可能传入 60,250 毫秒。本机单独向 300 秒的运行时计时器传入该值，结果为 239,750 毫秒。尚未在真机复现完整时序。

## 三端体验要分别验收

本次 mdsg 扫描 33 个文件，静态违规 0，features、desktop、mobile-shell 测试通过。21 张图里桌面 12 张、iPad 2 张、手机 7 张。保留暖色、食物摄影、菜谱双栏、采购来源和做菜态大字。无头渲染无法确认原生输入层、屏幕阅读器、键盘和系统导航行为。

- **iPhone** 现有首屏方便浏览，但缺少「明天也想吃」的直接排期路径。保留一键今晚，另给日期和份量选择。采购整行可点、支持撤销，常用操作放在拇指可达区。手机付费墙首屏只见方案，必须验证小屏滚动能到退出、恢复和购买。
- **iPad** 本次只覆盖中英文横屏详情。双栏右侧首屏大部分是封面，做饭时用量在下方。浏览保留照片，操作时让配料和当前步骤并排。分屏变窄再拉宽，应保留选菜、滚动位置、输入和计时。参考 [Android 自适应基础质量标准](https://developer.android.com/docs/quality-guidelines/adaptive-app-quality/tier-3)。
- **Mac** 侧栏合集和详情左栏分类重复，周计划右侧仅是日期列表。建议把宽度给周视图、候选菜和采购差异预览。支持键盘搜索、移动焦点、确认、撤销。草稿页去掉彩色模拟进度和「写时复制安全守卫」，用「原文写了两勺，请确认用量」这类与当前内容相关的提示。
- **无障碍** 按仓库标准检查手机触控区至少 44 pt、做菜主按钮至少 48 pt。用 VoiceOver 从选菜走到完成，勾选状态与倒计时可读，避免逐秒抢读。按 [Apple 大字体验建议](https://developer.apple.com/videos/play/tech-talks/111433/)测试 200% 字号，覆盖中英文、深色、窄屏、减少动态效果。不能由语义树存在推定真机通过。

## 性能与代码可读性

Apple M3 Pro，当前 dev 依赖产物，临时 Rust 驱动用 rustc -O 编译。独立本地 SQLite，初始 4 道，使用 Runtime.save_recipe 逐步补到 100 和 1,000 道，新增仅基础字段。每档固定 12 项采购，反复切换首项，预热 10 次后记录 100 次，逐次核对状态，升序取第 50、95 个值。仅测 MiseUiState.toggle_shopping_item 同步返回耗时，未包含渲染、输入分发、真实平台触感或网络。

| 菜谱数 | P50 | P95 |
|---:|---:|---:|
| 4 | 1.134 ms | 1.656 ms |
| 100 | 5.282 ms | 5.695 ms |
| 1,000 | 41.905 ms | 45.894 ms |

[勾选](../../crates/features/src/state/commands.rs#L99)后调用[全量刷新](../../crates/features/src/state/mod.rs#L365)，[快照](../../crates/runtime/src/snapshot.rs#L41)读取菜谱、合集、计划、清单等，[查询](../../crates/store/src/recipes.rs#L252)先取所有 ID，再逐条加载菜谱。这是首要排查点，具体耗时占比仍需采样。封面异步解码与分页值得保留，但不能解决这条路径。

建议先让勾选只返回变更条目及计数，计时只刷新计时状态，保留完整快照用于启动和恢复。增加查询次数断言，勾选不得遍历菜谱表。按 [Apple 响应性指南](https://developer.apple.com/documentation/xcode/improving-app-responsiveness)区分离散交互约 100 ms 的可感知界限和连续渲染约 5 ms 的主线程工作预算。45.894 ms 不能直接换算为帧率。下一轮用最低支持真机 Release 测启动、快速滚动、连续勾选和计时并行，分别记录 P95、卡顿和内存峰值。

代码可读性的首要改进是让方法名与结果一致。preview 不应写库，tonight 要限定日期，applied 要有实际回执。保留现有分层，将演示数据限制在 demo 和截图入口，平台明确区分不可用、等待、成功、失败。每条核心路径配一个从界面到持久化再重开的测试。文档分别标注领域实现、界面接通、双机验收，避免一项测试代替三个结论。

## 商业验证顺序

1. **内部验证**。先修复表中影响数据和计时的路径。未通过的同步、导出和付费入口暂时隐藏。先验证一台设备离线可完成整顿饭，再测两台设备交接。
2. **10 户、两周小样本**。首周让家庭用自己的菜，无指导排三顿、分享一次、做完一顿。次周不提醒，观察是否再用。建议探索门槛为首周至少 8 户独立完成，次周至少 5 户主动复用。逐户记录中断原因，样本不足以推算市场留存。
3. **修正指标口径**。[现有北极星](../specs/product-strategy-and-roadmap.md)允许启动做菜即计入。建议同时记录「计划后开做」和「同一餐实际完成」，后者按家庭每周去重，剔除自动播种、演示和重复点击。尚无跨账号身份时用自愿测试家庭编号，避免把两台设备算两户。只记录任务结果和耗时，无需采集菜谱正文。
4. **验证付费**。先保留免费手动排餐、基本收录、采购、计时和数据取回。让复用家庭试用自动复排、减少重复采购和批量整理，观察省时与实际购买。现有年费与买断价格只作假设。分别核算净收入减去推理、同步和支持成本，买断按长期服务成本单算。留存未验证前暂停扩大广告，优先移除采购中的示例推广，保持开屏和做菜零广告。

本次只评审，不改变现有定价、路线图、产品代码或验收状态。
