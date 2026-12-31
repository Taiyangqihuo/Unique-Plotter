<script lang="ts">
  import type { AutoMode, Connection, ContourLineDash, OverlayCurve } from '$lib/api/types';

  let {
    expression = $bindable('100,10,130'),
    autoMode = $bindable<AutoMode>('manual'),
    autoCount = $bindable(10),
    levels = [],
    labelDecimals = $bindable(1),
    labelExponential = $bindable(false),
    labelShadow = $bindable(false),
    lineColor = $bindable('#2b2b2b'),
    lineWidth = $bindable(1),
    lineSmoothing = $bindable(0),
    lineDash = $bindable<ContourLineDash>('solid'),
    showContourLabels = $bindable(true),
    contourLabelSize = $bindable(11),
    connection = $bindable<Connection>('polygon'),
    showScatter = $bindable(false),
    showExtremes = $bindable(false),
    hasScatterPoints = false,
    hasExtremePoints = false,
    showOverlay = $bindable(false),
    overlayMode = $bindable<'scatter' | 'bubble'>('scatter'),
    overlayLabels = $bindable(false),
    overlayLegend = $bindable(false),
    overlayCount = 0,
    overlayName = '',
    onOpenOverlay,
    onClearOverlay,
    showCurves = $bindable(false),
    curveCount = 0,
    curves = [],
    onOpenCurves,
    onToggleCurve,
    onToggleCurveLabels,
    onCurveColor,
    onRemoveCurve,
    busy = false,
  }: {
    expression: string;
    autoMode: AutoMode;
    autoCount: number;
    levels: number[];
    labelDecimals: number;
    labelExponential: boolean;
    labelShadow: boolean;
    lineColor: string;
    lineWidth: number;
    lineSmoothing: number;
    lineDash?: ContourLineDash;
    showContourLabels?: boolean;
    contourLabelSize?: number;
    connection: Connection;
    showScatter?: boolean;
    showExtremes?: boolean;
    hasScatterPoints?: boolean;
    hasExtremePoints?: boolean;
    showOverlay?: boolean;
    overlayMode?: 'scatter' | 'bubble';
    overlayLabels?: boolean;
    overlayLegend?: boolean;
    overlayCount?: number;
    overlayName?: string;
    onOpenOverlay?: () => void;
    onClearOverlay?: () => void;
    showCurves?: boolean;
    curveCount?: number;
    curves?: OverlayCurve[];
    onOpenCurves?: () => void;
    onToggleCurve?: (id: string) => void;
    onToggleCurveLabels?: (id: string) => void;
    onCurveColor?: (id: string, color: string) => void;
    onRemoveCurve?: (id: string) => void;
    busy: boolean;
  } = $props();

  let selected = $state(-1);
  let draft = $state('');
  const maxLevels = 500;

  const autoModes: Array<{ value: AutoMode; label: string }> = [
    { value: 'manual', label: '手动输入' },
    { value: 'standard', label: 'Standard（等距均布）' },
    { value: 'steps125', label: 'Steps 1,2,5' },
    { value: 'linear', label: 'Linear' },
  ];

  function joinLevels(values: number[]) {
    return values
      .slice()
      .sort((a, b) => a - b)
      .map((v) => Number(v.toFixed(10)).toString())
      .join(',');
  }

  function commitLevels(values: number[]) {
    expression = joinLevels(values);
    autoMode = 'manual';
    draft = '';
  }

  let draftValue = $derived.by(() => {
    const text = draft.trim();
    if (!text) return null;
    const value = Number(text);
    return Number.isFinite(value) ? value : null;
  });

  function insert() {
    const value = draftValue;
    if (value === null || levels.length >= maxLevels) return;
    commitLevels([...levels, value]);
    selected = -1;
  }

  function change() {
    const value = draftValue;
    if (value === null || selected < 0 || selected >= levels.length) return;
    const next = [...levels];
    next[selected] = value;
    commitLevels(next);
  }

  function remove() {
    if (selected < 0 || selected >= levels.length) return;
    commitLevels(levels.filter((_, i) => i !== selected));
    selected = -1;
  }
</script>

<section class="space-y-5">
  <header class="panel-heading">
    <div>
      <p class="eyebrow">Levels · 等值线</p>
      <h2 class="panel-title mt-1">等值线与标签</h2>
      <p class="panel-desc">支持 `100,10,130` 与任意逗号分隔数值；最多 {maxLevels} 条。</p>
    </div>
    <span class="chip">{levels.length} 条</span>
  </header>

  <div class="rounded-xl border border-border bg-muted/25 p-3.5">
    <div class="mb-2 flex items-center justify-between">
      <span class="text-xs font-semibold text-foreground">Map 叠加层</span>
      <span class="text-[10px] text-muted-foreground">Plotly scatter overlay</span>
    </div>
    <div class="grid gap-2 text-xs">
      <label class="flex items-center gap-2.5" class:opacity-55={!hasScatterPoints}>
        <input type="checkbox" bind:checked={showScatter} disabled={!hasScatterPoints} />
        显示实测散点（数据集原始点）
      </label>
      <label class="flex items-center gap-2.5" class:opacity-55={!hasExtremePoints}>
        <input type="checkbox" bind:checked={showExtremes} disabled={!hasExtremePoints} />
        标记 Z 极值点（min / max）
      </label>
    </div>
    {#if !hasScatterPoints}
      <p class="mt-2 text-[10px] leading-4 text-muted-foreground">派生图不显示数据集原始散点；仍可使用 Z 极值点、实际落点与自定义曲线叠加。</p>
    {/if}

    <div class="mt-3 border-t border-border pt-3">
      <div class="mb-2 flex items-center justify-between">
        <span class="text-xs font-semibold text-foreground">实际落点叠加</span>
        <span class="text-[10px] text-muted-foreground">{overlayCount > 0 ? `${overlayCount} 点` : '外部数据'}</span>
      </div>
      <label class="flex items-center gap-2.5 text-xs">
        <input type="checkbox" bind:checked={showOverlay} disabled={overlayCount === 0} />
        显示实际落点（散点 / 气泡）
      </label>
      <div class="mt-2 grid grid-cols-[minmax(0,1fr)_auto] gap-2">
        <select
          id="overlay-mode"
          class="field-input h-8 px-2.5 text-[11px]"
          bind:value={overlayMode}
          disabled={overlayCount === 0}
          aria-label="实际落点显示方式"
        >
          <option value="scatter">散点图</option>
          <option value="bubble">气泡图（按 size 缩放）</option>
        </select>
        <button
          class="btn-secondary h-8 px-2.5 py-1 text-[11px]"
          onclick={() => onOpenOverlay?.()}
        >
          {overlayCount > 0 ? '编辑落点' : '导入落点'}
        </button>
      </div>
      <label class="mt-2 flex items-center gap-2 text-[11px]" class:opacity-50={overlayCount === 0}>
        <input type="checkbox" bind:checked={overlayLabels} disabled={overlayCount === 0} />
        在图上显示落点文字标签
      </label>
      {#if overlayCount > 0}
        <div class="mt-1.5 flex items-center justify-between gap-2 text-[10px] text-muted-foreground">
          <span class="truncate" title={overlayName}>{overlayName || '已载入落点'}</span>
          <button
            class="shrink-0 text-muted-foreground hover:text-destructive"
            aria-label="清除当前图件落点"
            onclick={() => onClearOverlay?.()}
          >清除</button>
        </div>
      {/if}
    </div>

    <div class="mt-3 border-t border-border pt-3">
      <div class="mb-2 flex items-center justify-between">
        <span class="text-xs font-semibold text-foreground">自定义曲线叠加</span>
        <span class="text-[10px] text-muted-foreground">{curveCount > 0 ? `${curveCount} 条` : '手输 / 等功率线'}</span>
      </div>
      <label class="flex items-center gap-2.5 text-xs">
        <input type="checkbox" bind:checked={showCurves} disabled={curveCount === 0} />
        显示自定义曲线叠加
      </label>
      <div class="mt-2 flex items-center justify-between gap-2">
        <span class="truncate text-[10px] text-muted-foreground">
          {curveCount > 0 ? '侧栏可直接改色 / 显隐 / 删' : '尚未添加曲线'}
        </span>
        <button
          class="btn-secondary h-8 shrink-0 px-2.5 py-1 text-[11px]"
          onclick={() => onOpenCurves?.()}
        >曲线叠加…</button>
      </div>
      {#if curves.length > 0}
        <ul class="mt-2 max-h-44 space-y-1 overflow-y-auto rounded-lg border border-border bg-background p-1.5">
          {#each curves as curve (curve.id)}
            <li class="flex items-center gap-1.5 rounded px-1 py-1 text-[11px] hover:bg-muted/60">
              <input
                type="checkbox"
                checked={curve.visible !== false}
                aria-label={`显示叠加曲线 ${curve.name}`}
                title="显示 / 隐藏此条曲线"
                onchange={() => onToggleCurve?.(curve.id)}
              />
              <input
                type="color"
                class="h-5 w-5 shrink-0 cursor-pointer rounded border border-border bg-transparent p-0"
                value={curve.color}
                aria-label={`设置曲线颜色 ${curve.name}`}
                title="修改曲线颜色"
                oninput={(event) => onCurveColor?.(curve.id, event.currentTarget.value)}
              />
              <span class="min-w-0 flex-1 truncate text-foreground/85" title={curve.name}>
                {curve.name}
              </span>
              <button
                class="rounded border px-1.5 py-0.5 text-[10px] {curve.showLabels
                  ? 'border-primary/40 bg-primary/10 text-primary'
                  : 'border-border text-muted-foreground hover:text-foreground'}"
                aria-label={`切换曲线标签 ${curve.name}`}
                aria-pressed={Boolean(curve.showLabels)}
                title="在图上显示 / 隐藏该曲线点的 label"
                onclick={() => onToggleCurveLabels?.(curve.id)}
              >标</button>
              <button
                class="rounded border border-border px-1.5 py-0.5 text-[10px] text-muted-foreground hover:border-destructive/40 hover:text-destructive"
                aria-label={`移除叠加曲线 ${curve.name}`}
                title="移除该曲线"
                onclick={() => onRemoveCurve?.(curve.id)}
              >×</button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <label class="mt-3 flex items-center gap-2 border-t border-border pt-3 text-[11px] text-muted-foreground">
      <input type="checkbox" bind:checked={overlayLegend} />
      在图例中显示叠加层（落点 / 曲线）
    </label>
    <p class="mt-2 text-[10px] leading-4 text-muted-foreground">落点与曲线配置跟随当前图件，并随工程保存。</p>
  </div>

  <div>
    <label class="field-label" for="level-expression">等值线数值</label>
    <input
      id="level-expression"
      class="field-input font-mono"
      bind:value={expression}
      oninput={() => (autoMode = 'manual')}
    />
    <p class="mt-1 text-[10px] leading-4 text-muted-foreground">
      可直接编辑数值，或使用下方 Insert / Change / Delete；手动编辑会自动切换到“手动输入”模式。
    </p>
  </div>

  <div class="grid grid-cols-2 gap-3">
    <div>
      <label class="field-label" for="auto-mode">Autoscale</label>
      <select id="auto-mode" class="field-input px-2.5" bind:value={autoMode}>
        {#each autoModes as item}
          <option value={item.value}>{item.label}</option>
        {/each}
      </select>
    </div>
    <div>
      <label class="field-label" for="auto-count">分级数量</label>
      <input id="auto-count" type="number" min="1" max={maxLevels} class="field-input font-mono" bind:value={autoCount} disabled={autoMode === 'manual'} />
    </div>
  </div>

  <div class="overflow-hidden rounded-xl border border-border">
    <div class="flex items-center justify-between border-b border-border bg-muted/35 px-3 py-2.5">
      <span class="text-xs font-semibold">当前等值线</span>
      <span class="flex items-center gap-1.5 text-[10px] text-muted-foreground">
        <span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
        {busy ? '重绘中…' : '已同步'}
      </span>
    </div>
    <div class="max-h-44 overflow-y-auto p-1.5">
      {#each levels as level, i}
        <button
          class="flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-xs hover:bg-muted/70 {selected === i
            ? 'bg-primary/10 text-primary'
            : ''}"
          onclick={() => {
            selected = i;
            draft = level.toString();
          }}
        >
          <span class="flex items-center gap-2">
            <span class="w-4 text-right font-mono text-[10px] opacity-50">{i + 1}</span>
            <span class="font-mono font-medium">{level.toFixed(labelDecimals)}</span>
          </span>
          <span class="font-mono text-[10px] opacity-45">{level.toFixed(labelDecimals)}</span>
        </button>
      {:else}
        <p class="px-2 py-4 text-center text-xs text-muted-foreground">暂无等值线</p>
      {/each}
    </div>
  </div>

  <div class="grid grid-cols-[minmax(0,1fr)_auto_auto_auto] gap-1.5">
    <input class="rounded-lg border border-input bg-background px-2.5 py-1.5 text-xs" placeholder="新数值 / 选中值" aria-label="等值线草稿数值" bind:value={draft} />
    <button class="rounded-lg border border-border px-2 py-1.5 text-xs hover:bg-muted disabled:opacity-40" disabled={draftValue === null || levels.length >= maxLevels} onclick={insert}>Insert</button>
    <button class="rounded-lg border border-border px-2 py-1.5 text-xs hover:bg-muted disabled:opacity-40" disabled={draftValue === null || selected < 0} onclick={change}>Change</button>
    <button class="rounded-lg border border-border px-2 py-1.5 text-xs hover:bg-muted disabled:opacity-40" disabled={selected < 0} onclick={remove}>Delete</button>
  </div>
  {#if levels.length >= maxLevels}
    <p class="text-sm text-amber-700 dark:text-amber-300">已达到 {maxLevels} 条上限，无法继续 Insert。</p>
  {/if}

  <details class="rounded-xl border border-border bg-muted/20 p-3.5" open>
    <summary class="cursor-pointer text-xs font-semibold">标签与线条外观</summary>
    <div class="mt-3 grid gap-3">
      <label class="flex items-center justify-between text-sm">
        <span>小数位</span>
        <input type="number" min="0" max="6" class="w-20 rounded-md border border-input bg-background px-2 py-1" bind:value={labelDecimals} />
      </label>
      <label class="flex items-center gap-2 text-sm"><input type="checkbox" bind:checked={labelExponential} />指数格式</label>
      <label class="flex items-center gap-2 text-sm"><input type="checkbox" bind:checked={labelShadow} />带框标签（Plotly shadow 近似）</label>
      <label class="flex items-center justify-between text-sm">
        <span>线色</span>
        <input type="color" class="h-8 w-14 rounded border border-input bg-background" bind:value={lineColor} />
      </label>
      <label class="flex items-center justify-between text-sm">
        <span>线宽</span>
        <input type="number" min="0" max="5" step="0.5" class="w-20 rounded-md border border-input bg-background px-2 py-1" bind:value={lineWidth} />
      </label>
      <label class="flex items-center justify-between text-sm">
        <span>线型</span>
        <select id="contour-line-dash" class="rounded-md border border-input bg-background px-2 py-1" bind:value={lineDash}>
          <option value="solid">实线</option>
          <option value="dash">虚线</option>
          <option value="dot">点线</option>
          <option value="dashdot">点划线</option>
          <option value="longdash">长虚线</option>
        </select>
      </label>
      <label class="flex items-center gap-2 text-sm">
        <input id="contour-show-labels" type="checkbox" bind:checked={showContourLabels} />
        显示等值线标签
      </label>
      <label class="flex items-center justify-between text-sm">
        <span>标签字号</span>
        <input id="contour-label-size" type="number" min="6" max="24" step="1" class="w-20 rounded-md border border-input bg-background px-2 py-1" bind:value={contourLabelSize} />
      </label>
      <label class="block text-sm">
        <span class="flex justify-between"><span>平滑</span><span>{lineSmoothing.toFixed(1)}</span></span>
        <input type="range" min="0" max="1.3" step="0.1" class="w-full" bind:value={lineSmoothing} />
      </label>
      <label class="flex items-center justify-between text-sm">
        <span>连线方式</span>
        <select class="rounded-md border border-input bg-background px-2 py-1" bind:value={connection}>
          <option value="polygon">Polygon</option>
          <option value="spline">Spline</option>
        </select>
      </label>
    </div>
  </details>
</section>
