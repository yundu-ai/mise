# Domain labels: ShoppingList aisles, units/notes, ads, notifications, servings

aisle-produce = 蔬菜水果
aisle-protein-dairy = 肉蛋水产
aisle-pantry = 干货调料
aisle-chilled-frozen = 冷冻冷藏
aisle-other = 其他

shopping-note-to-taste = 适量
shopping-export-title = Mise 采购清单
shopping-export-section = 【{ $aisle }】
shopping-export-line = - { $name }：{ $amount }
shopping-reminder-line = [{ $aisle }] { $name } ({ $amount })
shopping-export-ready = 采购清单已整理好（共 { $count } 字），可直接分享到微信或提醒事项。
shopping-export-from-recipes = 来源：{ $recipes }
shopping-pantry-badge = 常备已有
shopping-item-count = { $count } 项待买

servings-count = { $count } 人份
recipe-count = { $count } 道菜谱
draft-count = { $count } 份待确认草稿
step-count = { $count } 个步骤

timer-notification-title = 计时结束：{ $label }
timer-notification-default-label = 烹饪计时

ad-badge-sponsored = 推广
ad-sample-title = 周末鲜食材次日达 · 精选应季蔬菜礼盒
ad-sample-subtitle = 与 Mise 家庭周计划搭配，省去超市排队
ad-sample-cta = 了解详情
ad-sample-upgrade-cta = 升级 Mise Pro 去广告
ad-sample-sponsor = Mise 精选伙伴

status-recipe-saved = 已保存至本地菜谱库。
status-recipe-deleted = 已从本地菜谱库删除。
status-draft-accepted = 已确认并写入正式菜谱库。
status-draft-discarded = 已丢弃待审草稿。
status-inbox-submitted = 已收录为待审草稿。
status-demo-mode = 当前为演示模式（未挂载本地 SQLite）。
status-starter-reloaded = 预置菜谱已刷新：新增 { $imported }，更新 { $updated }，未变 { $skipped }，待审冲突 { $conflicts }。
status-bundle-imported = 菜谱包导入完成：新增 { $imported }，更新 { $updated }，跳过 { $skipped }，待审冲突 { $conflicts }。
status-bundle-path-missing = 请先填写本地 .mise 菜谱包路径（或设置 MISE_IMPORT_BUNDLE）。
status-recipe-title-empty = 菜谱标题不能为空。
status-plugin-no-runtime = 当前未挂载运行时，无法执行插件动作。

ingredient-unknown-quantity = 用量待补
