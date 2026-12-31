<script lang="ts">
  import { onMount } from 'svelte';
  import Plotly from 'plotly.js-dist-min';
  import type { LimitDirection, XySeriesSpec } from '$lib/api/types';

  const plotly = Plotly as any;

  let {
    series = [],
    xTitle = 'X',
    primaryTitle = 'Y',
    secondaryTitle = '',
    mode = 'lines+markers' as 'lines' | 'markers' | 'lines+markers',
    lineWidth = 2,
    smoothing = 0,
    threshold = null as { value: number; direction: LimitDirection } | null,
    emptyText = '导入数据后选择通道，即可生成二维 XY 图表',
    active = true,
  }: {
    series?: XySeriesSpec[];
    xTitle?: string;
    primaryTitle?: string;
    secondaryTitle?: string;
    mode?: 'lines' | 'markers' | 'lines+markers';
    lineWidth?: number;
    smoothing?: number;
    threshold?: { value: number; direction: LimitDirection } | null;
    emptyText?: string;
    active?: boolean;
  } = $props();

  let container = $state<HTMLDivElement | null>(null);
  let mounted = $state(false);
  let activeNow = true;

  function isDark() {
    return (
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches
    );
  }

  function traces() {
    const limited = Math.max(0, Math.min(1.3, smoothing));
    return series.map((spec) => ({
      type: 'scatter',
      mode,
      name: spec.name,
      x: spec.x,
      y: spec.y.map((v) => (Number.isFinite(v) ? v : null)),
      yaxis: spec.axis === 'y2' ? 'y2' : 'y',
      connectgaps: false,
      line: {
        color: spec.color,
        width: lineWidth,
        shape: limited > 0 ? 'spline' : 'linear',
        smoothing: limited,
        ...(spec.dash ? { dash: spec.dash } : {}),
      },
      marker: { color: spec.color, size: 5 },
      showlegend: series.length > 1,
      hovertemplate: `${spec.name}<br>%{x:.5g}<br>%{y:.5g}<extra></extra>`,
    }));
  }

  function layout() {
    const dark = isDark();
    const gridColor = dark ? '#24344d' : '#e5ebf2';
    const axisColor = dark ? '#94a3b8' : '#64748b';
    const textColor = dark ? '#e5edf7' : '#0d1b2e';
    const hasY2 = series.some((spec) => spec.axis === 'y2');
    const shapes: any[] = [];
    const annotations: any[] = [];
    if (threshold && Number.isFinite(threshold.value)) {
      const color = '#dc2626';
      shapes.push({
        type: 'line',
        xref: 'paper',
        x0: 0,
        x1: 1,
        yref: 'y',
        y0: threshold.value,
        y1: threshold.value,
        layer: 'above',
        line: { color, width: 1.5, dash: 'dash' },
      });
      annotations.push({
        xref: 'paper',
        x: 1,
        yref: 'y',
        y: threshold.value,
        xanchor: 'right',
        yanchor: 'bottom',
        showarrow: false,
        text: `阈值 ${threshold.direction === 'below' ? '≤' : '≥'} ${threshold.value.toLocaleString('en-US', { maximumFractionDigits: 3 })}`,
        font: { size: 10, color },
        bgcolor: dark ? 'rgba(15,26,43,0.85)' : 'rgba(255,255,255,0.88)',
        bordercolor: color,
        borderwidth: 0.5,
        borderpad: 3,
      });
    }
    return {
      paper_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      plot_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      font: { family: 'Inter, "Noto Sans SC", sans-serif', size: 11, color: axisColor },
      margin: { l: 68, r: hasY2 ? 68 : 30, t: 38, b: 48 },
      xaxis: {
        title: { text: xTitle, font: { size: 11, color: axisColor } },
        gridcolor: gridColor,
        zeroline: false,
        linecolor: gridColor,
        tickfont: { size: 10, color: axisColor },
        automargin: true,
      },
      yaxis: {
        title: { text: primaryTitle, font: { size: 11, color: axisColor } },
        gridcolor: gridColor,
        zeroline: false,
        linecolor: gridColor,
        tickfont: { size: 10, color: axisColor },
        automargin: true,
      },
      yaxis2: {
        title: { text: secondaryTitle, font: { size: 11, color: axisColor } },
        overlaying: 'y',
        side: 'right',
        visible: hasY2,
        showgrid: false,
        zeroline: false,
        linecolor: gridColor,
        tickfont: { size: 10, color: axisColor },
        automargin: true,
      },
      legend: {
        orientation: 'h',
        x: 0,
        xanchor: 'left',
        y: 1.09,
        yanchor: 'bottom',
        font: { size: 10, color: textColor },
        bgcolor: 'rgba(0,0,0,0)',
      },
      showlegend: series.length > 1,
      shapes,
      annotations,
      hovermode: 'closest',
    };
  }

  const config = { responsive: true, displaylogo: false, displayModeBar: false };

  async function render() {
    if (!mounted || !container) return;
    const node = container as any;
    if (series.length === 0) {
      if (node.data) plotly.purge(node);
      return;
    }
    if (!node.data || !node._fullLayout) {
      await plotly.newPlot(node, traces(), layout(), config);
    } else {
      await plotly.react(node, traces(), layout(), config);
    }
  }

  onMount(() => {
    mounted = true;
  });

  $effect(() => {
    const node = container;
    if (!node) return;
    const observer = new ResizeObserver(() => {
      if (activeNow && series.length > 0 && node.clientWidth > 0 && node.clientHeight > 0) {
        plotly.Plots.resize(node);
      }
    });
    observer.observe(node);
    return () => {
      observer.disconnect();
      plotly.purge(node);
    };
  });

  $effect(() => {
    activeNow = active;
    if (!active || !mounted || !container) return;
    const node = container;
    const frame = requestAnimationFrame(() => {
      if (node.clientWidth <= 0 || node.clientHeight <= 0) return;
      if ((node as any).data || (node as any)._fullLayout) plotly.Plots.resize(node);
    });
    return () => cancelAnimationFrame(frame);
  });

  $effect(() => {
    void series;
    void xTitle;
    void primaryTitle;
    void secondaryTitle;
    void mode;
    void lineWidth;
    void smoothing;
    void threshold;
    void mounted;
    void render();
  });
</script>

<div class="h-full min-h-[420px] w-full">
  {#if series.length > 0}
    <div bind:this={container} class="h-full w-full"></div>
  {:else}
    <div class="flex h-full items-center justify-center p-6">
      <div class="flex max-w-md flex-col items-center rounded-2xl border border-dashed border-border bg-muted/20 px-8 py-10 text-center">
        <div class="flex h-14 w-14 items-center justify-center rounded-2xl bg-primary/10 text-primary">
          <svg viewBox="0 0 24 24" class="h-7 w-7" fill="none" aria-hidden="true">
            <path d="M4 19V5m0 14h16M7 15l4-5 3 3 4-6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
            <circle cx="7" cy="15" r="1.1" fill="currentColor" />
            <circle cx="11" cy="10" r="1.1" fill="currentColor" />
            <circle cx="14" cy="13" r="1.1" fill="currentColor" />
            <circle cx="18" cy="7" r="1.1" fill="currentColor" />
          </svg>
        </div>
        <p class="mt-4 text-sm font-medium text-foreground">{emptyText}</p>
        <p class="mt-1.5 max-w-sm text-xs leading-5 text-muted-foreground">
          支持左右双 Y 轴、折线 / 散点、样条平滑，以及阈值线与越限事件统计。
        </p>
      </div>
    </div>
  {/if}
</div>
