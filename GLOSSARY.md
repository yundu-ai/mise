# Mise

Mise 是一个面向个人、社区与 AI 协作的跨端食谱与烹饪助手领域上下文，覆盖从菜谱收录、备料换算、厨房实操到烹饪复盘与分享的全流程。

## Language

### 菜谱与内容

**Recipe（菜谱）**:
用户个人库中一份独立拥有、可自由编辑的烹饪配方，包含标题、基准份量、**IngredientLine** 列表、**CookStep** 列表、图片附件与 **RecipeOrigin**。
_Avoid_: 菜单、食谱卡片、条目

**RecipeOrigin（菜谱来源）**:
描述一份 **Recipe** 的出处与谱系，包括原创、从社区复制（Fork，记录原菜谱标识与作者）、外部导入或由 AI 协作生成。
_Avoid_: 引用、父节点、链接

**IngredientLine（食材行）**:
**Recipe** 中的单条用料记录，由标准食材名、可选精确数值、单位、分组（如主料/腌料/料汁）及非数值备注（如“少许”“切丁”）构成；仅当存在精确数值时参与份量缩放。
_Avoid_: 原料文本、配料项

**CookStep（烹饪步骤）**:
**Recipe** 中的单个有序操作单元，描述做法说明、可选步骤图、可选关联的 **IngredientLine** 子集以及建议时长（用于一键启动 **CookingTimer**）。
_Avoid_: 流程、段落

**Collection（合集）**:
用于组织多份 **Recipe** 的分组集合（如“快手工作日”“家宴硬菜”），一份 **Recipe** 可同时属于多个 **Collection**。
_Avoid_: 文件夹、分类目录

**NutritionProfile（营养成分）**:
附着在 **Recipe** 上的结构化营养信息（包含热量、蛋白质、脂肪、碳水化合物、钠及基准份量说明），语义对齐 Schema.org `NutritionInformation`。
_Avoid_: 热量表、卡路里文本

### 烹饪实操与复盘

**CookSession（烹饪会话）**:
用户进入沉浸式做菜模式执行某份 **Recipe** 时的临时运行态，包含当前选定的目标份量、步骤进度、食材勾选状态与一组并发的 **CookingTimer**；系统允许多个 **CookSession** 同时活跃以便并行烹制多道菜，并共享全局常驻计时托盘。
_Avoid_: 做菜页面、播放态

**MediaAsset（媒体资产）**:
按文件内容 SHA-256 哈希寻址的不可变二进制媒体（如菜品成品图、步骤图、**CookLog** 实拍图），独立存储于本地媒体目录并与结构化数据分离同步。
_Avoid_: 图片字段、BLOB、附件文件

**CookingTimer（烹饪计时器）**:
挂属于 **CookSession** 的独立倒计时实例，可从 **CookStep** 建议时长一键创建或手动创建，多路并发运行并在应用退至后台时触发系统提醒。
_Avoid_: 闹钟、定时器

**CookLog（烹饪日志）**:
某次实际下厨完成后附着在 **Recipe** 下的独立复盘记录，包含日期、实拍图、口感评分与调整笔记，不修改 **Recipe** 本体。
_Avoid_: 评论、修改记录、版本

### AI 协作与可见性

**RecipeDraft（菜谱草稿）**:
由内置 AI 或外部 Agent 提议创建或修改、尚未经用户确认落盘的待审 **Recipe** 快照；经用户确认后才写入正式菜谱库。
_Avoid_: 临时菜谱、AI 回复

**Visibility（可见性）**:
一份 **Recipe** 的公开范围，分为仅自己可见（Private）、仅凭链接只读分享（Unlisted）与公开发布至社区（Public）。
_Avoid_: 权限、状态

### 导入导出、契约与开放扩展

**RecipeContract（菜谱标准契约）**:
用于跨工具、用户自定义与 AI 协作的权威 **Recipe** 交换格式，以 Schema.org `Recipe`（JSON-LD）为语义基线并提供机器可校验的结构规范。
_Avoid_: 自定义 JSON、私有导入格式

**RecipeBundle（菜谱便携包）**:
以 `.mise` 为扩展名（UTI `com.mise.recipe-bundle`）的自包含 ZIP 归档文件，封装一份或多份 **Recipe**（可选附带 **Collection** 与 **CookLog**）的契约化清单与对应内容寻址 **MediaAsset**，用于离线备份、跨端迁移、社区分发与无后端点对点分享；系统同时支持纯文本 Markdown 格式的双向导入导出。
_Avoid_: `.ms` 文件、压缩包、备份文件

**StarterPack（预置菜谱包）**:
应用首次启动时自动装载的默认 **RecipeBundle**，用于提供开箱即用的初始 **Recipe** 与 **Collection**。
_Avoid_: 测试数据、内置演示、假数据

**MisePlugin（Mise 插件）**:
用户或第三方为 Mise 编写的沙箱化可扩展单元，通过受控权限与扩展点提供自定义菜谱导入、**Recipe** 改写（经 **RecipeDraft** 审批）、派生工具或受控界面扩展能力。
_Avoid_: 脚本、外挂、补丁
