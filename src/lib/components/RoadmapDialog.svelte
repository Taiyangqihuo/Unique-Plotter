<script lang="ts">
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import ChartLine from '@lucide/svelte/icons/chart-line';
  import Check from '@lucide/svelte/icons/check';
  import CircleDot from '@lucide/svelte/icons/circle-dot';
  import Database from '@lucide/svelte/icons/database';
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import FileText from '@lucide/svelte/icons/file-text';
  import Layers from '@lucide/svelte/icons/layers';
  import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Workflow from '@lucide/svelte/icons/workflow';
  import X from '@lucide/svelte/icons/x';

  let { open = $bindable(false) }: { open: boolean } = $props();

  const priorities = ['数据与曲线叠加', '组合图运算与公式', '最优油耗 / 效率曲线', '页面排版与报告模板'];

  const groups = [
    {
      code: '01',
      title: '数据工作台',
      subtitle: 'Data In',
      icon: Database,
      now: ['三列 X/Y/Z 散点导入（ASC / CSV / TXT）', '列映射、分隔符与预览', '原始数据浏览器：范围筛选、排序与分页', 'WOT A/V/E 参考标记识别', '图件标签关闭与图件缓存 / 内存释放', '工程 ZIP 保存与打开'],
      next: [
        '手工输入 / 粘贴曲线与点列，公式派生通道与属性',
        'Excel / MATLAB / netCDF / CAN / PAK / ATF 导入',
        '缺失值、类型、通道增删改与公式派生',
        '批量文件队列、模板识别与导入诊断',
      ],
    },
    {
      code: '02',
      title: '二维图表',
      subtitle: '2D Charts',
      icon: ChartLine,
      now: ['二维 XY 图：双 Y 轴、折线 / 散点、样条平滑', '辅助曲线视图（参考包络 / 截面）', '2D / 3D 图表一键切换'],
      next: [
        '任意多系列 / 外部叠加层、分侧 Y 轴与轴样式',
        '柱状、瀑布、极坐标与统计图',
        '误差棒、区域阴影与标记样式',
        '回归拟合与数据游标',
        '日期时间、对数、平方与反向坐标轴',
      ],
    },
    {
      code: '03',
      title: '等值线、叠加与曲面',
      subtitle: 'Contour · Overlay · 3D',
      icon: Layers,
      now: ['2D 等值线（最多 500 条）、硬边分色、标签与色条，支持线型与标签显隐 / 字号', '凸包矢量遮挡与 hover 过滤', '实测散点与 Z 极值叠加', '外部实际落点叠加：散点 / 气泡、图上文字标签与追加导入（按图件隔离）', '自定义曲线叠加：手动输入 / CSV 文件载入曲线与发动机等功率线', '叠加层侧栏直管：单条显隐 / 颜色 / 标签 / 删除与图例开关，随工程保存', '功率最优曲线：各功率最优工况点连线（z 最小 / 最大，支持 Z 值过滤与 CSV 导出）', '显示精度可控：180 / 360 / 600 / 原始网格切换，等距分级单 trace 加速', '3D 曲面 / Spikes / Bargraph，2D / 3D 均可贴合曲面叠加落点与曲线', '常数 / 曲线截面与两图数据运算'],
      next: [
        '落点按数值 / 类别映射颜色与气泡尺寸，叠加样式模板',
        '等值线标签自定义格式与位置控制（如百分比标签 / 位置偏移）',
        '自由 Hull / 岛屿边界与样条轮廓',
        'Gridding：平滑、缺失值处理与外推',
        '3D 投影、裁剪 / 置零 / 外推、曲面等值线与重采样',
      ],
    },
    {
      code: '04',
      title: '分析工具',
      subtitle: 'Analyze',
      icon: FlaskConical,
      now: ['阈值线、越限区间、覆盖率与最大超出量', 'XY 信号平滑：移动平均 / 中值 / Savitzky-Golay', '效率折算组合：传动比 × 机械效率 × 辅助效率图（发动机 × 电机 → 综合油耗）', '等值线 / 任意曲线截面提取', '两图差值、和、均值、比值等运算，以及 M1/M2 自定义公式运算（含坐标倍率映射）', '组合方案预置保存 / 套用 / 删除与上次参数记忆（本机持久化）', '参考包络（WOT）曲线提取', '最优曲线多约束求解：Z 值过滤 + 转速/扭矩区间、功率上限 2000 与采样密度可选', '任意曲线结果导出：单条 / 全部曲线一键另存 CSV（Excel 兼容且可回导）'],
      next: [
        '多目标加权最优曲线与批量方案对比',
        '统计摘要、分位数与批量工况对比',
        '曲线拟合、残差与误差带',
        '多阈值 / 分级限值事件汇总',
        '用户数据集函数与表达式解释器（先期不支持复杂脚本）',
      ],
    },
    {
      code: '05',
      title: '页面与标注',
      subtitle: 'Pages & Objects',
      icon: LayoutDashboard,
      now: ['单页交互式图表画布', '主题化工作流面板与图表样式参数'],
      next: [
        '多页工程文档（对标最多 255 页）',
        '页面内多图排版与物理尺寸 / 比例尺',
        '文本、公式、箭头、矩形、椭圆等绘图对象',
        '图片插入、对齐吸附、图层前后与编组',
        '文档模板、页眉页脚与打印版面',
      ],
    },
    {
      code: '06',
      title: '自动化与报告',
      subtitle: 'Automation & Reports',
      icon: Workflow,
      now: ['本地计算，数据不出本机', 'PNG / SVG 导出（原生另存对话框与自动扩展名）、A4 打印 / PDF', '工程保存 / 打开'],
      next: [
        '报告模板与批量自动 PDF',
        '批量文件处理、批量导出与结果汇总',
        '脚本 / 工作流编排、事件驱动分析',
        '自定义函数与可扩展界面命令',
        '导出 Word / PowerPoint 与更多位图格式',
      ],
    },
  ];
</script>

<svelte:window onkeydown={(event) => open && event.key === 'Escape' && (open = false)} />

{#if open}
  <div
    class="ui-dialog-backdrop"
    role="presentation"
    onclick={(event) => {
      if (event.currentTarget === event.target) open = false;
    }}
  >
    <div
      class="ui-dialog flex max-w-6xl flex-col"
      role="dialog"
      aria-modal="true"
      aria-labelledby="roadmap-title"
    >
      <header class="relative shrink-0 overflow-hidden border-b border-border px-5 py-5 sm:px-6">
        <div class="pointer-events-none absolute -right-16 -top-24 h-64 w-64 rounded-full bg-primary/12 blur-3xl"></div>
        <div class="pointer-events-none absolute -left-10 bottom-0 h-36 w-56 rounded-full bg-amber-400/10 blur-3xl"></div>
        <div class="relative flex items-start justify-between gap-4">
          <div class="flex items-start gap-3.5">
            <div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-2xl bg-gradient-to-br from-[#4f7cff] to-[#1d4ed8] text-white shadow-lg shadow-blue-950/20">
              <Sparkles size={19} strokeWidth={1.9} aria-hidden="true" />
            </div>
            <div>
              <p class="eyebrow">unique-plotter · Product Roadmap</p>
              <h2 id="roadmap-title" class="mt-0.5 text-xl font-semibold tracking-tight">功能蓝图</h2>
              <p class="mt-1 max-w-3xl text-xs leading-5 text-muted-foreground">
                以 UniPlot 官方功能域为能力对标——数据浏览器、多轴二维图、等值线与 3D 曲面、绘图对象、批处理与报告自动化——用现代工程工作台重新组织，面向通用工程数据而非单一场景。
              </p>
            </div>
          </div>
          <button class="btn-icon" onclick={() => (open = false)} aria-label="关闭功能蓝图">
            <X size={16} strokeWidth={1.9} aria-hidden="true" />
          </button>
        </div>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto">
        <section class="border-b border-border bg-muted/25 px-5 py-4 sm:px-6">
          <div class="flex flex-wrap items-center gap-2">
            <span class="chip-accent">
              <Sparkles size={11} strokeWidth={2} aria-hidden="true" />
              下一阶段重点
            </span>
            {#each priorities as item}
              <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-background px-2.5 py-1 text-[11px] font-medium text-foreground/85">
                <ArrowRight size={11} strokeWidth={2} class="text-primary" aria-hidden="true" />
                {item}
              </span>
            {/each}
            <span class="ml-auto hidden items-center gap-1.5 text-[10px] font-medium text-muted-foreground md:inline-flex">
              <FileText size={11} strokeWidth={1.8} aria-hidden="true" />
              Benchmark · UniPlot Feature Map
            </span>
          </div>
        </section>

        <div class="grid gap-3.5 p-5 sm:grid-cols-2 sm:px-6">
          {#each groups as group}
            {@const Icon = group.icon}
            <article class="flex flex-col rounded-xl border border-border bg-background p-4 transition-shadow hover:shadow-[0_14px_32px_-26px_rgba(15,23,42,0.45)]">
              <div class="flex items-start gap-3 border-b border-border pb-3">
                <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-muted text-foreground">
                  <Icon size={17} strokeWidth={1.8} aria-hidden="true" />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="flex items-center gap-2">
                    <span class="font-mono text-[10px] font-semibold tracking-[0.1em] text-muted-foreground">{group.code}</span>
                    <h3 class="text-sm font-semibold tracking-tight">{group.title}</h3>
                    <span class="chip ml-auto">{group.subtitle}</span>
                  </div>
                  <p class="mt-1 text-[11px] text-muted-foreground">当前已可用能力与后续规划</p>
                </div>
              </div>

              <div class="mt-3 grid flex-1 gap-3">
                <div>
                  <div class="mb-1.5 flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.12em] text-primary">
                    <Check size={12} strokeWidth={2.4} aria-hidden="true" />
                    已可用
                  </div>
                  <ul class="grid gap-1.5">
                    {#each group.now as item}
                      <li class="flex items-start gap-2 text-xs leading-5 text-foreground/85">
                        <span class="mt-[7px] h-1 w-1 shrink-0 rounded-full bg-primary"></span>
                        {item}
                      </li>
                    {/each}
                  </ul>
                </div>
                <div class="rounded-lg bg-muted/45 p-3">
                  <div class="mb-1.5 flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.12em] text-amber-700 dark:text-amber-300">
                    <CircleDot size={11} strokeWidth={2.2} aria-hidden="true" />
                    规划中
                  </div>
                  <ul class="grid gap-1.5">
                    {#each group.next as item}
                      <li class="flex items-start gap-2 text-xs leading-5 text-muted-foreground">
                        <span class="mt-[7px] h-1 w-1 shrink-0 rounded-full border border-muted-foreground/70"></span>
                        {item}
                      </li>
                    {/each}
                  </ul>
                </div>
              </div>
            </article>
          {/each}

          <article class="flex flex-col justify-between rounded-xl border border-dashed border-primary/35 bg-primary/[0.035] p-4 sm:col-span-2">
            <div class="flex items-start gap-3">
              <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary">
                <Layers size={17} strokeWidth={1.8} aria-hidden="true" />
              </div>
              <div>
                <h3 class="text-sm font-semibold tracking-tight">产品方向 · 现代工程数据工作台</h3>
                <p class="mt-1 max-w-4xl text-xs leading-5 text-muted-foreground">
                  不是照搬 UniPlot 的古典桌面界面，而是保留其“数据 → 图表 → 分析 → 页面 → 自动化”的完整专业链路：
                  用左侧导航组织产品域、用工作流面板承载参数、用大面积画布专注图表与交互，并让数据、工程文件与分析结果可追溯、可复用。
                </p>
              </div>
            </div>
            <div class="mt-3 flex flex-wrap gap-2 text-[11px] text-muted-foreground">
              <span class="chip"><Check size={11} strokeWidth={2.2} aria-hidden="true" /> 通用 X-Y-Z 数据</span>
              <span class="chip"><Check size={11} strokeWidth={2.2} aria-hidden="true" /> 本地计算</span>
              <span class="chip"><Check size={11} strokeWidth={2.2} aria-hidden="true" /> 精简工作流</span>
              <span class="chip"><Check size={11} strokeWidth={2.2} aria-hidden="true" /> 可测试、可回退</span>
            </div>
          </article>
        </div>
      </div>

      <footer class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t border-border bg-background px-5 py-3.5 sm:px-6">
        <p class="text-[11px] leading-5 text-muted-foreground">
          规划项为界面路线预览，尚未连接后端逻辑；当前版本不会触发未实现的计算。
        </p>
        <button class="btn-primary" onclick={() => (open = false)}>开始使用当前版本</button>
      </footer>
    </div>
  </div>
{/if}
