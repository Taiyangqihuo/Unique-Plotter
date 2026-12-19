<script lang="ts">
  import { onMount } from 'svelte';
  import Plotly from 'plotly.js-dist-min';
  import type { Series } from '$lib/api/types';

  const plotly = Plotly as any;

  let {
    series,
    xName = '转速',
    xUnit = 'rpm',
    yName = '扭矩',
    yUnit = 'N·m',
  }: {
    series: Series | null;
    xName?: string;
    xUnit?: string;
    yName?: string;
    yUnit?: string;
  } = $props();

  let container = $state<HTMLDivElement | null>(null);
  let mounted = $state(false);

  function traces(value: Series) {
    return [
      {
        type: 'scatter',
        mode: 'lines+markers+text',
        x: value.x,
        y: value.y,
        text: value.labels.map((label) => label ?? ''),
        textposition: 'top center',
        line: { color: '#2455d6', width: 2.25 },
        marker: { color: '#2455d6', size: 6, line: { color: '#ffffff', width: 1 } },
        showlegend: false,
        hovertemplate: `${xName}: %{x:.4g}${xUnit ? ` ${xUnit}` : ''}<br>${yName}: %{y:.4g}${yUnit ? ` ${yUnit}` : ''}<extra></extra>`,
      },
    ];
  }

  function layout() {
    const dark =
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches;
    const gridColor = dark ? '#24344d' : '#e5ebf2';
    const textColor = dark ? '#e5edf7' : '#334155';
    const muted = dark ? '#94a3b8' : '#64748b';
    return {
      title: {
        text: `参考包络（A/V/E）· ${yName} – ${xName}`,
        x: 0.012,
        xanchor: 'left',
        font: { size: 12, color: textColor },
      },
      paper_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      plot_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      font: { family: 'Inter, "Noto Sans SC", sans-serif', size: 10, color: muted },
      margin: { l: 54, r: 16, t: 32, b: 38 },
      xaxis: {
        title: { text: xUnit ? `${xName} [${xUnit}]` : xName, font: { size: 10 } },
        gridcolor: gridColor,
        zeroline: false,
        linecolor: gridColor,
        tickfont: { size: 10 },
      },
      yaxis: {
        title: { text: yUnit ? `${yName} [${yUnit}]` : yName, font: { size: 10 } },
        gridcolor: gridColor,
        zeroline: false,
        linecolor: gridColor,
        tickfont: { size: 10 },
      },
      hovermode: 'closest',
      showlegend: false,
    };
  }

  const config = { responsive: true, displaylogo: false, displayModeBar: false };

  async function render() {
    if (!mounted || !container || !series) return;
    await plotly.react(container, traces(series), layout(), config);
  }

  onMount(() => {
    mounted = true;
    if (container) plotly.newPlot(container, [], {}, config);
    const observer = new ResizeObserver(() => {
      if (container) plotly.Plots.resize(container);
    });
    if (container) observer.observe(container);
    return () => {
      observer.disconnect();
      if (container) plotly.purge(container);
    };
  });

  $effect(() => {
    void series;
    void xName;
    void xUnit;
    void yName;
    void yUnit;
    void mounted;
    void render();
  });
</script>

<div class="h-full min-h-[180px] w-full">
  {#if series && series.x.length > 0}
    <div bind:this={container} class="h-full w-full"></div>
  {:else}
    <div class="flex h-full items-center justify-center rounded-lg border border-dashed border-border text-sm text-muted-foreground">
      导入含 A/V/E 标记的数据后显示参考包络线
    </div>
  {/if}
</div>
