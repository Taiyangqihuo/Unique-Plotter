<script lang="ts">
  import { onMount } from 'svelte';
  import Plotly from 'plotly.js-dist-min';
  import type { Series } from '$lib/api/types';

  const plotly = Plotly as any;

  let { series = [] }: { series?: Series[] } = $props();

  let container = $state<HTMLDivElement | null>(null);
  let mounted = $state(false);

  function traces() {
    return series.map((s, i) => ({
      type: 'scatter',
      mode: 'lines',
      name: s.name,
      x: s.x,
      y: s.y.map((v) => (Number.isNaN(v) ? null : v)),
      connectgaps: false,
      line: { width: 2 },
      showlegend: series.length > 1,
      hovertemplate: `${s.name}<br>%{x}<br>%{y:.3f}<extra></extra>`,
      zorder: i,
    }));
  }

  function layout() {
    const dark =
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches;
    const gridColor = dark ? '#374151' : '#e5e7eb';
    const textColor = dark ? '#f3f4f6' : '#1f2937';
    return {
      paper_bgcolor: dark ? '#111827' : '#ffffff',
      plot_bgcolor: dark ? '#111827' : '#ffffff',
      font: { family: 'Inter, "Noto Sans SC", sans-serif', size: 11, color: textColor },
      margin: { l: 64, r: 24, t: 36, b: 44 },
      xaxis: { title: 'Section coordinate', gridcolor: gridColor, zeroline: false },
      yaxis: { title: 'Z', gridcolor: gridColor, zeroline: false },
      hovermode: 'closest',
    };
  }

  const config = { responsive: true, displaylogo: false, displayModeBar: false };

  async function render() {
    if (!mounted || !container) return;
    await plotly.react(container, traces(), layout(), config);
  }

  onMount(() => {
    mounted = true;
    const node = container;
    if (node) plotly.newPlot(node, [], {}, config);
    const observer = new ResizeObserver(() => {
      if (node) plotly.Plots.resize(node);
    });
    if (node) observer.observe(node);
    return () => {
      observer.disconnect();
      if (node) plotly.purge(node);
    };
  });

  $effect(() => {
    void series;
    void mounted;
    void render();
  });
</script>

<div class="h-full min-h-[180px] w-full">
  {#if series.length > 0}
    <div bind:this={container} class="h-full w-full"></div>
  {:else}
    <div class="flex h-full items-center justify-center rounded-lg border border-dashed border-border text-sm text-muted-foreground">
      尚未生成截面
    </div>
  {/if}
</div>
