# `mise-ui` — 通用跨端 Ironside 公共组件库（已归档）

> **状态（ADR-0014）**：本 crate 已移出默认 Cargo Workspace 构建与门禁链路（根 `Cargo.toml` 设为 `exclude = ["crates/ui"]`）。全仓唯一业务在用的 `SegmentedPills` 已收口至 `crates/features`。本目录仅作历史通用控件参考归档保留。

面向移动与桌面应用的**业务无关**公共 UI 组件库（仅依赖 `ironside-core` / `ironside-engine` / `ironside-reactivity` / `ironside-widget`），零 `mise-core` / `winit` / WebView 依赖。所有组件自动适配 `ironside_widget::current_theme_tokens()`（Light / Dark），图形类控件统一输出 `VectorGraphicData`，并附带完整的 `SemanticRole` 语义树与 `UiTestHarness` 单元测试。

## 组件目录

### 图表与仪表（`charts`）
| 组件 / 函数 | 交互特征 |
| --- | --- |
| `BubblePackChart` + `pack_bubbles` | 层级圆堆积气泡图（零重叠黄金角螺旋 + 力导向弛豫），支持点击下钻、未选中兄弟柔暗与联动明细列表 |
| `CircularGauge` (`GaugeVariant`) | 7 种圆形仪表盘变体：`GradientArc`、`DotRingTimer`、`OpenArcProgress`、`OrbitalRadar`、`AnalogClock`、`CompassRing`、`SegmentedRing` |

### 选择器与日历（`pickers` / `calendar`）
| 组件 / 函数 | 交互特征 |
| --- | --- |
| `ArcDialPicker` + `value_from_arc_ratio` | 弧形刻度盘旋钮选择器，支持拖拽/点击、滚轮、方向键（`ArrowLeft`/`ArrowRight`/`Home`/`End`）与双单位读数 |
| `StagePicker` + `AmountStepper` | 数值步进头 + 3D/矢量载体展示舞台（支持拆封态切换）+ 底部横向样式选择卡 |
| `CalendarDayStrip` | 极简月历网格（选中实心圆、今日描边圆、有记录浅底圆）+ 折叠手柄切换月/周视图 + 当日条目带 |
| `NotebookCalendar` + `week_row_for_day` | 螺旋活页装订月历，日期格叠放角标，点击日期在**当前周行正下方**平滑展开内联明细抽屉 |

### 卡片与信息微件（`cards`）
| 组件 / 函数 | 交互特征 |
| --- | --- |
| `ScanExtractCard` (`ScanMode`) | 单据扫描 OCR 高亮框态与结构化明细汇总卡片之间切换 |
| `GenerationRevealCard` (`RevealPhase`) | `Processing`（极光渐变 + 环形进度）→ `Revealed`（渐显内容）→ `Dissolving`（确定性粒子消散） |
| `RolodexCardDeck` | 垂直滚筒折叠卡片组：焦点卡完整展开，上下邻卡折叠为紧凑胶囊摘要条，支持点击/滚轮/上下键切换 |
| `MicroWidgetCard` 套件 | 统一容器下的 6 种信息微件：`TrackerBarWidget`、`DateStepperWidget`、`QuickLedgerWidget`、`HabitHeatmapWidget`、`TimelineStripWidget`、`StickyNoteWidget` |
| `CatalogItemCard` + `QuantityStepper` + `FilterPillBar` | 暗色商品卡、筛选胶囊栏，以及从 `[+]` 展开为 `[- | count | +]` 的数量步进器 |

### 导航、反馈与立体展示（`navigation` / `feedback` / `showcase`）
| 组件 / 函数 | 交互特征 |
| --- | --- |
| `FloatingCapsuleDock` | 底部悬浮毛玻璃胶囊导航栏：两侧导航按钮 + 中央突出圆形主操作按钮 |
| `CutoutItemGrid` | 多列抠图风格圆形盘底视觉网格（含顶部分类筛选条与频次副标） |
| `QuickActionFan` | 桌面悬浮圆形触发钮展开毛玻璃遮罩 + 横向扇形快捷动作卡片（支持 `Escape` / 方向键） |
| `VerificationSheet` | 底部渐进校验面板：`Checking k of N` 逐项亮起绿勾/红叉，完成后自动收敛为单徽章并支持回看 |
| `PopupBookCarousel` | 桌面等距 3D 折纸立体书轮播：支持折页展开角插值、左右箭头/方向键切换，并关联 Sculta `.glb` 资产路径 |

## 3D 载体资产（Sculta）

由纯 Rust 无头 3D 建模引擎 **Sculta** 生成并通过 `--strict --scene` 严格水密校验（全部 `WT=ok NM=0 B=0 CW=ok`），见 [assets/models/README.md](assets/models/README.md)：

- `assets/models/paper_plane.{sculta,glb,png}` — 折纸飞机（`StagePicker`）
- `assets/models/wax_envelope.{sculta,glb,png}` — 火漆黑信封（`StagePicker`）
- `assets/models/coin_pouch.{sculta,glb,png}` — 束口绒布钱袋 + 硬币（`StagePicker`）
- `assets/models/popup_book.{sculta,glb,png}` — 等距折纸立体书房间（`PopupBookCarousel`）

## 快速使用

```rust
use ironside_reactivity::Signal;
use mise_ui::{CircularGauge, GaugeVariant, FloatingCapsuleDock, DockItem};

let gauge = CircularGauge::new(0.72)
    .variant(GaugeVariant::OpenArcProgress)
    .display_value("72")
    .label("Progress");

let active = Signal::new("home".to_string());
let dock = FloatingCapsuleDock::new(
    vec![
        DockItem::new("home", "Home", "⌂"),
        DockItem::new("calendar", "Calendar", "◫"),
    ],
    active,
)
.primary_glyph("+");
```
