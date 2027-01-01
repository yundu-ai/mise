# Mise 跨端体验与商业评审

> 历史评审快照（2026-12-30 · 基线 `f7935a7`）：文中源码行号仅对应评审当时提交；当前生效决策与放行状态请看 [ADR-0013](../adr/0013-cross-platform-task-and-quality-contract.md)、[ADR-0014](../adr/0014-focus-apple-loop-and-prune-unused-surface.md) 与 [readiness-report.md](../../.scratch/v1-apple-loop-focus/readiness-report.md)。

**建议进入小规模家庭试用，暂缓以 Pro 订阅为目标的公开获客。** Mise 已经能把一份手工录好的菜谱串到排餐、采购和做菜。普通家庭从外部带来的内容能否顺利走完同一条路，证据仍不足。最值得投入的一句话承诺是「周末在电脑排三顿晚饭，出门手机上有一张靠谱的购物单，回家直接照着做」。

## 一、用户为什么会换掉现在的工具

竞争对手还包括收藏夹、家庭群和系统提醒事项。只有当录入和校对的时间小于一周省下的整理、核对和重复沟通时间，迁移才有意义。按同一个家庭完成同一组晚餐的总耗时比较，记录中途回原网页、回聊天记录和手算的次数。

下表为查阅时各商店地区的约数，评分量并非活跃用户数。产品能力来自公开页面，未在同一设备上做竞品跑分。

| 参照 | 用户可感知的做法 | Mise 要通过的任务 |
|---|---|---|
| [下厨房，中国区 4.8 / 44 万](https://apps.apple.com/cn/app/id460979760) | 通过时令和人气降低选菜成本 | 家里现有菜谱能按人数、时间和忌口缩小到几个可行选项，先验证是否缩短决定时间 |
| [Paprika 4，美区 4.9 / 5.5 万](https://apps.apple.com/us/app/paprika-recipe-manager-4/id1303222868) | 网站收录、份量换算、步骤高亮和点按计时连在一起 | 分享一条支持的网站链接，校对后可排餐，开火时不用重新找原文 |
| [AnyList，美区 4.9 / 8.2 万](https://apps.apple.com/us/app/anylist-grocery-shopping-list/id522167641) | 家人共享清单，电脑规划、手机执行。[付费页](https://www.anylist.com/complete)列出个人每年 9.99 美元、家庭 14.99 美元 | 用户清楚知道发出去的是静态副本还是会更新的清单，改份量后不用重新核对全部食材 |
| [Crouton，美区 4.8 / 约 3 千](https://apps.apple.com/us/app/crouton-recipe-manager/id1461650987) | [Apple 2024 交互奖](https://developer.apple.com/design/awards/2024/)，步骤内查用量、免手翻步。评论也提到提醒事项和缩放 | 看当前步骤就知道用多少，计时结束能回到正确的锅和步骤 |
| [Pestle，美区 4.7 / 约 1,900](https://apps.apple.com/us/app/pestle-recipe-manager/id1574776971) | 更新记录披露过分屏丢选中项、家庭餐次未保存和做菜时息屏等修复 | 把这些故障直接纳入回归测试，尤其是编辑中改变窗口宽度 |

## 二、当前最昂贵的失败

### P0 · 同一道菜在不同页面给出不同数量

[领域缩放](../../crates/core/src/ingredient.rs#L112)保留三位小数，[详情](../../crates/features/src/views/detail/mod.rs#L227)有单位时通常显示一位，[做菜](../../crates/features/src/views/cooking.rs#L161)统一取整。本机用相同 Rust 格式验证，0.5 勺变成 0 勺，1.5 勺变成 2 勺。用户越依赖份量换算，越容易在最后一步遇到错误。

让详情、采购、导出和做菜共用数量显示规则，覆盖 0.25、0.5、1.5、无单位和「适量」。正数不能显示为零。做菜页现在按步骤文字是否包含食材名匹配，无匹配取前六项。优先使用已有的步骤食材 ID，缺关联时允许展开全部，避免把猜测标成该步用量。

### P0 · 收录成功与可以开火之间有距离

[收录入口](../../crates/features/src/state/commands.rs#L215)识别网址，[内核](../../crates/kernel/src/actions/inbox.rs#L116)从传入内容提取 JSON-LD。只传 URL 且没有 AI 提供方时，兜底取首个非空行作标题。粘贴链接和传入网页源码的结果差别很大。模拟器收录页按钮写着「立即解析为草稿」，用户很难预判需要补录多少。

先支持一组可公开读取的结构化网页。结果明确分「可排餐」「缺用量或步骤」「仅保存来源」。原文和来源可回看，失败可重试，手工补录不丢内容。对不完整菜谱保留收藏能力，排餐时显示缺口。不要凭空填克数。

用仓库根目录的 CookLikeHOC.mise 导入独立空库，340 条中 177 条有关联封面，44 条无食材，51 条无步骤，286 条同时有食材和步骤。1,581 行食材的 quantity 全为空，864 条步骤没有非空食材关联。部分条目本身就是底料或酱料。这反映了该包的可用性，不能由此断定解析器丢失数据，也不能外推至内置包或所有用户。要按原文逐项核对后再分配给内容或导入开发。

### P0 · 清单要能在超市直接用

[合并实现](../../crates/core/src/shopping.rs#L189)已有同量纲换算、保留来源和异量纲分列，名称只去首尾空白并转小写。中文审计图出现「嫩姜丝」「小葱段」，实库还有「葱花」「葱段」。用户仍需自己把加工形态翻译成要买的东西。

保留原文，单列采购名、加工方式和来源。只对明确别名建议合并，允许撤销，组合料不自动拆分，洋葱和小葱不可合并。用十道真实中餐与人工清单对照，改份量、换菜、撤菜、离线重启后检查已买标记、常备项和来源。错误合并、静默漏项和已有勾选无故丢失均应阻止放量。

### P0 · 跨端承诺必须能被用户验证

[Apple 同步桥](../../platforms/apple/MiseAppleKit/Sources/MiseAppleKit/Bridge/MiseRustBridge.swift#L145)提供推送方法，本次在 Swift 源码中未找到应用调用该方法或实例化传输器的路径。局域网配对、同账号云同步、跨账号家庭协作、Apple 购买权益共享应分别描述。[现有路线图](../specs/product-strategy-and-roadmap.md)已将跨账号协作后移。

用 Mac 排三餐，手机接收后断网勾选，Mac 改其中一餐，再联网重启双方，核对重复项、冲突、丢失和最后成功时间。若只支持手动传输，界面明确写「发送副本」和接收时间，失败可重试或导出文件。锁屏计时同时测允许通知、拒绝通知、后台恢复与取消。没有真机结果前不宣传自动同步或可靠后台提醒。

## 三、画面和平台行为

本次 mdsg check 静态扫描 36 个文件，零规则违规，三个 UI 包测试通过。逐张浏览 21 张无头 GPU 图，另查看运行中 iOS 模拟器的收录页。截图使用[演示构造器](../../tools/visual-audit/src/main.rs#L315)，无法证明持久化环境、系统键盘、读屏和真实支付状态。

| 场景 | 看到的结果 | 下一版验收 |
|---|---|---|
| 手机 | 今天页开做按钮醒目，底栏稳定。库页四张纯文字卡片，移动做菜页没有对应审计图 | 有图、无图、长标题混排也能扫读时间和人数。补做菜、键盘展开、计时托盘与底栏共存的末行可达性测试 |
| iPad | 双栏能同时看到列表和详情，顶部导航与手机不同 | 在窄宽来回切换，保留菜谱、草稿光标、筛选、滚动位置和计时。覆盖 599/600/601 pt 和非对称安全区 |
| Mac | 左栏和双栏有利于查找。今天页左侧一张主卡，右侧纵向列表，跨天比较仍要逐项读日期 | 宽窗提供按工作日比较、批量改人数和撤销。键盘可搜索、排餐和返回，窄窗自动折叠次要面板 |
| 付费页 | 390 pt 中文标题「享受」的「受」单独占行。无商品状态下大面积留白，仅有去广告权益和恢复购买 | 优先显示可兑现的具体权益、价格周期与恢复入口。分开验证加载、无商品、取消、失败、已购和家庭共享 |
| HarmonyOS | 仓库记载已做输入和切页真机回归，本次没有重测 | 保持已支持流程，补返回键、分享取消、权限拒绝和分屏恢复，按端列出支持范围 |

按 [Apple 无障碍指南](https://developer.apple.com/design/human-interface-guidelines/accessibility)检查字号放大、读屏顺序、对比度及减少动态效果。依[项目规范](../designs/DESIGN.md)实测热区至少 44 pt、厨房主操作至少 48 pt。参考 [Android 列表详情规范](https://developer.android.com/develop/adaptive-apps/guides/canonical-layouts)与[华为窗口适配说明](https://developer.huawei.com/consumer/cn/doc/harmonyOS-faqs/faqs-computer-1/)，按可用窗口与任务调整布局。验收时让读屏用户独立选菜、改份量、勾选、启动与取消计时。

**具体交互缺口**：[普通卡片](../../crates/features/src/views/library/cards.rs#L124)把「今晚」快捷操作放在封面浮层，无图分支只补了元数据。缩略图分支另有按钮。这个区别让缺照片的私房菜更难排进今晚。建议把排餐操作放在所有卡片都能到达的固定位置，图片仅影响浏览。测试同时覆盖有图、无图、解码中和解码失败。

## 四、工程上值得学什么

GitHub 星数为查阅时近似值，仅用于筛选关注度。性能、可读性和维护成本分开判断。

| 开源参照 | 可复用的经验 | Mise 的落点 |
|---|---|---|
| [Immich 124.7k](https://github.com/immich-app/immich) | [后台缩略图任务](https://docs.immich.app/developer/architecture/)与交互分离 | 保留异步解码，按可见范围加载，快滚后不让过期请求挤占当前首屏 |
| [Zed 97.8k](https://github.com/zed-industries/zed) | [Metal 120 FPS 优化记录](https://zed.dev/blog/120fps)从具体帧分析瓶颈 | 对 Ironside 分别测输入、状态更新、布局、纹理上传和呈现，不能由 Rust 或 GPU 推断流畅 |
| [Joplin 57.9k](https://github.com/laurent22/joplin) | 离线可用、跨五端和网页剪藏 | 收录先可靠留存原文，联网解析与同步可以独立重试 |
| [Now in Android 22.2k](https://github.com/android/nowinandroid) | [架构导读](https://github.com/android/nowinandroid/blob/main/docs/ArchitectureLearningJourney.md)用一次动作解释数据流、数据源和界面状态 | 为「改晚餐人数」写一条调用链和失败回滚测试，新人能从按钮追到 SQLite 再回界面 |
| [Mealie 14.3k](https://github.com/mealie-recipes/mealie) | URL 导入、手工录入、排餐与采购共用菜谱数据 | 用同一组网址盲测标题、份量、食材、步骤、来源和校对时间 |

**保留共享核心与独立端壳。** [现有测试](../../crates/features/src/state/tests.rs#L63)已经能串起手工录入、晚餐、购物、计时和完成。[计时更新](../../crates/features/src/state/commands.rs#L334)只取可见计时器，是合理的局部刷新。下一步把这种方式延伸到购物勾选。当前 [MiseUiState](../../crates/features/src/state/mod.rs#L178)有 56 个公开字段，混合了查询结果、配对、价格和编辑状态。优先围绕一次购物操作收拢读写范围，保持单一数据源，不另起框架。

**先解决随菜谱数量增长的读取量。** [移动视图](../../crates/features/src/views/library/mod.rs#L111)限制首批卡片，宽屏取全部可见结果。[全量快照](../../crates/runtime/src/snapshot.rs#L43)调用[查询](../../crates/store/src/recipes.rs#L252)，先取所有 ID，逐项读主记录、分类、食材、步骤。340 条完整记录只算这部分就是 1 + 4 × 340 = 1,361 次 SQL。此结论针对一次全量快照，不代表每帧执行。先测调用频次，再做列表摘要批量读取、详情按需加载、购物变化局部刷新。保持按食材搜索和分类结果不变。

本机 arm64 现有 debug CLI 对上述库导出完整 Schema.org JSON，预热 2 次，30 次中位数 39.7 ms，P95 43.5 ms。包括进程、查库、序列化、文件写入，二进制未重新构建。仅作复测基线，不能当成移动端点击延迟或数据库耗时。

建议用 Release 真机固定 4、340、3,000 条三档，记录机型、系统、刷新率和温度。冷启至可点、切页、中文输入、勾选、快滚、退后台恢复各测 30 次，保留原始轨迹、P50、P95、峰值内存。建议初始目标为点击至首个可见反馈 P95 低于 100 ms，连续滚动卡顿率不超过 10 ms/s，另记录 60/120 Hz 下的帧分布。依据 [Apple 响应性说明](https://developer.apple.com/documentation/xcode/improving-app-responsiveness)和 [XCTest 卡顿测量](https://developer.apple.com/videos/play/wwdc2020/10077/)。这些是待验证的项目目标。

## 五、什么时候值得卖 Pro

[付费页](../../crates/features/src/views/paywall.rs#L93)仅展示去广告。[菜谱库](../../crates/features/src/views/library/mod.rs#L105)和[购物页](../../crates/features/src/views/shopping.rs#L147)这两处示例广告要求 runtime 为空。未确认另有生产填充，不能把演示曝光计入收入。商品目录空的截图也不能说明 StoreKit 购买失败。当前缺少沙盒购买、取消、退款、恢复与跨端权益实测。应保留开屏和做菜零广告，避免通过增加干扰制造付费需求。

1. **先验证省时。** 邀请 10 个双职工家庭，交替使用原有工具和 Mise 安排相近的三顿晚餐。记录从自带链接到第一张可用清单的时间、人工纠错和漏买项。建议至少 8 户无指导完成，且中位耗时优于原流程，再扩大测试。小样本仅用于发现阻碍。
2. **再验证重复使用。** 保留[现有北极星](../specs/product-strategy-and-roadmap.md)，另看第一周排餐并实际勾选、完成对应做菜记录的家庭，第二周有多少自发重复。分开统计只点开做菜就退出的人。试用期用自愿记录，避免上传菜谱原文。若主要阻碍是伴侣无法更新同一张清单，再提前跨账号协作。
3. **最后验证付费。** 对重复使用者分别展示「批量导入与校对」「复用上周菜单并自动重算采购」原型，测节省分钟数、选择率，再对已交付能力测真实购买和退款。保持基础离线闭环免费。买断仅承诺可长期承担的能力，持续云端计算另核算成本。每付费家庭贡献按商店实际净回款扣除解析、同步和支持成本计算，未取得续费和获客成本数据前不推算长期利润。

## 复查入口

使用临时目录，避免碰真实厨房数据。第三方包仅作本地样本，不随报告分发。

```sh
d=$(mktemp -d)
skills/mise-design/scripts/mdsg --json check --out "$d/shots"
target/debug/mise-cli --data-dir "$d/data" import CookLikeHOC.mise
target/debug/mise-cli --data-dir "$d/data" export --format schema-org --out "$d/all.json"
sqlite3 "$d/data/mise.db" 'SELECT count(*), count(cover_media_id) FROM recipes;
SELECT count(*), count(quantity) FROM ingredient_lines;
SELECT count(*) FROM recipes r WHERE NOT EXISTS (SELECT 1 FROM cook_steps WHERE recipe_id=r.id);
SELECT count(*) FROM recipes r WHERE NOT EXISTS (SELECT 1 FROM ingredient_lines WHERE recipe_id=r.id);'
```
