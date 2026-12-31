# PM Skills 适配清单（来源：`phuryn/pm-skills`）

本文档是 **Mise** 选用第三方产品管理 Skills（[`phuryn/pm-skills`](https://github.com/phuryn/pm-skills)，`v2.3.0`，29.1K★，MIT License）的唯一真源，与 [android-tooling.md](./android-tooling.md) 对等。

- **上游概况**：全仓含 9 个插件 / 72 个纯 Markdown `SKILL.md` / 42 个命令工作流（其中 `pm-ai-shipping` 已迁至 `phuryn/product-engineering`，本仓有效为 8 个 PM 插件 / 69 技能 / 37 命令）。
- **Mise 阶段约束**：当前遵循 [ADR-0012](../adr/0012-household-release-and-monetization.md) 处于「内部联调 → 10 户家庭试用 → 扩大免费测试 → Pro 收费试点」路径；产品形态为 **Local-First、零强制账号、隐私优先的跨端纯原生家庭厨房应用**。

---

## 1. 使用前置裁剪原则（适配 Local-First）

上游技能默认面向带云端埋点的 SaaS 产品，在 Mise 中调用时统一遵守以下约定：

1. **隐私优先口径**：激活、留存与北极星观测采用家庭试用自愿记录的任务结果/耗时与定性访谈，严禁上传菜谱正文或个人厨房数据。
2. **数据主权底线**：变现与定价设计均保留基础离线闭环永久免费，并保持 `.mise` / Markdown / Schema.org 开放导出。
3. **证据分层**：实验与验收结论按 [ADR-0013](../adr/0013-cross-platform-task-and-quality-contract.md) 区分内核契约、持久化界面与真机实测。

---

## 2. 当前立即可用（P0：内部联调 → 家庭试用 → 首发前）

| Skill (`plugin/skill`) | 上游路径 | Mise 落点与验收用途 |
| :--- | :--- | :--- |
| **`pm-execution/strategy-red-team`** | `pm-execution/skills/strategy-red-team/SKILL.md` | 对 `product-strategy-and-roadmap.md` 与 ADR-0012/0013 提取承重墙假设，先做钢铁侠论证再红队压测，输出本周最低成本证伪实验与终止条件（Kill Criterion）。 |
| **`pm-execution/pre-mortem`** | `pm-execution/skills/pre-mortem/SKILL.md` | 家庭试用或 TestFlight 发布前做事前验尸，将风险分档为 `Tigers`（上线阻塞 / 30 天快修 / 追踪）、`Paper Tigers` 与 `Elephants`。 |
| **`pm-product-strategy/value-proposition`** | `pm-product-strategy/skills/value-proposition/SKILL.md` | 用 6 段式 JTBD（Who / Why / What before / How / What after / Alternatives）聚焦 C1 双职工小家庭迁移理由，直面微信群、小红书收藏、下厨房、Paprika 4、Mela、Crouton 等替代品。 |
| **`pm-product-discovery/opportunity-solution-tree`** | `pm-product-discovery/skills/opportunity-solution-tree/SKILL.md` | 把需求锚定到“每周家庭备餐闭环复购”单一期望结果，防止冰箱库存账本、社区评论、极客插件基建分散 1.0 聚焦度。 |
| **`pm-market-research/customer-journey-map`** | `pm-market-research/skills/customer-journey-map/SKILL.md` | 梳理「发现菜谱 → 收录校对 → 周末排餐 → 超市断网买菜 → 厨房湿手多菜并做 → 次周复用」跨端跨场景断点与摩擦点。 |
| **`pm-product-discovery/interview-script`** | `pm-product-discovery/skills/interview-script/SKILL.md` | 按《The Mom Test》生成 10 户家庭试用访谈提纲，聚焦上周真实买菜与做饭行为。 |
| **`pm-product-discovery/summarize-interview`** | `pm-product-discovery/skills/summarize-interview/SKILL.md` | 将家庭试用访谈记录提炼为 JTBD、流失断点、竞品对比信号与下周工程整改项。 |
| **`pm-market-research/survey-design`** | `pm-market-research/skills/survey-design/SKILL.md` | 设计 1–3 题无偏试用反馈表（先试测、诚实记录未回复偏差，任务完成后触发，零打扰做菜流程）。 |
| **`pm-marketing-growth/north-star-metric`** | `pm-marketing-growth/skills/north-star-metric/SKILL.md` | 界定 **Productivity Game**，收口唯一北极星指标（每周完成排餐→采购勾选→实际烹饪闭环的去重家庭数）与 3–5 个输入指标。 |
| **`pm-execution/prioritization-frameworks`** | `pm-execution/skills/prioritization-frameworks/SKILL.md` | 家庭试用收集问题后，用 Opportunity Score / RICE / Kano 排序修复项与新能力。 |
| **`pm-execution/test-scenarios`** | `pm-execution/skills/test-scenarios/SKILL.md` | 将家庭用户故事展开为主路径、空态、残缺导入、断网、权限拒绝、窗口缩放与读屏验收矩阵，对齐 ADR-0013。 |
| **`pm-market-research/competitor-analysis`** | `pm-market-research/skills/competitor-analysis/SKILL.md` | 持续对标商业（ReciMe / Paprika 4 / Crouton / Mela / AnyList / Umami / 下厨房）与开源（Mealie / Tandoor / KitchenOwl / Norish / Cooklang）竞品。 |
| **`pm-toolkit/privacy-policy`** | `pm-toolkit/skills/privacy-policy/SKILL.md` | 起草 App Store / Play / 鸿蒙上架前置隐私政策初稿，披露本地 SQLite、可选 iCloud Private DB、局域网 E2EE 与可选 BYOK/AI 边界（上架前交法务复核）。 |

---

## 3. 下一阶段可用（P1：扩大免费测试 → 公开上架 → Pro 收费试点）

| Skill (`plugin/skill`) | 上游路径 | Mise 落点与适用时机 |
| :--- | :--- | :--- |
| **`pm-go-to-market/beachhead-segment`** | `pm-go-to-market/skills/beachhead-segment/SKILL.md` | 扩大公测前锁定第一批最易打穿的种子滩头人群（Apple 双端家庭 / 社媒菜谱重度收藏者 / 数据主权极客）。 |
| **`pm-go-to-market/growth-loops`** | `pm-go-to-market/skills/growth-loops/SKILL.md` | 设计零重运营社区的内生飞轮：重点打磨 **Usage Loop**（分享菜单长图与 `.mise` 菜谱包一键导入）与 **Collaboration Loop**（伴侣共享采购清单）。 |
| **`pm-marketing-growth/positioning-ideas`** | `pm-marketing-growth/skills/positioning-ideas/SKILL.md` | 为官网（`apps/web`）与 App Store 商店页提炼差异化定位陈述。 |
| **`pm-product-strategy/monetization-strategy`** | `pm-product-strategy/skills/monetization-strategy/SKILL.md` | 对比免费基础 + 一次性买断工具层 + 托管 AI 算力订阅/额度包等变现模式及单户净毛利。 |
| **`pm-product-strategy/pricing-strategy`** | `pm-product-strategy/skills/pricing-strategy/SKILL.md` | 对标竞品价格带设计 Pro 权益分级与 Van Westendorp 付费意愿调研。 |
| **按需补充（上架与 V1.5 迭代期）** | `pm-execution/skills/{create-prd,outcome-roadmap,release-notes}` · `pm-go-to-market/skills/{gtm-strategy,ideal-customer-profile}` · `pm-marketing-growth/skills/value-prop-statements` · `pm-product-discovery/skills/analyze-feature-requests` · `pm-market-research/skills/sentiment-analysis` | 进入 V1.5（跨账号家庭共享、视频转写收录）与公测收集百条级反馈后按需启用。 |

---

## 4. 暂不采用 / 明确不适用

- **`pm-data-analytics`（`ab-test-analysis` / `cohort-analysis` / `sql-queries`）**：依赖大流量在线分桶与云端数仓，与当前 Local-First 小样本试用阶段不匹配。
- **B2B 销售与大型组织仪式类**：`competitive-battlecard`、`stakeholder-map`、`sprint-plan`、`brainstorm-okrs`、`pestle-analysis`、`porters-five-forces`、`ansoff-matrix`、`market-sizing`、`live-qa`、`live-polls`（后两者绑定 AskOne）。
- **与当前产品无关或已定型项**：`product-name`（品牌名与「鲜 m」标志已定型）、`review-resume`、`draft-nda`。
- **`pm-ai-shipping`**：上游 `v2.3.0` 起已迁至 `phuryn/product-engineering`，本仓已有独立 Cargo 质量门禁与 `mdsg` 视觉回归闭环。

---

## 5. 安装方式（按需单装，避免全量污染上下文）

仓库自有公开 Skill 真源为 `skills/`（请勿覆盖）。按需安装单个上游技能或指定插件：

```bash
# 仅列出全部可用技能
npx skills add phuryn/pm-skills -l

# 按需安装单个核心技能（示例）
npx skills add phuryn/pm-skills -s strategy-red-team
npx skills add phuryn/pm-skills -s pre-mortem
npx skills add phuryn/pm-skills -s interview-script

# 若使用 Claude Code 插件市场，可按领域单独启用插件
# /plugin marketplace add phuryn/pm-skills
# /plugin install pm-execution@pm-skills
```

---

## 6. 推荐调用顺序

1. **家庭试用启动前（风控与收口）**：`strategy-red-team` → `pre-mortem` → `test-scenarios` → `interview-script`
2. **两周家庭试用复盘（PMF 判定）**：`summarize-interview` → `customer-journey-map` → `opportunity-solution-tree` → `prioritization-frameworks`
3. **公测与上架筹备**：`beachhead-segment` → `value-proposition` → `positioning-ideas` → `growth-loops` → `privacy-policy`
4. **Pro 收费试点定稿**：`competitor-analysis` → `monetization-strategy` → `pricing-strategy` → `north-star-metric`
