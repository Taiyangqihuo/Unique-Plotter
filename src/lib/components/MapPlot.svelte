<script lang="ts">
  import { onMount } from 'svelte';
  import Plotly from 'plotly.js-dist-min';
  import type { MapPlotPayload, SurfacePayload } from '$lib/api/types';

  const plotly = Plotly as any;

  let {
    payload,
    surface = null,
    viewMode = '2d',
    pathMode = false,
    loading = false,
    scatterPoints = [],
    showScatter = false,
    showExtremes = false,
    onPathClick,
    onPathEnd,
  }: {
    payload: MapPlotPayload | null;
    surface?: SurfacePayload | null;
    viewMode?: '2d' | '3d';
    pathMode?: boolean;
    loading?: boolean;
    scatterPoints?: Array<{ x: number; y: number; z: number }>;
    showScatter?: boolean;
    showExtremes?: boolean;
    onPathClick?: (x: number, y: number) => void;
    onPathEnd?: () => void;
  } = $props();

  let container = $state<HTMLDivElement | null>(null);
  let mounted = $state(false);
  let hoverSuppressed = false;

  function pointInPolygon(x: number, y: number, polygon: Array<[number, number]>) {
    let inside = false;
    for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i++) {
      const [xi, yi] = polygon[i];
      const [xj, yj] = polygon[j];
      if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) {
        inside = !inside;
      }
    }
    return inside;
  }

  function handleHoverMove(event: MouseEvent) {
    if (event.buttons !== 0 || viewMode === '3d') {
      hoverSuppressed = false;
      return;
    }
    const polygon = payload?.hull ?? [];
    const node = container;
    if (!node || polygon.length < 3) return;
    const fl = (node as any)._fullLayout;
    const svg = node.querySelector('svg.main-svg') as SVGSVGElement | null;
    if (!svg || !fl?.xaxis?.p2l || !fl?.yaxis?.p2l) return;
    const rect = svg.getBoundingClientRect();
    const px = event.clientX - rect.left - fl.xaxis._offset;
    const py = event.clientY - rect.top - fl.yaxis._offset;
    const x = fl.xaxis.p2l(px);
    const y = fl.yaxis.p2l(py);
    if (Number.isFinite(x) && Number.isFinite(y) && !pointInPolygon(x, y, polygon)) {
      event.stopImmediatePropagation();
      event.stopPropagation();
      if (!hoverSuppressed) {
        hoverSuppressed = true;
        (Plotly as any).Fx?.unhover?.(node);
      }
    } else {
      hoverSuppressed = false;
    }
  }

  function zMatrix(value: MapPlotPayload) {
    const cells = value.grid.z.map((v) => (v === null || Number.isNaN(v) ? null : v));
    return Array.from({ length: value.grid.ny }, (_, row) =>
      Array.from({ length: value.grid.nx }, (_, col) => cells[row * value.grid.nx + col]),
    );
  }

  function labelFont(value: MapPlotPayload) {
    return {
      size: 11,
      color: value.line.color,
      ...(value.labelShadow ? { shadow: 'auto' } : {}),
    };
  }

  function colorbar(value: MapPlotPayload) {
    return {
      tickvals: value.levels,
      tickformat: value.labelFormat,
      title: { text: `${value.zName} [${value.zUnit}]`, side: 'right' },
      orientation: 'v',
      len: 0.9,
      thickness: 18,
      outlinewidth: 0,
      x: 1.02,
      xpad: 8,
      tickfont: { size: 11 },
    };
  }

  function wotTrace(value: MapPlotPayload) {
    if (value.wotLine.length === 0) return [];
    const ink = isDark() ? '#e2e8f0' : '#111827';
    return [
      {
        type: 'scatter',
        x: value.wotLine.map((p) => p[0]),
        y: value.wotLine.map((p) => p[1]),
        mode: 'lines+markers+text',
        line: { color: ink, width: 2 },
        marker: { color: ink, size: 6 },
        text: value.wotLabels.map((label) => label ?? ''),
        textposition: 'top center',
        textfont: { size: 11, color: ink },
        hoverinfo: 'skip',
        showlegend: false,
        zorder: 200,
      },
    ];
  }

  function common(value: MapPlotPayload) {
    return {
      x: value.grid.x,
      y: value.grid.y,
      z: zMatrix(value),
      type: 'contour',
      autocontour: false,
      connectgaps: false,
      hoverongaps: false,
      reversescale: value.reverse,
      hovertemplate:
        `${value.xName}: %{x}<br>${value.yName}: %{y}<br>${value.zName}: %{z}<extra></extra>`,
    };
  }

  function isDark() {
    return (
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches
    );
  }

  function plotBackground() {
    return isDark() ? '#0f1a2b' : '#ffffff';
  }

  function hullCoverTraces(value: MapPlotPayload): any[] {
    const raw = value.hull ?? [];
    if (raw.length < 3) return [];
    const pts = raw.map((p) => [p[0], p[1]] as [number, number]);
    if (pts.at(-1)![0] === pts[0][0] && pts.at(-1)![1] === pts[0][1]) pts.pop();
    if (pts.length < 3) return [];
    const area = pts.reduce((sum, p, i) => {
      const q = pts[(i + 1) % pts.length];
      return sum + p[0] * q[1] - q[0] * p[1];
    }, 0);
    if (area < 0) pts.reverse();
    let minX = Infinity;
    let maxX = -Infinity;
    let minY = Infinity;
    let maxY = -Infinity;
    for (const [x, y] of pts) {
      minX = Math.min(minX, x);
      maxX = Math.max(maxX, x);
      minY = Math.min(minY, y);
      maxY = Math.max(maxY, y);
    }
    const far = Math.max(maxX - minX, maxY - minY, 1) * 1000;
    const color = plotBackground();
    const traces: any[] = [];
    for (let i = 0; i < pts.length; i += 1) {
      const a = pts[i];
      const b = pts[(i + 1) % pts.length];
      const dx = b[0] - a[0];
      const dy = b[1] - a[1];
      const len = Math.hypot(dx, dy);
      if (len === 0) continue;
      const ux = dx / len;
      const uy = dy / len;
      const nx = dy / len;
      const ny = -dx / len;
      const p1 = [a[0] - ux * far, a[1] - uy * far];
      const p2 = [b[0] + ux * far, b[1] + uy * far];
      const p3 = [p2[0] + nx * far, p2[1] + ny * far];
      const p4 = [p1[0] + nx * far, p1[1] + ny * far];
      traces.push({
        type: 'scatter',
        mode: 'lines',
        x: [p1[0], p2[0], p3[0], p4[0]],
        y: [p1[1], p2[1], p3[1], p4[1]],
        fill: 'toself',
        fillcolor: color,
        line: { color, width: 0 },
        hoverinfo: 'skip',
        showlegend: false,
        zorder: 150,
      });
    }
    return traces;
  }

  function formatZ(value: number, pattern: string): string {
    const match = /^\.(\d+)f$/.exec(pattern ?? '');
    if (match) return value.toFixed(Number(match[1]));
    return Number(value.toPrecision(4)).toString();
  }

  function finiteScatterPoints() {
    return scatterPoints.filter(
      (point) => Number.isFinite(point.x) && Number.isFinite(point.y) && Number.isFinite(point.z),
    );
  }

  function extremePoints() {
    const points = finiteScatterPoints();
    if (points.length === 0) return null;
    let min = points[0];
    let max = points[0];
    for (const point of points) {
      if (point.z < min.z) min = point;
      if (point.z > max.z) max = point;
    }
    return { min, max };
  }

  function overlayTraces2D(value: MapPlotPayload): any[] {
    const points = finiteScatterPoints();
    if (points.length === 0) return [];
    const dark = isDark();
    const traces: any[] = [];
    if (showScatter) {
      traces.push({
        type: 'scatter',
        mode: 'markers',
        name: '实测点',
        x: points.map((point) => point.x),
        y: points.map((point) => point.y),
        marker: {
          size: 5,
          color: dark ? '#f8fafc' : '#0f172a',
          line: { color: dark ? '#0f1a2b' : '#ffffff', width: 1 },
        },
        text: points.map((point) => `${value.zName}: ${Number(point.z.toPrecision(5))}`),
        hovertemplate: `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>%{text}<extra></extra>`,
        showlegend: false,
        zorder: 120,
      });
    }
    if (showExtremes) {
      const extremes = extremePoints();
      if (extremes) {
        traces.push({
          type: 'scatter',
          mode: 'markers+text',
          name: '极小值',
          x: [extremes.min.x],
          y: [extremes.min.y],
          text: [`min ${formatZ(extremes.min.z, value.labelFormat)}`],
          textposition: 'bottom center',
          textfont: { size: 10, color: '#2455d6' },
          marker: {
            size: 12,
            symbol: 'star',
            color: '#2455d6',
            line: { color: dark ? '#0f1a2b' : '#ffffff', width: 1.2 },
          },
          hoverinfo: 'skip',
          showlegend: false,
          zorder: 130,
        });
        traces.push({
          type: 'scatter',
          mode: 'markers+text',
          name: '极大值',
          x: [extremes.max.x],
          y: [extremes.max.y],
          text: [`max ${formatZ(extremes.max.z, value.labelFormat)}`],
          textposition: 'top center',
          textfont: { size: 10, color: '#c2410c' },
          marker: {
            size: 12,
            symbol: 'star',
            color: '#e8612c',
            line: { color: dark ? '#0f1a2b' : '#ffffff', width: 1.2 },
          },
          hoverinfo: 'skip',
          showlegend: false,
          zorder: 130,
        });
      }
    }
    return traces;
  }

  function overlayTraces3D(): any[] {
    const points = finiteScatterPoints();
    if (points.length === 0) return [];
    const traces: any[] = [];
    if (showScatter) {
      traces.push({
        type: 'scatter3d',
        mode: 'markers',
        x: points.map((point) => point.x),
        y: points.map((point) => point.y),
        z: points.map((point) => point.z),
        marker: { size: 3, color: isDark() ? '#f8fafc' : '#0f172a' },
        hoverinfo: 'skip',
        showlegend: false,
      });
    }
    if (showExtremes) {
      const extremes = extremePoints();
      if (extremes) {
        traces.push({
          type: 'scatter3d',
          mode: 'markers',
          x: [extremes.min.x, extremes.max.x],
          y: [extremes.min.y, extremes.max.y],
          z: [extremes.min.z, extremes.max.z],
          marker: { size: 7, symbol: 'diamond', color: ['#2455d6', '#e8612c'] },
          hoverinfo: 'skip',
          showlegend: false,
        });
      }
    }
    return traces;
  }

  function buildTraces(value: MapPlotPayload): any[] {
    return [
      {
        ...common(value),
        colorscale: value.colorscale,
        contours: {
          type: 'levels',
          value: value.levels,
          coloring: value.fillEnabled ? 'fill' : 'lines',
          showlabels: true,
          labelfont: labelFont(value),
          labelformat: value.labelFormat,
        },
        line: {
          color: value.line.color,
          width: value.line.width,
          smoothing: value.line.smoothing,
        },
        showscale: value.fillEnabled && value.showColorLegend,
        colorbar: colorbar(value),
        showlegend: false,
      },
      ...overlayTraces2D(value),
      ...hullCoverTraces(value),
      ...wotTrace(value),
    ];
  }

  function buildSurfaceTraces(value: MapPlotPayload, s: SurfacePayload): any[] {
    const bargraph = s.kind === 'bargraphSolid' || s.kind === 'bargraphColor';
    if (bargraph) {
      return [
        {
          type: 'bar3d',
          x: s.x,
          y: s.y,
          z: s.z,
          colorscale: s.colorscale,
          showscale: false,
          reversescale: s.reverse,
          opacity: 0.95,
        },
      ];
    }
    const showGrid = s.kind === 'gridAndIsolines' || s.kind === 'gridNoHiddenLineRemoval';
    return [
      {
        type: 'surface',
        x: s.x,
        y: s.y,
        z: s.z,
        colorscale: s.colorscale,
        showscale: false,
        reversescale: s.reverse,
        hidesurface: s.kind === 'gridNoHiddenLineRemoval',
        contours: {
          x: { show: showGrid, color: '#888888' },
          y: { show: showGrid, color: '#888888' },
          z: { show: s.showSpikes, color: '#888888' },
        },
        hovertemplate: `${value.xName}: %{x}<br>${value.yName}: %{y}<br>${value.zName}: %{z}<extra></extra>`,
      },
      ...overlayTraces3D(),
    ];
  }

  function build3dLayout(value: MapPlotPayload, s: SurfacePayload) {
    const dark =
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches;
    const textColor = dark ? '#f3f4f6' : '#1f2937';
    return {
      paper_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      plot_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      font: { family: 'Inter, "Noto Sans SC", sans-serif', size: 12, color: textColor },
      margin: { l: 0, r: 0, t: 12, b: 0 },
      showlegend: false,
      uirevision: 'surface-view',
      scene: {
        xaxis: { title: `${value.xName} [${value.xUnit}]` },
        yaxis: { title: `${value.yName} [${value.yUnit}]` },
        zaxis: { title: `${value.zName} [${value.zUnit}]` },
        aspectmode: 'cube',
      },
    };
  }

  function buildLayout(value: MapPlotPayload) {
    const dark =
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches;
    const gridColor = dark ? '#374151' : '#e5e7eb';
    const textColor = dark ? '#f3f4f6' : '#1f2937';
    const hasHull = value.hull.length >= 3 && value.grid.x.length > 1 && value.grid.y.length > 1;
    const xRange = hasHull
      ? [value.grid.x[0], value.grid.x[value.grid.x.length - 1]]
      : undefined;
    const yRange = hasHull
      ? [value.grid.y[0], value.grid.y[value.grid.y.length - 1]]
      : undefined;
    return {
      paper_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      plot_bgcolor: dark ? '#0f1a2b' : '#ffffff',
      font: { family: 'Inter, "Noto Sans SC", sans-serif', size: 12, color: textColor },
      margin: { l: 68, r: value.showColorLegend && value.fillEnabled ? 104 : 44, t: 20, b: 48 },
      xaxis: {
        title: { text: `${value.xName} [${value.xUnit}]`, font: { size: 11 } },
        gridcolor: gridColor,
        zeroline: false,
        tickfont: { size: 10 },
        ...(xRange ? { range: xRange } : {}),
      },
      yaxis: {
        title: { text: `${value.yName} [${value.yUnit}]`, font: { size: 11 } },
        gridcolor: gridColor,
        zeroline: false,
        tickfont: { size: 10 },
        ...(yRange ? { range: yRange } : {}),
      },
      hovermode: 'closest',
      showlegend: false,
      uirevision: 'map-view',
    };
  }

  const config = { responsive: true, displaylogo: false };

  async function render() {
    if (!mounted || !container || !payload) return;
    const is3d = viewMode === '3d' && surface !== null;
    const traces = is3d ? buildSurfaceTraces(payload, surface!) : buildTraces(payload);
    const layout = is3d ? build3dLayout(payload, surface!) : buildLayout(payload);
    await plotly.react(container, traces, layout, config);
  }

  onMount(() => {
    mounted = true;
    if (container) plotly.newPlot(container, [], {}, config);
  });

  $effect(() => {
    const node = container;
    if (!node) return;
    const handleClick = (event: any) => {
      if (!pathMode || !event?.points?.length) return;
      const point = event.points[0];
      if (typeof point.x === 'number' && typeof point.y === 'number') {
        onPathClick?.(point.x, point.y);
      }
    };
    const handleMouseLeave = () => {
      hoverSuppressed = false;
    };
    node.addEventListener('plotly_click', handleClick);
    node.addEventListener('mousemove', handleHoverMove, true);
    node.addEventListener('mouseleave', handleMouseLeave);
    const observer = new ResizeObserver(() => {
      plotly.Plots.resize(node);
    });
    observer.observe(node);
    return () => {
      observer.disconnect();
      node.removeEventListener('plotly_click', handleClick);
      node.removeEventListener('mousemove', handleHoverMove, true);
      node.removeEventListener('mouseleave', handleMouseLeave);
      plotly.purge(node);
    };
  });

  $effect(() => {
    void payload;
    void surface;
    void viewMode;
    void scatterPoints;
    void showScatter;
    void showExtremes;
    void mounted;
    void render();
  });
</script>

<div class="relative h-full min-h-[420px] w-full">
  {#if payload}
    <div
      bind:this={container}
      class="h-full w-full"
      role="application"
      oncontextmenu={(event) => {
        if (!pathMode) return;
        event.preventDefault();
        onPathEnd?.();
      }}
    ></div>
  {:else if loading}
    <div class="flex h-full flex-col items-center justify-center gap-3 p-6" role="status" aria-label="正在切换图件">
      <span class="h-7 w-7 animate-spin rounded-full border-2 border-primary/25 border-t-primary"></span>
      <div class="text-center">
        <p class="text-xs font-medium text-foreground">正在渲染当前图件…</p>
        <p class="mt-1 text-[11px] text-muted-foreground">网格、数据边界与样式已切换，正在生成等值线与遮挡层</p>
      </div>
    </div>
  {:else}
    <div class="flex h-full items-center justify-center p-6">
      <div class="flex max-w-md flex-col items-center rounded-2xl border border-dashed border-border bg-muted/20 px-8 py-10 text-center">
        <div class="flex h-14 w-14 items-center justify-center rounded-2xl bg-primary/10 text-primary">
          <svg viewBox="0 0 24 24" class="h-7 w-7" fill="none" aria-hidden="true">
            <path d="M4 18V7m0 11h16M4 18l5.5-8 4 4L20 6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
            <circle cx="9.5" cy="10" r="1.2" fill="currentColor" />
            <circle cx="13.5" cy="14" r="1.2" fill="currentColor" />
          </svg>
        </div>
        <p class="mt-4 text-sm font-medium text-foreground">导入数据并生成网格后显示等值线或曲面图</p>
        <p class="mt-1.5 max-w-sm text-xs leading-5 text-muted-foreground">
          支持 CSV / ASC / TXT 三列散点；自动识别数据凸包边界与参考曲线，适合任意 X-Y-Z 工程数据的 2D / 3D 可视化。
        </p>
      </div>
    </div>
  {/if}
</div>
