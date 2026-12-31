<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Plotly from 'plotly.js-dist-min';
  import type {
    ContourLineDash,
    MapPlotPayload,
    OverlayCurve,
    SurfacePayload,
  } from '$lib/api/types';

  const plotly = Plotly as any;


  let {
    payload,
    surface = null,
    viewMode = '2d',
    contourDash = 'solid',
    contourShowLabels = true,
    contourLabelSize = 11,
    renderMaxDim = 180,
    pathMode = false,
    loading = false,
    active = true,
    scatterPoints = [],
    showScatter = false,
    showExtremes = false,
    overlayPoints = [],
    showOverlay = false,
    overlayMode = 'scatter',
    overlayLabels = false,
    overlayLegend = false,
    overlayCurves = [],
    showCurves = false,
    onPathClick,
    onPathEnd,
  }: {
    payload: MapPlotPayload | null;
    surface?: SurfacePayload | null;
    viewMode?: '2d' | '3d';
    contourDash?: ContourLineDash;
    contourShowLabels?: boolean;
    contourLabelSize?: number;
    /** 2D 显示网格最大维度；0 表示原始网格不降采样。 */
    renderMaxDim?: number;
    pathMode?: boolean;
    loading?: boolean;
    active?: boolean;
    scatterPoints?: Array<{ x: number; y: number; z: number }>;
    showScatter?: boolean;
    showExtremes?: boolean;
    overlayPoints?: Array<{ x: number; y: number; size: number | null; label: string | null }>;
    showOverlay?: boolean;
    overlayMode?: 'scatter' | 'bubble';
    overlayLabels?: boolean;
    overlayLegend?: boolean;
    overlayCurves?: OverlayCurve[];
    showCurves?: boolean;
    onPathClick?: (x: number, y: number) => void;
    onPathEnd?: () => void;
  } = $props();

  let container = $state<HTMLDivElement | null>(null);
  let mounted = $state(false);
  let hoverSuppressed = false;
  let activeNow = true;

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

  function renderGrid(value: MapPlotPayload) {
    const grid = value.grid;
    const factor = renderMaxDim > 0 ? Math.min(1, renderMaxDim / Math.max(grid.nx, grid.ny)) : 1;
    const axisIndices = (size: number) => {
      if (factor >= 1) return Array.from({ length: size }, (_, index) => index);
      const count = Math.max(2, Math.round(size * factor));
      return Array.from({ length: count }, (_, k) =>
        Math.round((k * (size - 1)) / (count - 1)),
      );
    };
    const cols = axisIndices(grid.nx);
    const rows = axisIndices(grid.ny);
    const z = rows.map((row) =>
      cols.map((col) => {
        const cell = grid.z[row * grid.nx + col];
        return cell === null || Number.isNaN(cell) ? null : cell;
      }),
    );
    return {
      x: cols.map((col) => grid.x[col]),
      y: rows.map((row) => grid.y[row]),
      z,
    };
  }

  function labelFont(value: MapPlotPayload) {
    const size = Number.isFinite(contourLabelSize)
      ? Math.min(24, Math.max(6, Math.round(contourLabelSize)))
      : 11;
    return {
      size,
      color: value.line.color,
      ...(value.labelShadow ? { shadow: 'auto' } : {}),
    };
  }

  function colorbar(value: MapPlotPayload) {
    const bands = value.bands.filter((band) => band.hi > band.lo);
    return {
      tickmode: 'array',
      tickvals: bands.slice(0, -1).map((band) => band.hi),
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

  function common(value: MapPlotPayload, grid: ReturnType<typeof renderGrid>) {
    return {
      x: grid.x,
      y: grid.y,
      z: grid.z,
      type: 'contour',
      autocontour: false,
      connectgaps: false,
      hoverongaps: false,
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
    if (points.length > 0) {
      let min = points[0];
      let max = points[0];
      for (const point of points) {
        if (point.z < min.z) min = point;
        if (point.z > max.z) max = point;
      }
      return { min, max };
    }
    if (payload?.grid) {
      const grid = payload.grid;
      let min: { x: number; y: number; z: number } | null = null;
      let max: { x: number; y: number; z: number } | null = null;
      for (let row = 0; row < grid.ny; row += 1) {
        for (let col = 0; col < grid.nx; col += 1) {
          const z = grid.z[row * grid.nx + col];
          if (typeof z !== 'number' || !Number.isFinite(z)) continue;
          const point = { x: grid.x[col], y: grid.y[row], z };
          if (!min || z < min.z) min = point;
          if (!max || z > max.z) max = point;
        }
      }
      if (min && max) return { min, max };
    }
    return null;
  }

  function finiteOverlayPoints() {
    return overlayPoints.filter(
      (point) => Number.isFinite(point.x) && Number.isFinite(point.y),
    );
  }

  function overlayBubbleSizes(points: Array<{ size: number | null }>) {
    const values = points
      .map((point) => point.size)
      .filter((value): value is number => value !== null && Number.isFinite(value));
    if (values.length === 0) return points.map(() => 12);
    const lo = Math.min(...values);
    const hi = Math.max(...values);
    if (hi - lo < 1e-12) return points.map(() => 14);
    return points.map((point) =>
      point.size !== null && Number.isFinite(point.size)
        ? 6 + ((point.size - lo) / (hi - lo)) * 22
        : 8,
    );
  }

  function externalOverlayTraces2D(value: MapPlotPayload): any[] {
    if (!showOverlay) return [];
    const points = finiteOverlayPoints();
    if (points.length === 0) return [];
    const dark = isDark();
    const bubble = overlayMode === 'bubble';
    const detailText = points.map((point) => {
      const parts: string[] = [];
      if (point.label) parts.push(`标签: ${point.label}`);
      if (point.size !== null && Number.isFinite(point.size)) {
        parts.push(`尺寸: ${Number(point.size.toPrecision(5))}`);
      }
      return parts.length > 0 ? parts.join('<br>') : '实际落点';
    });
    const hovertemplate = overlayLabels
      ? `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>%{hovertext}<extra></extra>`
      : `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>%{text}<extra></extra>`;
    return [
      {
        type: 'scatter',
        mode: overlayLabels ? 'markers+text' : 'markers',
        name: '实际落点',
        x: points.map((point) => point.x),
        y: points.map((point) => point.y),
        marker: bubble
          ? {
              size: overlayBubbleSizes(points),
              sizemode: 'diameter',
              color: dark ? 'rgba(251, 113, 133, 0.55)' : 'rgba(225, 29, 72, 0.45)',
              line: { color: dark ? '#fecdd3' : '#9f1239', width: 1 },
            }
          : {
              size: 8,
              symbol: 'circle',
              color: '#e11d48',
              line: { color: dark ? '#0f1a2b' : '#ffffff', width: 1.2 },
            },
        text: overlayLabels ? points.map((point) => point.label ?? '') : detailText,
        ...(overlayLabels
          ? {
              hovertext: detailText,
              textposition: 'top center',
              textfont: { size: 10, color: dark ? '#fda4af' : '#be123c' },
            }
          : {}),
        hovertemplate,
        showlegend: overlayLegend,
        zorder: 140,
      },
    ];
  }

  function curveOverlayTraces2D(value: MapPlotPayload): any[] {
    if (!showCurves || overlayCurves.length === 0) return [];
    const dark = isDark();
    return overlayCurves.flatMap((curve) => {
      if (curve.visible === false) return [];
      const points = curve.points.filter(
        (point) => Number.isFinite(point.x) && Number.isFinite(point.y),
      );
      if (points.length < 2) return [];
      const labelMode = Boolean(curve.showLabels);
      const mode = curve.showMarkers
        ? labelMode
          ? 'lines+markers+text'
          : 'lines+markers'
        : labelMode
          ? 'lines+text'
          : 'lines';
      const hoverText = points.map((point) =>
        point.label ? `${curve.name} · ${point.label}` : curve.name,
      );
      const hovertemplate = labelMode
        ? `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>%{hovertext}<extra></extra>`
        : `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>%{text}<extra></extra>`;
      return [
        {
          type: 'scatter',
          mode,
          name: curve.name,
          x: points.map((point) => point.x),
          y: points.map((point) => point.y),
          line: {
            color: curve.color,
            width: curve.width,
            dash: curve.dash,
          },
          marker: {
            size: 5,
            color: curve.color,
            line: { color: dark ? '#0f1a2b' : '#ffffff', width: 1 },
          },
          text: labelMode ? points.map((point) => point.label ?? '') : hoverText,
          ...(labelMode
            ? {
                hovertext: hoverText,
                textposition: 'top center',
                textfont: { size: 10, color: curve.color },
              }
            : {}),
          hovertemplate,
          showlegend: overlayLegend,
          zorder: 145,
        },
      ];
    });
  }

  function overlayTraces2D(value: MapPlotPayload): any[] {
    const points = finiteScatterPoints();
    const dark = isDark();
    const traces: any[] = [];
    if (showScatter && points.length > 0) {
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

  function sampleGridZ(grid: MapPlotPayload['grid'], x: number, y: number): number | null {
    const { nx, ny, x: gx, y: gy, z } = grid;
    if (nx < 2 || ny < 2 || !Number.isFinite(x) || !Number.isFinite(y)) return null;
    if (x < gx[0] || x > gx[nx - 1] || y < gy[0] || y > gy[ny - 1]) return null;
    let lo = 0;
    let hi = nx - 1;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (gx[mid] <= x) lo = mid;
      else hi = mid;
    }
    const i = lo;
    let loY = 0;
    let hiY = ny - 1;
    while (hiY - loY > 1) {
      const mid = (loY + hiY) >> 1;
      if (gy[mid] <= y) loY = mid;
      else hiY = mid;
    }
    const j = loY;
    const z00 = z[j * nx + i];
    const z10 = z[j * nx + i + 1];
    const z01 = z[(j + 1) * nx + i];
    const z11 = z[(j + 1) * nx + i + 1];
    if (
      typeof z00 !== 'number' ||
      typeof z10 !== 'number' ||
      typeof z01 !== 'number' ||
      typeof z11 !== 'number' ||
      !Number.isFinite(z00) ||
      !Number.isFinite(z10) ||
      !Number.isFinite(z01) ||
      !Number.isFinite(z11)
    ) {
      return null;
    }
    const dx = gx[i + 1] - gx[i] || 1;
    const dy = gy[j + 1] - gy[j] || 1;
    const tx = (x - gx[i]) / dx;
    const ty = (y - gy[j]) / dy;
    const a = z00 * (1 - tx) + z10 * tx;
    const b = z01 * (1 - tx) + z11 * tx;
    return a * (1 - ty) + b * ty;
  }

  function externalOverlayTraces3D(value: MapPlotPayload): any[] {
    if (!showOverlay) return [];
    const points = finiteOverlayPoints();
    if (points.length === 0) return [];
    const samples: Array<{ x: number; y: number; z: number; size: number | null; label: string | null }> = [];
    for (const point of points) {
      const z = sampleGridZ(value.grid, point.x, point.y);
      if (z === null) continue;
      samples.push({ x: point.x, y: point.y, z, size: point.size, label: point.label });
    }
    if (samples.length === 0) return [];
    const dark = isDark();
    const bubble = overlayMode === 'bubble';
    const details = samples.map((point) => {
      const parts: string[] = [];
      if (point.label) parts.push(`标签: ${point.label}`);
      if (point.size !== null && Number.isFinite(point.size)) {
        parts.push(`尺寸: ${Number(point.size.toPrecision(5))}`);
      }
      return parts.length > 0 ? parts.join('<br>') : '实际落点';
    });
    return [
      {
        type: 'scatter3d',
        mode: overlayLabels ? 'markers+text' : 'markers',
        name: '实际落点',
        x: samples.map((point) => point.x),
        y: samples.map((point) => point.y),
        z: samples.map((point) => point.z),
        marker: bubble
          ? {
              size: overlayBubbleSizes(samples),
              sizemode: 'diameter',
              color: dark ? 'rgba(251, 113, 133, 0.55)' : 'rgba(225, 29, 72, 0.45)',
              line: { color: dark ? '#fecdd3' : '#9f1239', width: 1 },
            }
          : {
              size: 4,
              color: '#e11d48',
              line: { color: dark ? '#0f1a2b' : '#ffffff', width: 0.8 },
            },
        customdata: details,
        ...(overlayLabels
          ? {
              text: samples.map((point) => point.label ?? ''),
              textfont: { size: 10, color: dark ? '#fda4af' : '#be123c' },
            }
          : {}),
        hovertemplate: `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>${value.zName}: %{z:.5g}<br>%{customdata}<extra></extra>`,
        showlegend: overlayLegend,
      },
    ];
  }

  function curveOverlayTraces3D(value: MapPlotPayload): any[] {
    if (!showCurves || overlayCurves.length === 0) return [];
    return overlayCurves.flatMap((curve) => {
      if (curve.visible === false) return [];
      const samples: Array<{ x: number; y: number; z: number; label: string | null }> = [];
      for (const point of curve.points) {
        if (!Number.isFinite(point.x) || !Number.isFinite(point.y)) continue;
        const z = sampleGridZ(value.grid, point.x, point.y);
        if (z === null) continue;
        samples.push({ x: point.x, y: point.y, z, label: point.label });
      }
      if (samples.length < 2) return [];
      const labelMode = Boolean(curve.showLabels);
      const mode = curve.showMarkers
        ? labelMode
          ? 'lines+markers+text'
          : 'lines+markers'
        : labelMode
          ? 'lines+text'
          : 'lines';
      return [
        {
          type: 'scatter3d',
          mode,
          name: curve.name,
          x: samples.map((point) => point.x),
          y: samples.map((point) => point.y),
          z: samples.map((point) => point.z),
          line: { color: curve.color, width: Math.max(1, curve.width), dash: curve.dash },
          marker: { size: 3, color: curve.color },
          customdata: samples.map((point) =>
            point.label ? `${curve.name} · ${point.label}` : curve.name,
          ),
          ...(labelMode
            ? {
                text: samples.map((point) => point.label ?? ''),
                textfont: { size: 10, color: curve.color },
              }
            : {}),
          hovertemplate: `${value.xName}: %{x:.5g}<br>${value.yName}: %{y:.5g}<br>${value.zName}: %{z:.5g}<br>%{customdata}<extra></extra>`,
          showlegend: overlayLegend,
        },
      ];
    });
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

  function colorbarCarrier(value: MapPlotPayload): any[] {
    if (!value.fillEnabled || !value.showColorLegend || value.bands.length === 0) {
      return [];
    }
    return [
      {
        type: 'scatter',
        mode: 'markers',
        x: [null],
        y: [null],
        marker: {
          size: 0,
          color: [value.zmin],
          colorscale: value.colorscale,
          cmin: value.zmin,
          cmax: value.zmax,
          showscale: true,
          colorbar: colorbar(value),
        },
        hoverinfo: 'skip',
        showlegend: false,
      },
    ];
  }

  function arithmeticBandTraces(
    value: MapPlotPayload,
    bands: MapPlotPayload['bands'],
    stroke: any,
    grid: ReturnType<typeof renderGrid>,
  ): any[] | null {
    if (bands.length < 3) return null;
    const boundaries = bands.slice(0, -1).map((band) => band.hi);
    const diffs = boundaries.slice(1).map((boundary, i) => boundary - boundaries[i]);
    const step = diffs[0];
    if (!Number.isFinite(step) || step <= 0) return null;
    const tolerance = step * 1e-6;
    if (diffs.some((diff) => Math.abs(diff - step) > tolerance)) return null;

    const count = boundaries.length;
    const colors = bands.map((band) => band.color);
    return [
      {
        ...common(value, grid),
        // Plotly 在 levels 填充时按 j/N 均匀采样 colorscale；将 band 颜色放到这些位置即可精确分色。
        ...(value.fillEnabled
          ? { colorscale: colors.map((color, j) => [j / count, color]) }
          : {}),
        contours: {
          type: 'levels',
          start: boundaries[0],
          end: boundaries[boundaries.length - 1],
          size: step,
          coloring: value.fillEnabled ? 'fill' : 'lines',
          showlines: true,
          showlabels: contourShowLabels,
          labelfont: labelFont(value),
          labelformat: value.labelFormat,
        },
        line: stroke,
        showscale: false,
        showlegend: false,
      },
    ];
  }

  function bandContoursTraces(
    value: MapPlotPayload,
    grid: ReturnType<typeof renderGrid>,
  ): any[] {
    const bands = value.bands.filter((band) => band.hi > band.lo);
    if (bands.length === 0) return [];
    const stroke = {
      color: value.line.color,
      width: value.line.width,
      smoothing: value.line.smoothing,
      dash: contourDash,
    };
    const fast = arithmeticBandTraces(value, bands, stroke, grid);
    if (fast) return fast;
    if (!value.fillEnabled) {
      return bands.slice(0, -1).map((band) => ({
        ...common(value, grid),
        contours: {
          type: 'constraint',
          operation: '=',
          value: band.hi,
          coloring: 'lines',
          showlines: true,
          showlabels: contourShowLabels,
          labelfont: labelFont(value),
          labelformat: value.labelFormat,
        },
        line: stroke,
        showscale: false,
        showlegend: false,
      }));
    }

    // 非等距级别回退：constraint 的阈值层语义：op '<' 填充 z > value，op '>' 填充 z < value。
    // 先铺最高色带，再由高到低叠置下方色带；每层只画自己阈值的一条线并标一次标签。
    const traces: any[] = [];
    const top = bands[bands.length - 1];
    traces.push({
      ...common(value, grid),
      contours: {
        type: 'constraint',
        operation: '<',
        value: top.lo,
        coloring: 'fill',
        showlines: false,
        showlabels: false,
      },
      fillcolor: top.color,
      line: stroke,
      showscale: false,
      showlegend: false,
    });
    for (let i = bands.length - 2; i >= 0; i -= 1) {
      const band = bands[i];
      traces.push({
        ...common(value, grid),
        contours: {
          type: 'constraint',
          operation: '>',
          value: band.hi,
          coloring: 'fill',
          showlines: true,
          showlabels: contourShowLabels,
          labelfont: labelFont(value),
          labelformat: value.labelFormat,
        },
        fillcolor: band.color,
        line: stroke,
        showscale: false,
        showlegend: false,
      });
    }
    return traces;
  }

  function buildTraces(value: MapPlotPayload): any[] {
    const grid = renderGrid(value);
    return [
      ...bandContoursTraces(value, grid),
      ...colorbarCarrier(value),
      ...overlayTraces2D(value),
      ...externalOverlayTraces2D(value),
      ...curveOverlayTraces2D(value),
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
      ...externalOverlayTraces3D(value),
      ...curveOverlayTraces3D(value),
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
      showlegend: overlayLegend,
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
      margin: {
        l: 68,
        r: value.showColorLegend && value.fillEnabled ? 104 : 44,
        t: overlayLegend ? 44 : 20,
        b: 48,
      },
      ...(overlayLegend
        ? {
            legend: {
              orientation: 'h',
              x: 0,
              xanchor: 'left',
              y: 1.02,
              yanchor: 'bottom',
              bgcolor: 'rgba(0,0,0,0)',
              font: { size: 10, color: textColor },
            },
          }
        : {}),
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
      showlegend: overlayLegend,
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
      if (!activeNow || node.clientWidth <= 0 || node.clientHeight <= 0) return;
      if ((node as any).data || (node as any)._fullLayout) plotly.Plots.resize(node);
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
    void payload;
    void surface;
    void viewMode;
    void contourDash;
    void contourShowLabels;
    void contourLabelSize;
    void renderMaxDim;
    void scatterPoints;
    void showScatter;
    void showExtremes;
    void overlayPoints;
    void showOverlay;
    void overlayMode;
    void overlayLabels;
    void overlayLegend;
    void overlayCurves;
    void showCurves;
    void mounted;
    // 只订阅上方显式列出的顶层 props，避免 render 过程中把数万个坐标点注册为依赖。
    untrack(() => {
      void render();
    });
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
