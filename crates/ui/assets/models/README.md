# Mise UI 3D 载体资产（Sculta）

本目录存放由 **Sculta**（`sculta 0.5.1 (WASM)`，纯 Rust 无头 3D 多面体建模引擎）生成的 4 个通用水密（严格 `WT=ok NM=0 B=0`）3D 载体资产，包含声明式源脚本（`.sculta`）、多材质 glTF 二进制模型（`.glb`）和四视图工作室预览图（`.png`）。

> 所有 `.glb` 导出均使用 `--strict --scene`，以保留多命名部件与各自独立的 PBR 材质参数（未做破坏性布尔合并）。导出后的 `.glb` 已额外通过 `sculta inspect --json` 复核，4 个资产均满足 `watertight: true`、`consistent_winding: true`、`non_manifold_edges: 0`、`boundary_edges: 0`。

## 资产清单与校验摘要

| 模型 | 对应参考 / 组件路径 | 部件数 | 顶点 / 面 / 三角面 | 边界盒 `bbox`（Sculta Z-up, m） | 尺寸 `size`（m） | 体积（m³） | 水密性校验 |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `paper_plane.{sculta,glb,png}` | m08 载体 1（浮层卡片/发送飞跃载体；`packages/ui/src/overlays/`） | 7 | 104 / 90 / 180 | `[-0.75, -0.80, -0.32] .. [0.75, 0.94, 0.21]` | `[1.50, 1.74, 0.53]` | 0.048 | `WT=ok NM=0 B=0 CW=ok` |
| `wax_envelope.{sculta,glb,png}` | m08 载体 2（浮层卡片/密信封缄载体；`packages/ui/src/overlays/`） | 8 | 1477 / 2752 / 2938 | `[-1.00, -0.68, 0.00] .. [1.00, 0.68, 0.18]` | `[2.00, 1.36, 0.18]` | 0.320 | `WT=ok NM=0 B=0 CW=ok` |
| `coin_pouch.{sculta,glb,png}` | m08 载体 3（浮层卡片/资产钱袋载体；`packages/ui/src/overlays/`） | 8 | 3264 / 5088 / 6496 | `[-0.53, -0.90, 0.00] .. [0.56, 0.55, 1.10]` | `[1.09, 1.45, 1.10]` | 0.586 | `WT=ok NM=0 B=0 CW=ok` |
| `popup_book.{sculta,glb,png}` | d02 桌面控件（等距微缩立体书房间；`packages/ui/src/surfaces/tile.rs`） | 35 | 990 / 1432 / 1852 | `[-0.90, -0.94, 0.00] .. [0.90, 0.94, 1.48]` | `[1.80, 1.88, 1.48]` | 1.275 | `WT=ok NM=0 B=0 CW=ok` |

## 建模要点

### 1. `paper_plane` — 折纸飞机
- **造型**：采用多段 `loft` 实心薄板棱柱沿机身方向放样，并经 `rot(-90, 0, 0)` 映射到机头朝 `+Y`、翼展沿 `X`、折脊龙骨朝 `-Z`。
- **部件与材质**：
  - `wing_left` / `wing_right`：对称三角机翼与微上反角（哑光洁白纸质 `roughness=0.88`）。
  - `winglet_left` / `winglet_right`：沿机翼外缘上折的独立稳定翼梢小翼（浅冷灰折纸阴影 `roughness=0.90`）。
  - `keel_left` / `keel_right` + `center_spine`：V 形内折龙骨与收口中脊（避免鼻尖突出方头与 `sheet` 自交）。
- **备注**：初版使用 `sheet()` 合并翼梢时在导出焊接检查中于 `z=0.145` 出现 `NM=4`，改用独立闭环 `loft` 棱柱后单部件与合并 `.glb` 均达到 `WT=ok NM=0 CW=ok`。

### 2. `wax_envelope` — 火漆黑信封
- **造型**：底面贴齐 `Z=0`，扁平倒角信封主体尺寸 `2.00 × 1.36 × 0.08 m`，通过四层轻微重叠的 `extrude2d` + `bevel` 折盖构建真实纸层台阶。
- **部件与材质**：
  - `body`、`side_flap_l`、`side_flap_r`、`bottom_flap`、`top_flap`：递进微差的哑光黑曜石卡纸色阶（`roughness=0.72–0.80`）。
  - `flap_trim`：顶盖边缘内衬香槟金细线包边（`metallic=0.78, roughness=0.34`）。
  - `wax_seal`：`revolve` 熔蜡底盘 + 10 颗随机微调半径的 `cyl` 倒角融边瓣 + `torus` 压印外环，深嵌进折盖以消除侧视悬空缝隙（暖金 `metallic=0.74, roughness=0.28`）。
  - `wax_emblem`：外环 `pipe` 与十字星条/菱形中心印章彼此相连，形成高对比亮金浮雕（`metallic=0.88, roughness=0.20`）。

### 3. `coin_pouch` — 束口绒布钱袋 + 3D 硬币
- **造型**：袋身采用 12 段正弦波褶皱截面（`pleat_ring`）配合 `loft` + 顶口 `cone` 凹切 + `smooth(angle=45)`，自然塑造饱满袋腹、收口束颈与荷叶褶边。
- **部件与材质**：
  - `pouch_body`：酒红绒布（`roughness=0.88`）。
  - `pouch_inner`：袋口深暗内衬阴影锥体（`roughness=0.96`）。
  - `drawstring` + `cord_tips`：双环 `torus` 束绳、绳结、两条 `tube` 垂绳及金属珠端头（古金编织绳与亮金珠饰）。
  - `coin_back_body` / `coin_back_emblem`、`coin_front_body` / `coin_front_emblem`：两枚 `revolve` 凹面起边硬币 + 方圆十字几何浮雕（全部以 `align_z0(0.0)` 落地，并与袋腹留出清晰间距避免穿模）。

### 4. `popup_book` — 等距折纸立体书房间
- **造型**：展开 90° 的 L 型精装立体书微缩房间，底封面平放于 `Z=0`，竖封面沿 `Y=+0.85` 立起，室内面向 `(+X, -Y, +Z)` 等距视角。
- **部件与材质**（共 35 个独立水密部件）：
  - **书本结构**：深石板蓝硬壳封面 `cover_bottom`/`cover_upright`、圆脊 `spine_bar` 与三道金色脊箍 `spine_bands`、双块奶油色页垛 `pages_bottom`/`pages_upright`、缩进脊槽内且不穿插家具的 4 页扇形折页 `fan_page_0..3`、前缘暗红丝带书签 `bookmark`。
  - **房间壳体**：`floor_slab`、鼠尾草绿编织地毯 `rug`、开窗背墙 `wall_back`、左侧墙 `wall_left`、木质踢脚线 `baseboard`。
  - **开窗与墙饰**：木质窗框与十字窗棂 `window_frame`、清晨微光玻璃 `window_glass`（`emissive`）、浮搁书架 `shelf` 与迷你书、简约挂画框 `wall_art_frame`/`wall_art_canvas`。
  - **极简家具**：床架/床垫/陶土色被褥/枕头、窗下书桌（含打开笔记本与暖光纸罩台灯）、座椅、床头柜与陶盆绿植。

## 复现与重新生成

```bash
SCULTA="npx -y sculta-3d" # 或本地安装的 sculta 二进制
for m in paper_plane wax_envelope coin_pouch popup_book; do
  $SCULTA eval --strict --scene \
    --out "$m.glb" \
    --render "$m.png" \
    --view quad --size 768 \
    "$m.sculta"
  $SCULTA inspect --json "$m.glb"
done
```

> 说明：Sculta 内部采用 **Z-up** 坐标系，导出 `.glb` 时默认遵循 glTF 标准转换。渲染或加载多部件场景时请保留全部 glTF 节点与材质。`sculta inspect` 会将多个独立水密壳体报告为多 `components`（属于有意分离的材质部件，未做布尔合并），单壳体与整包拓扑均为 `WT=ok NM=0 B=0 CW=ok`。
