<script lang="ts">
  import { tick } from 'svelte';
  import { analyzeLimit, smoothSeries } from '$lib/api';
  import { errorMessage } from '$lib/errors';
  import type {
    LimitDirection,
    LimitReport,
    Series,
    SmoothMethod,
    XyzDataset,
    XySeriesSpec,
  } from '$lib/api/types';
  import ChartLine from '@lucide/svelte/icons/chart-line';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import CircleDot from '@lucide/svelte/icons/circle-dot';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Target from '@lucide/svelte/icons/target';
  import XYChart from '$lib/components/XYChart.svelte';

  let {
    dataset = null,
    wot = null,
    sectionSeries = [],
    onOpenRoadmap,
    active = true,
  }: {
    dataset?: XyzDataset | null;
    wot?: Series | null;
    sectionSeries?: Series[];
    onOpenRoadmap?: () => void;
    active?: boolean;
  } = $props();

  type Choice = {
    key: string;
    label: string;
    shortName: string;
    x: number[];
    y: number[];
    xName: string;
    xUnit: string;
    yName: string;
    yUnit: string;
    source: 'raw' | 'wot' | 'section';
  };

  function sortedPairs(rows: Array<[number, number]>) {
    const clean = rows
      .filter(([x, y]) => Number.isFinite(x) && Number.isFinite(y))
      .sort((a, b) => a[0] - b[0]);
    return { x: clean.map((p) => p[0]), y: clean.map((p) => p[1]) };
  }

  function fmt(value: number, digits = 2) {
    if (!Number.isFinite(value)) return '—';
    return value.toLocaleString('en-US', { maximumFractionDigits: digits });
  }

  function inputNumber(value: number) {
    return Number(value.toFixed(4)).toString();
  }

  function unitLabel(name: string, unit: string) {
    return unit.trim() ? `${name} [${unit}]` : name;
  }

  const smoothMethods: Array<{ value: SmoothMethod; label: string; hint: string }> = [
    { value: 'savitzkyGolay', label: 'Savitzky-Golay', hint: '多项式拟合平滑，保留趋势与峰形' },
    { value: 'movingAverage', label: '移动平均', hint: '窗口内算术平均，抑制高频波动' },
    { value: 'median', label: '中值滤波', hint: '窗口内中位数，抑制脉冲异常点' },
  ];

  function smoothMethodLabel(method: SmoothMethod) {
    return smoothMethods.find((item) => item.value === method)?.label ?? method;
  }

  let choices = $derived.by<Choice[]>(() => {
    const list: Choice[] = [];
    const ds = dataset;
    if (ds && ds.points.length > 1) {
      const xz = sortedPairs(ds.points.map((p) => [p.x, p.z]));
      if (xz.x.length > 1) {
        list.push({
          key: 'raw:xz',
          label: 'X → Z 原始通道',
          shortName: 'X → Z',
          ...xz,
          xName: ds.xName,
          xUnit: ds.xUnit,
          yName: ds.zName,
          yUnit: ds.zUnit,
          source: 'raw',
        });
      }
      const xy = sortedPairs(ds.points.map((p) => [p.x, p.y]));
      if (xy.x.length > 1) {
        list.push({
          key: 'raw:xy',
          label: 'X → Y 原始通道',
          shortName: 'X → Y',
          ...xy,
          xName: ds.xName,
          xUnit: ds.xUnit,
          yName: ds.yName,
          yUnit: ds.yUnit,
          source: 'raw',
        });
      }
      const yz = sortedPairs(ds.points.map((p) => [p.y, p.z]));
      if (yz.x.length > 1) {
        list.push({
          key: 'raw:yz',
          label: 'Y → Z 原始通道',
          shortName: 'Y → Z',
          ...yz,
          xName: ds.yName,
          xUnit: ds.yUnit,
          yName: ds.zName,
          yUnit: ds.zUnit,
          source: 'raw',
        });
      }
    }
    if (wot && wot.x.length > 1) {
      const pairs = sortedPairs(wot.x.map((x, i) => [x, wot.y[i]]));
      if (pairs.x.length > 1) {
        list.push({
          key: 'wot',
          label: '参考包络曲线（WOT）',
          shortName: '参考包络',
          ...pairs,
          xName: ds?.xName ?? 'X',
          xUnit: ds?.xUnit ?? '',
          yName: ds?.yName ?? 'Y',
          yUnit: ds?.yUnit ?? '',
          source: 'wot',
        });
      }
    }
    sectionSeries.forEach((s, i) => {
      const pairs = sortedPairs(s.x.map((x, j) => [x, s.y[j]]));
      if (pairs.x.length > 1) {
        list.push({
          key: `section:${i}`,
          label: s.name || `截面 ${i + 1}`,
          shortName: s.name || `截面 ${i + 1}`,
          ...pairs,
          xName: '截面坐标',
          xUnit: '',
          yName: ds?.zName ?? 'Z',
          yUnit: ds?.zUnit ?? '',
          source: 'section',
        });
      }
    });
    return list;
  });

  let primaryKey = $state('');
  let secondaryKey = $state('');
  let secondaryTouched = $state(false);

  $effect(() => {
    const list = choices;
    const keys = new Set(list.map((c) => c.key));
    if (!primaryKey || !keys.has(primaryKey)) {
      primaryKey = list.find((c) => c.key === 'raw:xz')?.key ?? list[0]?.key ?? '';
    }
    if (!secondaryTouched) {
      const preferred =
        primaryKey !== 'wot' && keys.has('wot')
          ? 'wot'
          : (list.find((c) => c.key !== primaryKey)?.key ?? '');
      secondaryKey = preferred;
    } else if (secondaryKey === primaryKey || (secondaryKey && !keys.has(secondaryKey))) {
      secondaryKey = '';
    }
  });

  let primary = $derived(
    choices.find((c) => c.key === primaryKey) ??
      choices.find((c) => c.key === 'raw:xz') ??
      choices[0] ??
      null,
  );
  let secondary = $derived.by(() => {
    if (secondaryTouched) {
      if (!secondaryKey) return null;
      return choices.find((c) => c.key === secondaryKey) ?? null;
    }
    if (!primary) return null;
    const preferred =
      primary.key !== 'wot' && choices.some((c) => c.key === 'wot')
        ? choices.find((c) => c.key === 'wot')
        : choices.find((c) => c.key !== primary.key);
    return preferred ?? null;
  });

  let chartSeries = $derived.by<XySeriesSpec[]>(() => {
    const list: XySeriesSpec[] = [];
    if (primary) {
      list.push({
        key: primary.key,
        name: primary.label,
        x: primary.x,
        y: primary.y,
        axis: 'y',
        color: '#2455d6',
      });
    }
    if (secondary) {
      list.push({
        key: secondary.key,
        name: secondary.label,
        x: secondary.x,
        y: secondary.y,
        axis: 'y2',
        color: '#e8612c',
      });
    }
    return list;
  });

  let xAxisTitle = $derived(
    primary
      ? unitLabel(primary.xName, primary.xUnit)
      : 'X',
  );
  let primaryAxisTitle = $derived(
    primary ? unitLabel(primary.yName, primary.yUnit) : 'Y',
  );
  let secondaryAxisTitle = $derived(
    secondary ? unitLabel(secondary.yName, secondary.yUnit) : '',
  );

  let chartMode = $state<'lines' | 'markers' | 'lines+markers'>('lines+markers');
  let lineWidth = $state(2);
  let smoothing = $state(0.35);
  let smoothMethod = $state<SmoothMethod>('savitzkyGolay');
  let smoothWindow = $state(5);
  let smoothPolyorder = $state(2);
  let smoothed = $state<Series | null>(null);
  let smoothedKey = $state('');
  let smoothedSignature = $state('');
  let smoothBusy = $state(false);
  let smoothError = $state('');

  let activeSmoothed = $derived(
    smoothed && primary && smoothedKey === primary.key ? smoothed : null,
  );

  let displaySeries = $derived.by<XySeriesSpec[]>(() => {
    const list = [...chartSeries];
    if (activeSmoothed && primary) {
      list.push({
        key: 'smooth',
        name: `${primary.label} · ${smoothMethodLabel(smoothMethod)}`,
        x: activeSmoothed.x,
        y: activeSmoothed.y,
        axis: 'y',
        color: '#0f9f8f',
        dash: 'dash',
      });
    }
    return list;
  });

  let thresholdInput = $state('');
  let direction = $state<LimitDirection>('above');
  let showThreshold = $state(true);
  let report = $state<LimitReport | null>(null);
  let reportEl = $state<HTMLDivElement | null>(null);
  let analyzedKey = $state('');
  let limitBusy = $state(false);
  let limitError = $state('');

  $effect(() => {
    const current = primary;
    smoothed = null;
    smoothedKey = '';
    smoothedSignature = '';
    smoothError = '';
    if (!current) {
      thresholdInput = '';
      report = null;
      analyzedKey = '';
      limitError = '';
      return;
    }
    let lo = Number.POSITIVE_INFINITY;
    let hi = Number.NEGATIVE_INFINITY;
    for (const y of current.y) {
      if (!Number.isFinite(y)) continue;
      lo = Math.min(lo, y);
      hi = Math.max(hi, y);
    }
    if (!Number.isFinite(lo) || !Number.isFinite(hi)) {
      thresholdInput = '';
      report = null;
      return;
    }
    const suggested = lo + (hi - lo) * 0.75;
    thresholdInput = inputNumber(suggested);
    report = null;
    analyzedKey = '';
    limitError = '';
  });

  let thresholdValue = $derived.by(() => {
    if (!thresholdInput.trim()) return null;
    const n = Number(thresholdInput);
    return Number.isFinite(n) ? n : null;
  });

  let chartThreshold = $derived(
    showThreshold && thresholdValue !== null
      ? { value: thresholdValue, direction }
      : null,
  );

  function selectPrimary(event: Event) {
    primaryKey = (event.currentTarget as HTMLSelectElement).value;
  }

  function selectSecondary(event: Event) {
    secondaryTouched = true;
    secondaryKey = (event.currentTarget as HTMLSelectElement).value;
  }

  function setThreshold(event: Event) {
    thresholdInput = (event.currentTarget as HTMLInputElement).value;
    report = null;
    limitError = '';
  }

  function setDirection(event: Event) {
    direction = (event.currentTarget as HTMLSelectElement).value as LimitDirection;
    report = null;
  }

  async function runLimitAnalysis() {
    if (!primary || limitBusy) return;
    const value = thresholdValue;
    if (value === null) {
      limitError = '请输入有限数值阈值';
      return;
    }
    const key = primary.key;
    limitBusy = true;
    limitError = '';
    try {
      const series: Series = {
        name: primary.label,
        x: primary.x,
        y: primary.y,
        labels: primary.x.map(() => null),
      };
      const result = await analyzeLimit(series, value, direction);
      if (primaryKey !== key) return;
      report = result;
      analyzedKey = key;
      await tick();
      reportEl?.scrollIntoView({ block: 'nearest' });
    } catch (err) {
      if (primaryKey !== key) return;
      report = null;
      limitError = errorMessage(err);
    } finally {
      limitBusy = false;
    }
  }

  function clearSmooth() {
    smoothed = null;
    smoothedKey = '';
    smoothedSignature = '';
    smoothError = '';
  }

  async function runSmooth() {
    if (!primary || smoothBusy) return;
    const window = Number(smoothWindow);
    const polyorder = Number(smoothPolyorder);
    if (!Number.isFinite(window) || Math.round(window) !== window) {
      smoothError = '平滑窗口必须为整数';
      return;
    }
    if (smoothMethod === 'savitzkyGolay' && (!Number.isFinite(polyorder) || Math.round(polyorder) !== polyorder || polyorder < 0)) {
      smoothError = '多项式阶数必须为非负整数';
      return;
    }
    const key = primary.key;
    smoothBusy = true;
    smoothError = '';
    try {
      const series: Series = {
        name: primary.label,
        x: primary.x,
        y: primary.y,
        labels: primary.x.map(() => null),
      };
      const result = await smoothSeries(
        series,
        smoothMethod,
        window,
        smoothMethod === 'savitzkyGolay' ? polyorder : 0,
      );
      if (primaryKey !== key) return;
      smoothed = result;
      smoothedKey = key;
      smoothedSignature =
        smoothMethod === 'savitzkyGolay'
          ? `${smoothMethodLabel(smoothMethod)} · 窗口 ${window} · 阶数 ${polyorder}`
          : `${smoothMethodLabel(smoothMethod)} · 窗口 ${window}`;
      smoothError = '';
    } catch (err) {
      if (primaryKey !== key) return;
      clearSmooth();
      smoothError = errorMessage(err);
    } finally {
      smoothBusy = false;
    }
  }

  let staleReport = $derived(report !== null && analyzedKey !== (primary?.key ?? ''));
</script>

<aside class="ui-card order-2 flex min-h-0 flex-col overflow-hidden xl:order-1" style="height: calc(100vh - 140px); min-height: 660px;">
  <div class="shrink-0 border-b border-border px-4 py-4">
    <div class="flex items-start justify-between gap-3">
      <div>
        <p class="eyebrow">XY Studio · 二维多轴</p>
        <h2 class="mt-1 text-sm font-semibold tracking-tight">二维 XY 图表配置</h2>
      </div>
      <span class="inline-flex h-8 w-8 items-center justify-center rounded-lg bg-primary/10 text-primary">
        <ChartLine size={16} strokeWidth={1.9} aria-hidden="true" />
      </span>
    </div>
    <p class="mt-2 text-xs leading-5 text-muted-foreground">
      选择通道与左右 Y 轴，叠加参考曲线、平滑滤波与阈值线；越限统计针对左轴主系列。
    </p>
  </div>

  <div class="min-h-0 flex-1 space-y-5 overflow-y-auto p-5">
    <section class="space-y-3.5">
      <div class="flex items-center justify-between border-b border-border pb-2.5">
        <span class="inline-flex items-center gap-1.5 text-xs font-semibold">
          <SlidersHorizontal size={13} strokeWidth={1.9} aria-hidden="true" />
          系列与坐标轴
        </span>
        <span class="chip">{choices.length} 可选</span>
      </div>

      <label class="block">
        <span class="field-label">左 Y 轴 · 主系列</span>
        <select class="field-input px-2.5" value={primary?.key ?? ''} onchange={selectPrimary} disabled={choices.length === 0}>
          {#each choices as choice}
            <option value={choice.key}>{choice.label}</option>
          {/each}
        </select>
      </label>

      <label class="block">
        <span class="field-label">右 Y 轴 · 次系列（可选）</span>
        <select class="field-input px-2.5" value={secondary?.key ?? ''} onchange={selectSecondary} disabled={choices.length === 0}>
          <option value="">不使用右轴</option>
          {#each choices.filter((c) => c.key !== primaryKey) as choice}
            <option value={choice.key}>{choice.label}</option>
          {/each}
        </select>
      </label>

      <div class="grid grid-cols-2 gap-2.5">
        <label class="block">
          <span class="field-label">图表类型</span>
          <select class="field-input px-2.5" bind:value={chartMode}>
            <option value="lines+markers">折线 + 标记</option>
            <option value="lines">折线</option>
            <option value="markers">散点</option>
          </select>
        </label>
        <div>
          <label class="field-label" for="xy-line-width">线宽 <span class="float-right font-mono text-[10px] text-muted-foreground">{lineWidth.toFixed(1)}</span></label>
          <input id="xy-line-width" type="range" min="0.5" max="4" step="0.5" class="mt-2 w-full" bind:value={lineWidth} />
        </div>
      </div>

      <label class="block">
        <span class="field-label">
          线条平滑
          <span class="float-right font-mono text-[10px] text-muted-foreground">{smoothing.toFixed(1)}</span>
        </span>
        <input type="range" min="0" max="1.3" step="0.1" class="w-full" bind:value={smoothing} disabled={chartMode === 'markers'} />
        <span class="mt-1 block text-[10px] text-muted-foreground">0 为直线折线；大于 0 使用样条平滑。</span>
      </label>
    </section>

    <section class="space-y-3.5">
      <div class="flex items-center justify-between border-b border-border pb-2.5">
        <span class="inline-flex items-center gap-1.5 text-xs font-semibold">
          <Target size={13} strokeWidth={1.9} aria-hidden="true" />
          阈值与越限分析
        </span>
        <span class="chip-accent">
          <CircleDot size={10} strokeWidth={2.2} aria-hidden="true" />
          {direction === 'above' ? 'Above' : 'Below'}
        </span>
      </div>

      <div class="grid grid-cols-[minmax(0,1fr)_124px] gap-2.5">
        <label class="block">
          <span class="field-label">阈值</span>
          <input
            id="xy-threshold"
            type="number"
            step="any"
            class="field-input font-mono"
            value={thresholdInput}
            oninput={setThreshold}
            disabled={!primary}
          />
        </label>
        <label class="block">
          <span class="field-label">越限方向</span>
          <select class="field-input px-2.5" value={direction} onchange={setDirection}>
            <option value="above">高于阈值</option>
            <option value="below">低于阈值</option>
          </select>
        </label>
      </div>

      <label class="flex items-center gap-2.5 rounded-xl border border-border bg-muted/25 px-3 py-2.5 text-xs">
        <input type="checkbox" bind:checked={showThreshold} />
        在图上显示阈值线
      </label>

      <button class="btn-primary w-full py-2.5 disabled:shadow-none" disabled={!primary || limitBusy} onclick={runLimitAnalysis}>
        {limitBusy ? '正在分析…' : '分析越限'}
      </button>

      {#if limitError}
        <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{limitError}</p>
      {/if}

      {#if primary}
        <p class="text-[11px] leading-5 text-muted-foreground">
          当前分析系列：<span class="font-medium text-foreground/80">{primary.label}</span>。修改系列或阈值后需重新点击“分析越限”。
        </p>
      {/if}

      {#if report}
        <div bind:this={reportEl} class="rounded-xl border border-border bg-muted/25 p-3.5">
          <div class="flex items-center justify-between">
            <span class="text-xs font-semibold">越限摘要</span>
            <span class="font-mono text-[10px] text-muted-foreground">{report.direction === 'above' ? 'Y >' : 'Y <'} {fmt(report.threshold, 3)}</span>
          </div>
          <div class="mt-3 grid grid-cols-2 gap-2">
            <div class="rounded-lg bg-background/80 px-2.5 py-2">
              <div class="text-[10px] uppercase tracking-[0.08em] text-muted-foreground">越限次数</div>
              <div class="mt-1 font-mono text-lg font-semibold leading-none text-foreground">{report.count}</div>
            </div>
            <div class="rounded-lg bg-background/80 px-2.5 py-2">
              <div class="text-[10px] uppercase tracking-[0.08em] text-muted-foreground">越限占比</div>
              <div class="mt-1 font-mono text-lg font-semibold leading-none text-foreground">{(report.coverage * 100).toFixed(1)}%</div>
            </div>
            <div class="rounded-lg bg-background/80 px-2.5 py-2">
              <div class="text-[10px] uppercase tracking-[0.08em] text-muted-foreground">总越限跨度</div>
              <div class="mt-1 font-mono text-xs font-semibold text-foreground">{fmt(report.totalSpan)}</div>
            </div>
            <div class="rounded-lg bg-background/80 px-2.5 py-2">
              <div class="text-[10px] uppercase tracking-[0.08em] text-muted-foreground">最大超出量</div>
              <div class="mt-1 font-mono text-xs font-semibold text-foreground">{fmt(report.maxExcess)}</div>
            </div>
          </div>
          <div class="mt-2.5 text-[10px] leading-4 text-muted-foreground">
            越限采样点 {report.overPoints} / {report.xSpan > 0 ? report.xSpan.toFixed(3) : '0'} 跨度 · Y 范围 {fmt(report.minY)} – {fmt(report.maxY)}
          </div>
          {#if report.intervals.length > 0}
            <div class="mt-3 border-t border-border pt-2.5">
              <div class="mb-1.5 flex items-center justify-between text-[11px] font-medium">
                <span>越限区间</span>
                <span class="font-mono text-[10px] text-muted-foreground">{report.intervals.length}{report.intervalsTruncated ? '+' : ''}</span>
              </div>
              <div class="max-h-52 space-y-1.5 overflow-y-auto pr-1">
                {#each report.intervals as interval, i}
                  <div class="rounded-lg border border-border bg-background px-2.5 py-2 text-[10px] leading-4">
                    <div class="flex items-center justify-between font-mono text-foreground/85">
                      <span>#{i + 1}</span>
                      <span>{fmt(interval.startX, 2)} → {fmt(interval.endX, 2)}</span>
                    </div>
                    <div class="mt-0.5 flex flex-wrap gap-x-2 gap-y-0.5 text-muted-foreground">
                      <span>跨度 {fmt(interval.duration, 2)}</span>
                      <span>峰值 {fmt(interval.peakY, 2)} @ {fmt(interval.peakX, 2)}</span>
                      <span class="text-destructive/85">超出 {fmt(interval.maxExcess, 2)}</span>
                    </div>
                  </div>
                {/each}
              </div>
              {#if report.intervalsTruncated}
                <p class="mt-1.5 text-[10px] leading-4 text-muted-foreground">区间较多，仅保留前 {report.intervals.length} 个，汇总统计包含全部区间。</p>
              {/if}
            </div>
          {:else}
            <p class="mt-3 rounded-lg border border-dashed border-border px-3 py-2 text-[11px] text-muted-foreground">当前阈值下没有越限区间。</p>
          {/if}
          {#if staleReport}
            <p class="mt-2 text-[10px] leading-4 text-amber-700 dark:text-amber-300">系列已变化，请重新分析。</p>
          {/if}
        </div>
      {:else if primary}
        <div class="rounded-xl border border-dashed border-border px-3.5 py-3 text-[11px] leading-5 text-muted-foreground">
          设置阈值后点击“分析越限”，将返回越限次数、占比、最大超出量以及每个越限区间。
        </div>
      {/if}
    </section>

    <section class="space-y-3.5">
      <div class="flex items-center justify-between border-b border-border pb-2.5">
        <span class="inline-flex items-center gap-1.5 text-xs font-semibold">
          <SlidersHorizontal size={13} strokeWidth={1.9} aria-hidden="true" />
          信号平滑
        </span>
        <span class="chip">scirs2-signal</span>
      </div>

      <label class="block">
        <span class="field-label">平滑方法</span>
        <select
          id="xy-smooth-method"
          class="field-input px-2.5"
          bind:value={smoothMethod}
          onchange={clearSmooth}
          disabled={!primary}
        >
          {#each smoothMethods as method}
            <option value={method.value}>{method.label}</option>
          {/each}
        </select>
        <span class="mt-1 block text-[10px] leading-4 text-muted-foreground">
          {smoothMethods.find((item) => item.value === smoothMethod)?.hint ?? ''}
        </span>
      </label>

      <div class="grid grid-cols-2 gap-2.5">
        <label class="block">
          <span class="field-label">窗口点数</span>
          <input
            id="xy-smooth-window"
            type="number"
            min={smoothMethod === 'movingAverage' ? 2 : 3}
            max="99"
            step={smoothMethod === 'movingAverage' ? 1 : 2}
            class="field-input px-2.5 font-mono"
            bind:value={smoothWindow}
            onchange={clearSmooth}
            disabled={!primary}
          />
        </label>
        <label class="block" class:opacity-45={smoothMethod !== 'savitzkyGolay'}>
          <span class="field-label">多项式阶数</span>
          <input
            id="xy-smooth-polyorder"
            type="number"
            min="0"
            max="20"
            step="1"
            class="field-input px-2.5 font-mono"
            bind:value={smoothPolyorder}
            onchange={clearSmooth}
            disabled={!primary || smoothMethod !== 'savitzkyGolay'}
          />
        </label>
      </div>

      <div class="flex gap-2">
        <button
          class="btn-primary flex-1 py-2.5 disabled:shadow-none"
          disabled={!primary || smoothBusy}
          onclick={runSmooth}
        >
          {smoothBusy ? '正在平滑…' : '应用平滑'}
        </button>
        {#if activeSmoothed}
          <button class="btn-secondary px-3 py-2.5 text-xs" onclick={clearSmooth}>清除</button>
        {/if}
      </div>

      {#if smoothError}
        <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{smoothError}</p>
      {/if}

      {#if activeSmoothed}
        <p class="rounded-lg border border-[#0f9f8f]/25 bg-[#0f9f8f]/5 px-3 py-2 text-[11px] leading-5 text-muted-foreground">
          已叠加平滑曲线：<span class="font-medium text-foreground/85">{smoothedSignature}</span>。按 X 升序对主系列 Y 序列滤波，不修改原始数据。
        </p>
      {:else if primary}
        <div class="rounded-xl border border-dashed border-border px-3.5 py-3 text-[11px] leading-5 text-muted-foreground">
          对主系列按 X 排序后的 Y 序列执行平滑，并在图中以虚线叠加；原始数据保持不变。
        </div>
      {/if}
    </section>
  </div>

  <button
    class="group flex shrink-0 items-center gap-3 border-t border-border bg-muted/25 px-4 py-3 text-left hover:bg-muted/55"
    onclick={() => onOpenRoadmap?.()}
  >
    <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-amber-500/20 bg-amber-500/10 text-amber-700 dark:text-amber-300">
      <Sparkles size={15} strokeWidth={1.8} aria-hidden="true" />
    </span>
    <span class="min-w-0 flex-1">
      <span class="block text-xs font-semibold text-foreground">功能蓝图</span>
      <span class="block truncate text-[11px] text-muted-foreground">公式派生 · 3D 投影 · 页面排版 · 批量报告</span>
    </span>
    <ChevronRight size={15} strokeWidth={1.8} class="shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-foreground" aria-hidden="true" />
  </button>
</aside>

<section class="order-1 min-w-0 space-y-3 xl:order-2">
  <div class="ui-card flex min-h-0 flex-col overflow-hidden" style="height: calc(100vh - 140px); min-height: 660px;">
    <div class="flex shrink-0 items-center justify-between gap-3 border-b border-border px-4 py-3.5">
      <div class="flex min-w-0 items-center gap-3">
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-primary/15 to-primary/5 text-primary ring-1 ring-inset ring-primary/15">
          <ChartLine size={18} strokeWidth={1.8} aria-hidden="true" />
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <p class="eyebrow">XY Canvas · Dual Y Axis</p>
            <span class="rounded-full border border-border bg-muted/50 px-1.5 py-px font-mono text-[9px] text-muted-foreground">{displaySeries.length} SERIES</span>
          </div>
          <h2 class="mt-0.5 truncate text-sm font-semibold tracking-tight text-foreground">二维 XY 图表</h2>
        </div>
      </div>
      <div class="flex shrink-0 items-center gap-2">
        {#if primary}
          <span class="hidden items-center gap-1.5 rounded-full border border-border bg-muted/45 px-2.5 py-1 text-[10px] font-medium text-muted-foreground sm:inline-flex">
            <span class="h-2 w-2 rounded-full bg-[#2455d6]"></span>
            {primary.shortName}
          </span>
        {/if}
        {#if secondary}
          <span class="hidden items-center gap-1.5 rounded-full border border-border bg-muted/45 px-2.5 py-1 text-[10px] font-medium text-muted-foreground sm:inline-flex">
            <span class="h-2 w-2 rounded-full bg-[#e8612c]"></span>
            {secondary.shortName}
          </span>
        {/if}
        {#if activeSmoothed}
          <span class="hidden items-center gap-1.5 rounded-full border border-border bg-muted/45 px-2.5 py-1 text-[10px] font-medium text-muted-foreground sm:inline-flex">
            <span class="h-2 w-2 rounded-full bg-[#0f9f8f]"></span>
            平滑
          </span>
        {/if}
      </div>
    </div>
    <div class="min-h-0 flex-1 p-2">
      <div class="h-full rounded-xl bg-background">
        <XYChart
          series={displaySeries}
          xTitle={xAxisTitle}
          primaryTitle={primaryAxisTitle}
          secondaryTitle={secondaryAxisTitle}
          mode={chartMode}
          {lineWidth}
          {smoothing}
          threshold={chartThreshold}
          emptyText={dataset ? '选择至少一个系列后显示二维 XY 图表' : '导入数据后选择通道，即可生成二维 XY 图表'}
          {active}
        />
      </div>
    </div>
  </div>
</section>
