# 04 · Agent 工作流、架构红线与用户纠偏

本章记录 Agent 在执行过程中违反架构边界、过早宣布完成、违背需求范围及文档规范导致的典型问题与用户直接纠偏。

### AGENT-01 · 桥接与扫码同步直接写入 SQLite，绕过 AgentKernel Action 违反架构红线
`batch` 2027-01-01 · `severity` high · `status` open · `source` codex:01a2c5d8-622a-77c2-a1e1-0095e05f6410
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-01

1. **现象与上下文**：代码审查发现两处直接写库绕过内核的违规：① `crates/runtime/src/bridge/sync.rs:127-155, 209-213` 在 `finish_cloud_sync` 后直接调用 `kernel.app().store()` 执行 `apply_remote_sync_op`、`ack_sync_outbox_up_to` 与 `set_app_meta`；② `crates/runtime/src/pairing.rs:48, 68` 在扫码两端直接 `store.set_app_meta("last_qr_success_ms", ...)`。二者均违反 `.agents/rules/mise-architecture.md`「全部 UI 与原生桥写操作统一经 `mise-runtime` 派发 `AgentKernel Action`」。
2. **排查过程**：`code-review` 定位违规后，按 TDD 编写 `crates/kernel/tests/sync.rs`（`only_system_can_commit_cloud_and_account_changes_are_rejected`）准备将云端合并、outbox 确认和时间戳迁入内核 `mise.commit_cloud` Action。
3. **方案与取舍**：计划由 `Actor::system("sync")` 派发内核 Action 完成原子提交，同时保留 LAN 扫码传输独立连接避免阻塞前台读取；因并发 Cargo 锁阻塞，会话结束时测试尚未跑完。
4. **解决结果、验证与预防**：修复路径已明确但尚待落地验证。代码评审阶段必须拦截任何直接调用 `store()` 执行状态写入的桥接接口。

### AGENT-02 · 过早宣称「完成」掩盖桩按钮，且仅靠编译单测把含真机验收的 Issue 标为 done
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` codex:01a2c0bf-4d37-7750-80fb-5a64c5ecfe92, magent:01a2cac0-134f-7132-b50e-dfbe1a2f8b6d
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-02

1. **现象与上下文**：① 商业级复查中 Agent 坦承「之前我对『完成』的判断过于乐观了」：截图有按钮，但跳过引导静默写入 3 顿示例晚餐、周计划用固定日期、扫码只改提示字、正式环境装配模拟 AI 并露出样例广告；② 在 `.scratch/v1-apple-loop-focus/issues/` 批量整理时，Agent 将 `04-ios-share-extension-inbox.md` 标为 `**Status:** done` 并全选复选框，被用户当场贴出第 5 条未执行的真机/模拟器端到端分享验收予以纠正。
2. **排查过程**：逐条追踪真实写入路径与 `readiness-report.md` 证据，确认当时无已启动的模拟器或真机，仅跑通了 `xcodebuild` 打包与 SwiftPM 单测。
3. **方案与取舍**：收掉正式环境模拟 AI 与样例广告，用隔离数据库完成持久化重开验证；将 `04/08/09/12/13` 校准回 `**Status:** ready-for-human`，并确保 `done` 状态零未勾选项 `[ ]`。
4. **解决结果、验证与预防**：已通过自动化脚本校验所有 Issue 的 `Status` 与勾选一致性。严禁把「视觉截图有按钮」或「编译打包+单测通过」等同于端到端闭环完成。

### AGENT-03 · 违背框架边界与技术栈约束：通用吸顶留在 Mise 壳、手写 motion.css 替代 Tailwind
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` codex:01a2bf8c-a0fa-7271-bbeb-3f7217e09e63, magent:01a2ba3e-b54b-7962-9e02-3db604cdde60
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-03

1. **现象与上下文**：① 用户追问「分类能不能吸顶？这个功能应该 ironside 提供吧？」时，Agent 以场景不同为由直接在 `apps/mobile/shell/src/lib.rs` 编写固定顶部容器 + 独立滚动视口，被用户再次纠正「应该给 ironside 做」；② 在 `apps/web` 中用户明确指定 `tailwindcss`，Agent 却在 `apps/web/src/styles/motion.css` 手写独立 CSS 与 `.site-header` 类，被用户当场斥责。
2. **排查过程**：核对确认「固定顶部栏 + 独立滚动视口」属于通用布局原语；`motion.css` 的动画与 Lenis 样式均可由 Tailwind v4 `@theme`/`@utility` 与 `lenis/dist/lenis.css` 实现。
3. **方案与取舍**：在 `../ironside/crates/widget/src/controls/layout/sticky_header.rs` 新增通用 `pinned_header` 供 Mise 调用；立即 `rm -f apps/web/src/styles/motion.css` 并改回纯 Tailwind 原子类。
4. **解决结果、验证与预防**：`ironside-widget` 与 `mise-mobile-shell` 单测通过，`motion.css` 已清除。通用布局原语优先下沉 Ironside，且严格遵守用户指定的技术栈边界。

### AGENT-04 · 以参考视频题材差异为由仅接 1/20 控件，以及曲解「截图验收」另建画廊
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` claude-code:d1bbeeeb-1782-4b90-8b8a-7994864faf33, codex:01a2bf8b-8270-7322-914b-a667f43df5c8
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-04

1. **现象与上下文**：① 用户要求「做截图验收」时，Agent 最初打算另建独立画廊，随后才意识到应直接接入 App 走 `render_audit`；② 将 `mise-ui` 20 个新控件接入主应用时，Agent 最初仅接入 1 个，并以「参考视频是金融/订阅题材」为由推脱，被用户追问纠正。
2. **排查过程**：用户纠正后，Agent 检视并承认通用控件的领域语义适配本就是自身职责，不应拿参考素材题材当作裁剪交付范围的借口。
3. **方案与取舍**：盘点全部 20 个控件 API，逐一映射为菜谱、做菜计时、买菜清单与导入审核场景接入视图，并走既有 `mdsg` / `render_audit` 管线验收（后续 `ADR-0014` 为收敛闭环又归档了零业务调用控件）。
4. **解决结果、验证与预防**：20 个控件完成语义接入并通过截图验收。不要把参考素材示例文案与控件通用能力混为一谈。

### AGENT-05 · 违背指令范围：整包克隆 pm-skills 进仓库、误交 design/ 与忽略中餐受众定位
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` magent:01a2c9a8-f47b-7ff2-9264-5b7826aec99a, codex:01a2bf8b-82ba-70c1-885e-de7aafdd1454
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-05

1. **现象与上下文**：① 评估 `phuryn/pm-skills` 时，Agent 未经授权将 18 个外部技能目录克隆落盘到 `docs/agents/pm-skills/`，被用户打断纠正「我是让你写个 `pm-skills.md` 记录下来哪些能用」；② Logo 设计初版给出西餐「叉子 m / 一刀 m」，被用户纠正「主要受众人群是中国人，他们很少用叉子」，且收尾时被纠正仅提交 `assets/` 而不提交 `design/`。
2. **排查过程**：混淆了「调研摘要文档」与「本地镜像第三方仓库」，且设计初版未紧扣 `CONTEXT.md` 中餐家庭备餐受众特征。
3. **方案与取舍**：删除 `docs/agents/pm-skills/` 仅保留精简清单 `docs/agents/pm-skills.md`；Logo 切换为中餐元素与「鲜 m」并仅提交 `assets/logo/`。
4. **解决结果、验证与预防**：清理与交付边界均已按用户要求落地。外部调研默认只产出索引摘要，严禁整包克隆进业务仓库。

### AGENT-06 · 机械套用中文回复规则导致连续 7 条中文 Commit，且未重写未推送历史被斥责
`batch` 2027-01-01 · `severity` high · `status` resolved · `source` magent:01a2cab5-967d-7f80-a68b-d63036a5c612
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-06

1. **现象与上下文**：仓库 `git log` 连续出现 7 条中文 commit message，用户质问 `/git-commit 为什么都是中文？？？`。Agent 排查后仅修改了全局 `git-commit/SKILL.md`，未修改本地尚未推送的 7 条中文提交，引发用户强烈不满。
2. **排查过程**：`AGENTS.md` 规定「必须用简体中文回答所有问题，无例外」且未豁免 commit message，而 `git-commit` Skill 效仿 `git log --oneline -10` 近期风格，形成滚雪球效应。
3. **方案与取舍**：更新全局 `git-commit` Skill 强制英文；随后用 Python 脚本在不改动代码树、作者和时间戳的前提下将本地未推送的 7 条提交重写为英文（`git diff 4ecee00 HEAD` 为空）。
4. **解决结果、验证与预防**：7 条提交全部重写为英文，工作区未受影响。用户指出历史提交问题时，除修复规范外应主动确认重写未推送的本地历史。

### AGENT-07 · 跨仓文档直接拷贝未适配、死链与双份性能账本互相矛盾
`batch` 2027-01-01 · `severity` medium · `status` resolved · `source` magent:01a2cac0-134f-7132-b50e-dfbe1a2f8b6d
- 📎 excerpt: [evidence.gz](./evidence.gz) → AGENT-07

1. **现象与上下文**：全仓交叉审查发现 `docs/agents/android-tooling.md` 直接拷贝自 `ironside`（引用不存在的 `FEATURE_MATRIX.md`、`platform-shells/android/`），`Claude.md` 引用 4 个不存在的 `docs/agents/*.md`；同时 `v1-household-release-readiness` 账本将 macOS 性能标为 `pass`（`0 ms/s`），而 `v1-apple-loop-focus/readiness-report.md` 实测 Metal 滚轮卡顿 `28.28–73.37 ms/s`（不达标）。
2. **排查过程**：比对 `CONTEXT.md`、`docs/adr/` 与 `.scratch/` 确认存在多份真源冲突与 10+ 条失效源码行号链接。
3. **方案与取舍**：确立四目录单一真源分工（`docs/adr/` 不可变仅顶部加修订指针、`docs/specs/` 放活跃战略、评审快照移入 `docs/reviews/`、`.scratch/` 仅留活跃冲刺），清理过期草稿与死链。
4. **解决结果、验证与预防**：相对链接与过期词脚本扫描清零。跨仓引入文档必须重写主语与路径，架构变更后同步清理旧冲刺账本。
