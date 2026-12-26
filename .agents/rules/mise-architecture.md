---
name: mise-architecture
description: Mise 四包共享库与双端应用壳的分层单向依赖架构、领域边界红线、模块化规范与提交前质量门禁。在修改或新增 crates/ 或 apps/ 下任何代码时遵守。
---

# Mise 架构与编码规范（`crates/` + `apps/`）

## 1. 四包共享库 + 双端应用壳的分层单向架构

Mise 采用「共享核心库（`crates/`）+ 平台薄壳（`apps/`）」的扁平 Cargo Workspace 结构。`crates/` 目录名不重复 `mise-` 前缀（包名统一为 `mise-*`），所有包严格遵守自底向上的单向依赖，严禁下层反向依赖上层，严禁平台壳之间横向依赖：

1. **第 1 层 — 纯领域模型层（`crates/core` / `mise-core`）**：
   - 仅依赖 `serde`、`thiserror`、`uuid` 等极简纯数据依赖，**零 SQLite、零图形/UI、零网络、零 Ironside 依赖**。
   - 承载全部领域实体与值对象（术语以 `GLOSSARY.md` 为唯一真源）：`Recipe`、`RecipeOrigin`（CoW Fork）、双态 `IngredientLine` 与份量缩放、`CookStep`、`Collection`、`CookLog`、`MediaAsset`、`CookSession`、`CookingTimer`、`RecipeDraft`、`Visibility`、`RecipeBundleManifest`、分数索引 `position_between`、`HlcClock`/`HlcTimestamp` 与平台无关 `SyncTransport` trait。
2. **第 2 层 — 本地持久化、同步与便携包层（`crates/store` / `mise-store`）**：
   - 单向依赖 `mise-core` 与本地存储/编解码依赖（`rusqlite`、`image`、`sha2`、`flate2`、`crc32fast`），**零 UI/窗口/图形依赖**。
   - 实现本地 SQLite 单一真源（`MiseStore` + `SAVEPOINT` 原子写，ADR-0001）、字段级 HLC-LWW 增量同步引擎与先推后清 outbox（`sync/`，ADR-0004）、外部内容寻址 `MediaStore` 与可达性 GC（`media.rs`，ADR-0005）、以及 `.mise`（UTI `com.mise.recipe-bundle`）安全 ZIP 与 Markdown 双向导入导出（`bundle/`）。
3. **第 3 层 — 无头语义内核层（`crates/kernel` / `mise-kernel`）**：
   - 单向依赖 `mise-core`、`mise-store`、`ironside-core` 与 `ironside-kernel`，**零窗口、零图形、零网络依赖**。
   - 实现无 UI 的 `MiseKernelApp`（`ironside_kernel::KernelApp`），承载 JSON Schema Draft 2020-12 类型化 `Action`（`actions/`）、8 大语义族 `SemanticTree`（`semantic.rs`）、多 `CookSession` 与全局 `CookingTimer` 托盘状态机，以及 AI `RecipeDraft` / `Approval` 写入守卫（ADR-0003）。
4. **第 4 层 — 共享跨端 UI 表现层（`crates/app` / `mise-app`）**：
   - 单向依赖 `mise-core` 与 `ironside-{core,engine,reactivity,widget}`，**不引入 `winit`、桌面窗口宿主或特定平台 SDK**。
   - 提供温暖编辑杂志风主题（Light / Warm Charcoal Dark 自适应，`theme.rs`）、GPU 自绘浏览/详情/做菜/草稿审阅视图（`views.rs`）、统一 6 类 `.native()` 编辑表单（`editor.rs`）、全局常驻计时托盘以及平台无关的 `PlatformCapabilities` 桥接 trait（`bridge.rs`）。
5. **第 5 层 — 平台薄壳启动层（`apps/`，彼此零横向依赖）**：
   - `apps/desktop`（`mise-desktop`，二进制名 `mise`）：macOS / 桌面端极薄启动入口，通过 `ironside-ui`（`desktop-winit` + `bitmap`）挂载 `MiseApp`。
   - `apps/mobile/bridge`（`mise-mobile-bridge`，`staticlib`）：移动 C-ABI 桥接，仅依赖 `ironside-ui`（`default-features = false, features = ["bitmap"]`）与 `mise-app`，导出 `mise_mobile_register()` 与 Ironside 移动控制面符号，**严禁引入 `winit` 或任何 WebView/DOM 依赖**。
   - `apps/mobile/ios`：iOS Xcode 工程（`MiseApp.xcodeproj`、`build-ios.sh`、`run-sim.sh`），复用 `../ironside/platform-shells/ios` 的 `IronsideShell`，并承载 Mise 项目侧的薄 Swift `CloudKitSyncTransport` 适配器。

## 2. 文件组织、命名与模块化硬规范

文件夹名称已经确立了模块与领域的命名空间，所有 `crates/*/src/**/*.rs` 与 `apps/**/src/**/*.rs` 必须遵守以下硬性规则：

1. **生产源文件行数硬红线（严格 ≤ 500 行）**：
   - 任何手写生产源文件严禁超过 500 行；逼近 400 行或超过 500 行时，必须按「高内聚、低耦合」拆分为同功能子目录模块（例如 `sync/{mod,record,apply,state,tests}.rs`、`bundle/{mod,archive,markdown,zip_io,tests}.rs`、`actions/{mod,recipes,logs,cooking,drafts,tests}.rs`）。
2. **禁止 `A/A.rs` 模块套娃（零 `clippy::module_inception`）**：
   - 子目录内文件严禁与父目录同名或使用 `#[allow(clippy::module_inception)]`，且 `crates/` 下的目录名严禁重复 `mise-` 项目前缀（如 `crates/core` 而非 `crates/mise-core`）。
3. **禁止重复父目录前缀或后缀**：
   - 子文件只描述当前目录上下文中的职责角色，严禁重复父目录名作为前缀或后缀：
     - 正例：`bundle/{archive,markdown,zip_io}.rs`、`sync/{record,apply,state}.rs`、`actions/{recipes,logs,cooking,drafts}.rs`
     - 反例：`bundle/mise_bundle.rs`、`sync/sync_engine.rs`、`actions/recipe_actions.rs`
4. **领域子目录收敛与禁止同前缀平铺**：
   - 同一职责的多文件必须收敛进独立子目录（`<module>/mod.rs` + 子文件），并通过 `mod.rs` 统一 `pub use` 保持对外 API 扁平稳定，禁止在父目录平铺多个同前缀文件。
5. **测试文件归位与严禁 `#[path = "..."]`**：
   - 子目录模块的单元测试统一放进该子目录内部的 `tests.rs`（在 `mod.rs` 声明 `#[cfg(test)] mod tests;`）。
   - 仅单文件模块的伴生测试命名为同级 `<file>_tests.rs`（如 `crates/core/src/recipe_tests.rs`）。
   - 全仓严禁使用 `#[path = "..."]` 属性。
6. **规则与技能单一真源**：
   - 仓库级 Agent 规则统一放在 `.agents/rules/*.md`，并通过相对路径软链接（`../../.agents/rules/<name>.md`）挂载到 `.claude/rules/`。

## 3. 核心业务不变量与框架边界红线

1. **Local-First SQLite 单一真源（ADR-0001 / ADR-0004）**：业务状态与离线合并逻辑必须沉淀在 Rust 内核与本地 SQLite，严禁在 Apple 侧引入 SwiftData/CoreData 绕过 Rust 真源；同步 outbox 必须推送成功后再按 `seq` 确认清理。
2. **Copy-on-Write 独立菜谱 + 独立 `CookLog`（ADR-0002）**：社区 Fork、导入或 AI 生成的 `Recipe` 均为独立拥有副本并通过 `RecipeOrigin` 溯源；`CookLog` 只增不修改父 `Recipe`。
3. **AI 写入强制走 `RecipeDraft` / `Approval` 守卫（ADR-0003）**：任何 AI/Agent 发起的创建或修改菜谱操作必须先暂存为 `RecipeDraft` 并经人工确认或 Ironside `Approval`，禁止静默篡改正式菜谱库。
4. **内容寻址外部媒体存储（ADR-0005）**：图片二进制严禁以 BLOB 存入 SQLite；必须按 SHA-256 `MediaId` 存于外部媒体目录并做长边 `<= 2048px` 规范化与可达性安全 GC。
5. **Ironside vs. Mise 框架边界**：通用原生 OS 能力（iOS `PHPicker`/macOS 选图、防锁屏常亮、定时本地通知）长期归属 `ironside` 框架复用；`CloudKitSyncTransport` 与食谱业务规则留在 `mise` 项目侧。

## 4. 提交前必跑质量门禁

```bash
# 1. 仅格式化 Mise 自有 crate（避免触碰 ../ironside 路径依赖）
cargo fmt -p mise-core -p mise-store -p mise-kernel -p mise-app -p mise-desktop -p mise-mobile-bridge -- --check

# 2. 全工作区 Clippy 零警告与全量单元测试
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline

# 3. 结构与行数红线自检（≤ 500 行、零 module_inception、零 #[path]）
python3 -c 'import pathlib; bad=[(sum(1 for _ in p.open("rb")), str(p)) for root in ("crates","apps") for p in sorted(pathlib.Path(root).glob("**/src/**/*.rs"))]; assert not [x for x in bad if x[0]>500], bad'
! grep -rn "module_inception\|#\[path" crates/ apps/

# 4. 移动桥接零 winit / 零 Web DOM / 零 WebView 依赖树审计
! cargo tree -p mise-mobile-bridge --edges normal --offline | grep -Eq "\b(winit|web-sys|wasm-bindgen|js-sys|wry)\b"

# 5. 双端构建验证（macOS + iOS Simulator）
cargo build -p mise-desktop --offline
bash apps/mobile/ios/build-ios.sh --sim --debug
```
