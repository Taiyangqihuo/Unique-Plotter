<script lang="ts">
  import MapPlot from '$lib/components/MapPlot.svelte';
  import WotPlot from '$lib/components/WotPlot.svelte';
  import type { ColorBand, ColorStop, MapPlotPayload, Series } from '$lib/api/types';

  const nx = 30;
  const ny = 30;
  const x = Array.from({ length: nx }, (_, i) => 800 + i * (5200 / (nx - 1)));
  const y = Array.from({ length: ny }, (_, j) => 4 + j * (18 / (ny - 1)));
  const raw: Array<number | null> = [];
  for (let row = 0; row < ny; row += 1) {
    for (let col = 0; col < nx; col += 1) {
      const u = (col - (nx - 1) / 2) / (nx / 2);
      const v = (row - (ny - 1) / 2) / (ny / 2);
      const inside = u * u + v * v <= 0.92;
      raw.push(inside ? Number((218 - 22 * Math.exp(-(u * u + v * v) * 2) + 10 * u - 6 * v).toFixed(3)) : null);
    }
  }
  const finite = raw.filter((v): v is number => typeof v === 'number');
  const zmin = Math.min(...finite);
  const zmax = Math.max(...finite);

  const wotPoints = Array.from({ length: 9 }, (_, i) => ({
    x: 800 + (5200 * i) / 8,
    y: 13 + 9 * Math.sin((Math.PI * i) / 8),
    label: i === 0 ? 'A' : i === 4 ? 'V' : i === 8 ? 'E' : '',
  }));
  const wotLine: Array<[number, number]> = wotPoints.map((p) => [p.x, p.y]);
  const wotLabels = wotPoints.map((p) => p.label || null);

  const levels = [190, 200, 210, 220, 230];
  const palette = ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725', '#f8953f'];
  const bands: ColorBand[] = Array.from({ length: levels.length + 1 }, (_, i) => ({
    lo: i === 0 ? zmin : levels[i - 1],
    hi: i === levels.length ? zmax : levels[i],
    color: palette[i],
  }));
  const position = (v: number) => Math.max(0, Math.min(1, (v - zmin) / (zmax - zmin)));
  const stops: ColorStop[] = [[0, bands[0].color]];
  levels.forEach((level, i) => {
    const t = position(level);
    stops.push([Math.max(0, t - 1e-6), bands[i].color]);
    stops.push([Math.min(1, t + 1e-6), bands[i + 1].color]);
  });
  stops.push([1, bands[bands.length - 1].color]);

  const payload: MapPlotPayload = {
    grid: { x, y, z: raw, nx, ny },
    hull: [],
    levels,
    bands,
    colorscale: stops,
    paletteNames: ['viridis'],
    fillEnabled: true,
    showColorLegend: true,
    reverse: false,
    labelShadow: true,
    labelFormat: '.0f',
    line: { color: '#2b2b2b', width: 1, smoothing: 0 },
    wotLine,
    wotLabels,
    zmin,
    zmax,
    xName: 'N',
    xUnit: 'rpm',
    yName: 'PME',
    yUnit: 'bar',
    zName: 'BEFF',
    zUnit: 'g/kWh',
  };

  const series: Series = {
    name: 'WOT',
    x: wotLine.map((p) => p[0]),
    y: wotLine.map((p) => p[1]),
    labels: wotLabels,
  };
</script>

<svelte:head>
  <title>WOT 叠加与全负荷线验证</title>
</svelte:head>

<main class="min-h-screen bg-muted/20 p-6">
  <div class="mx-auto max-w-[1400px] space-y-3">
    <header class="rounded-xl border border-border bg-background p-4">
      <h1 class="text-lg font-semibold">WOT 叠加与全负荷线验证</h1>
      <p class="text-sm text-muted-foreground">上方地图含 A/V/E 北线叠加，下方为 2D 全负荷线。</p>
    </header>
    <div class="overflow-hidden rounded-xl border border-border bg-background shadow-sm" style="height: 880px; display: grid; grid-template-rows: 70% 6px minmax(0, 1fr);">
      <div class="min-h-0 p-3"><MapPlot {payload} /></div>
      <div class="bg-muted"></div>
      <div class="min-h-0 border-t border-border p-3"><WotPlot {series} /></div>
    </div>
  </div>
</main>
