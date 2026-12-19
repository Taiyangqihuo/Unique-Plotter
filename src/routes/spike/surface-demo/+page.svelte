<script lang="ts">
  import MapPlot from '$lib/components/MapPlot.svelte';
  import type { MapPlotPayload, SurfacePayload, SurfaceKind } from '$lib/api/types';

  const nx = 30;
  const ny = 30;
  const x = Array.from({ length: nx }, (_, i) => 800 + i * (5200 / (nx - 1)));
  const y = Array.from({ length: ny }, (_, j) => 4 + j * (18 / (ny - 1)));
  const matrix: Array<Array<number | null>> = [];
  for (let row = 0; row < ny; row += 1) {
    const line: Array<number | null> = [];
    for (let col = 0; col < nx; col += 1) {
      const u = (col - (nx - 1) / 2) / (nx / 2);
      const v = (row - (ny - 1) / 2) / (ny / 2);
      line.push(u * u + v * v <= 0.92 ? Number((218 - 22 * Math.exp(-(u * u + v * v) * 2) + 10 * u - 6 * v).toFixed(3)) : null);
    }
    matrix.push(line);
  }
  const levels = [190, 200, 210, 220, 230];
  const colorscale: Array<[number, string]> = [
    [0, '#440154'], [0.25, '#31688e'], [0.5, '#35b779'], [0.75, '#fde725'], [1, '#f8953f'],
  ];
  const gridZ = matrix.flat();

  const payload: MapPlotPayload = {
    grid: { x, y, z: gridZ, nx, ny },
    hull: [],
    levels,
    bands: [],
    colorscale,
    paletteNames: ['viridis'],
    fillEnabled: true,
    showColorLegend: true,
    reverse: false,
    labelShadow: false,
    labelFormat: '.0f',
    line: { color: '#2b2b2b', width: 1, smoothing: 0 },
    wotLine: [],
    wotLabels: [],
    zmin: 190,
    zmax: 230,
    xName: 'N', xUnit: 'rpm', yName: 'PME', yUnit: 'bar', zName: 'BEFF', zUnit: 'g/kWh',
  };

  let kind = $state<SurfaceKind>('colorGradient');
  const surface = $derived<SurfacePayload>({
    x,
    y,
    z: matrix,
    colorscale,
    kind,
    color: '#3b82f6',
    barWidthPct: 0.8,
    showSpikes: false,
    reverse: false,
    zmin: 190,
    zmax: 230,
  });
</script>

<svelte:head><title>3D 曲面渲染验证</title></svelte:head>

<main class="min-h-screen bg-muted/20 p-6">
  <div class="mx-auto max-w-[1400px] space-y-3">
    <header class="flex items-center justify-between rounded-xl border border-border bg-background p-4">
      <div>
        <h1 class="text-lg font-semibold">3D 曲面渲染验证</h1>
        <p class="text-sm text-muted-foreground">当前样式：{kind}</p>
      </div>
      <div class="flex gap-2">
        <button class="rounded border border-input px-3 py-2 text-sm" onclick={() => (kind = 'colorGradient')}>Color Gradient</button>
        <button class="rounded border border-input px-3 py-2 text-sm" onclick={() => (kind = 'bargraphColor')}>Bargraph</button>
        <button class="rounded border border-input px-3 py-2 text-sm" onclick={() => (kind = 'spikes')}>Spikes</button>
      </div>
    </header>
    <div class="h-[760px] rounded-xl border border-border bg-background p-3">
      <MapPlot {payload} {surface} viewMode="3d" />
    </div>
  </div>
</main>
