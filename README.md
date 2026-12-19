# Unique Plotter

面向通用工程 X-Y-Z 数据的本地桌面工作台：用 Rust + scirs2 完成插值与分析，用 Plotly 完成二维/三维可视化，通过 Tauri 2 打包为桌面应用。项目以 UniPlot 的专业能力域为对标，但采用独立的现代化工作流与界面，并非 UniPlot 的复制或官方实现。

![主界面](docs/spikes/phase5/main-ui.png)

## 当前能力（v0.1.0）

### 数据导入
- CSV / ASC / TXT 三列散点导入，支持列映射、分隔符识别与预览表。
- 数值矩阵导入，可作为原始网格直接使用（`matrix_grid`）。
- 自定义维度名称、单位与常用工程预设（发动机、电机效率、热焓、湿度、压缩机、泵/风机等）。
- 识别 WOT A/V/E 参考标记，生成参考包络曲线。
- 工程 ZIP 保存与打开，保留多视图状态与缓存数据。

### 网格与插值
- 基于 `scirs2-interpolate::griddata` 的可选插值方法：Linear、Nearest、Cubic、Rbf、RbfCubic、RbfThinPlate。
- 可调网格密度，原图与派生图共享缓存网格，切换标签不重复计算。
- 等距 / 非等距等值线级别，硬边分色、标签、阴影与色条。

### 图表与叠加
- Plotly 2D 等值线、3D 曲面、Spikes、Bargraph 与一键 2D/3D 切换。
- 凸包边界与数据范围外的背景遮挡，抑制无效区域 hover。
- 实测散点、Z 最小值/最大值星标叠加层；支持 2D 与 3D 视图。
- XY 工作区：双 Y 轴、折线/散点、样条平滑与阈值越限区间。
- 截面图和 WOT 参考曲线子图。

![散点与极值叠加](tests/baseline/e2e-map-overlay.png)

### 分析运算
- 两图差值、和、均值、比值等数据运算，保留交集网格与 hull。
- 常数截面与任意曲线截面。
- 阈值线、越限区间、覆盖率与最大超出量分析。
- 等值线颜色映射编辑与本地色表保存。

### 导出与运行
- PNG / SVG 导出，A4 打印 / PDF 由浏览器打印链路支持。
- 所有计算在本地完成，数据不上传服务器。

## 技术栈

| 层 | 技术 |
| --- | --- |
| 桌面壳 | Tauri 2 |
| 前端 | SvelteKit 2、Svelte 5、Tailwind CSS 4、shadcn-svelte |
| 图表 | Plotly.js 4（dist-min） |
| 后端 | Rust 2024、scirs2-core / scirs2-interpolate / scirs2-spatial |
| 测试 | cargo test、Playwright |

核心目录：

- `src/routes/+page.svelte`：主工作台入口。
- `src/lib/components/`：导入、插值、等值线、颜色、XY、截面、导出等面板与图表组件。
- `src-tauri/src/analysis/`：插值、等值线、hull、截面、限值与图运算。
- `src-tauri/src/io/`：文件导入、工程读写与导出。
- `tests/e2e/`：端到端测试；`tests/baseline/`：截图基线。
- `fixtures/`：本地示例与测试数据目录，已加入忽略规则，不包含在仓库中。

## 开发环境

需要 Node.js 20.19+ 或 22.12+、Rust 稳定版，以及 [Tauri 2 系统依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
npm install
```

前端开发服务器：

```bash
npm run dev -- --host 127.0.0.1 --port 4173
```

启动 Tauri 桌面调试（会自行运行前端 dev server）：

```bash
npm run tauri dev
```

## 校验

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
npm run test:e2e
```

E2E 默认使用 Microsoft Edge 通道和 `http://127.0.0.1:4173`；首次运行可能需要 `npx playwright install msedge`。如本机已有 dev server，Playwright 会复用它，否则会先执行 `npm run build` 并启动 preview。

`fixtures/` 不随仓库分发；依赖其中数据的 Rust 测试需要在本地自行准备同名文件后才能运行。

当前基线：Rust 50 项测试通过，Playwright 9 项测试通过，Svelte 类型检查 0 错误 0 警告。

## 构建

```bash
npm run build
npm run tauri build
```

桌面安装包输出到 `src-tauri/target/release/bundle/`。

## 后续规划

应用内“功能蓝图”列出了阶段性规划：通用数据浏览器与公式、更多导入格式、FFT 与信号滤波、等值线面积与多数据集叠加、多页工程与报告模板、批量处理与脚本工作流等。规划项仅作界面预览，当前版本不会调用未实现的后端能力。

## 许可

MIT
