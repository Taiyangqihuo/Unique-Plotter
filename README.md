# Unique Plotter

面向通用工程 X-Y-Z 数据的本地桌面工作台。以 UniPlot 的专业能力域为对标，但采用独立界面与工作流，不是 UniPlot 的复制或官方实现。

## 功能

- CSV / ASC / TXT 三列散点与数值矩阵导入，支持列映射、预览、单位预设与 WOT 标记识别。
- 数据浏览器：原始点表、X/Y/Z 范围筛选、按列排序与分页。
- 基于 scirs2 `griddata` 的六种插值方法，可调网格密度；支持等距 / 非等距等值线、分色、标签与色条。
- Plotly 2D 等值线、3D 曲面 / Bargraph / Spikes、凸包遮挡、实测散点与 Z 极值标记。
- XY 双轴图、截面图、WOT 曲线、阈值越限分析与两图数据运算。
- XY 信号平滑：移动平均、中值滤波与 Savitzky-Golay（scirs2-signal），结果叠加显示。
- 工程保存 / 打开，PNG / SVG 导出；所有计算在本地完成。

## 技术栈

Tauri 2 · SvelteKit 2 / Svelte 5 · Plotly.js 4 · Rust 2024 + scirs2。

## 开发

```bash
npm install
npm run dev -- --host 127.0.0.1 --port 4173
npm run tauri dev
```

校验：

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
npm run test:e2e
```

构建：

```bash
npm run build
npm run tauri build
```

## 许可

MIT
