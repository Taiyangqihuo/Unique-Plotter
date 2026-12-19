# 技术决策记录

## Plotly 非等距 band 填色使用 `operation: ']['`

验证日期：2026-12-13  
验证页面：`src/routes/spike/plotly-contour/+page.svelte`  
截图目录：`docs/spikes/plotly-contour/`

官方 reference 对 `contours.operation` 的说明是：

- `[]` / `()` / `[)` / `(]` 保留 `value[0]` 到 `value[1]` 之间的区域；
- `][` / `)(` / `](` / `)[` 保留区间之外的区域；
- `contours.type: 'constraint'` 会把“无效区域”着色。

按该语义推测，`[]` 会阴影化区间外部，不适合逐 band 叠加；`][` 会阴影化区间内部，正好可作为单色 band。实测确认：

- `band-inside.png`（`operation: '[]'`）：最后一个 trace 的区间外区域覆盖了整张图，颜色由最高 band 主导，无法形成分带。
- `band-outside.png`（`operation: ']['`）：每条 trace 只给自己的 `[lo, hi]` 区间上色，叠加后得到连续、正确的分段填色。

**结论**：非等距 levels 的 band 填色使用 `operation: ']['`、`value: [lo, hi]`、`coloring: 'fill'`，并为每个 band 显式设置 `fillcolor`。`colorscale` 不能替代 `fillcolor`；它只负责该 trace 的颜色条。任务书 6.B1 中写的 `operation: '[]'` 不成立，以本决策为准。

其他验证结果：

- 等距 levels：`contours.type: 'levels'`，`start/end/size`，`coloring: 'fill'`，`showlabels: true`，硬边 colorscale 正常产生分段色块和 colorbar。见 `levels.png`。
- 非等距等值线：每个值一条 `contours.type: 'constraint'`、`operation: '='`、`coloring: 'lines'`、`showlabels: true` 的 trace 可正确产生非等距线和标签。见 `constraint-lines.png`。
- 标签外观由 `labelfont.shadow: 'auto'` 可近似“带框标签”；位置完全由 Plotly 决定。
- `constraint` 线的 `line.color` 在 `coloring: 'lines'` 时按官方文档不生效，线色应通过 `contours` 对应 trace 的 `line` 之外的 Plotly 支持属性处理；本项目保持默认深色线并在界面说明外观以绘图引擎为准。
- 实测发现 `contours.type: 'constraint'` + `coloring: 'fill'` 的 trace 即使设置 `showscale: true` 也不会渲染 colorbar。非等距路径因此增加一条不可见的 `scatter` carrier trace（`x/y: [null]`、`marker.size: 0`）只承载硬边 colorscale 与 colorbar；contour trace 数量仍严格等于 band 数 + level 数。见 `docs/spikes/phase2/map-nonequidistant.png`。
