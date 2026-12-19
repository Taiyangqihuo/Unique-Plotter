<script lang="ts">
  import MapPlot from '$lib/components/MapPlot.svelte';
  import type { ColorBand, ColorStop, MapPlotPayload } from '$lib/api/types';

  const nx = 30;
  const ny = 30;
  const x = Array.from({ length: nx }, (_, i) => 800 + i * (5200 / (nx - 1)));
  const y = Array.from({ length: ny }, (_, j) => 4 + j * (18 / (ny - 1)));
  const raw: number[] = [];
  for (let row = 0; row < ny; row += 1) {
    for (let col = 0; col < nx; col += 1) {
      const u = (col - (nx - 1) / 2) / (nx / 2);
      const v = (row - (ny - 1) / 2) / (ny / 2);
      const inside = u * u + v * v <= 0.92;
      const value = 218 - 22 * Math.exp(-(u * u + v * v) * 2) + 10 * u - 6 * v;
      raw.push(inside ? Number(value.toFixed(3)) : Number.NaN);
    }
  }
  const finite = raw.filter((v) => Number.isFinite(v));
  const zmin = Math.min(...finite);
  const zmax = Math.max(...finite);
  const gridZ: Array<number | null> = raw.map((v) => (Number.isFinite(v) ? v : null));

  const palette = ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725', '#f8953f', '#b63679', '#721f81'];

  let nonEquidistant = $state(false);

  const payload = $derived.by<MapPlotPayload>(() => {
    const levels = nonEquidistant
      ? [190, 197, 205, 214, 224, 234]
      : [190, 5, 230].flatMap((_, i, arr) => {
          if (i === 0) return [190];
          if (i === 1) return [];
          return Array.from({ length: 9 }, (_, k) => 190 + k * 5);
        });
    const bands: ColorBand[] = Array.from({ length: levels.length + 1 }, (_, i) => ({
      lo: i === 0 ? zmin : levels[i - 1],
      hi: i === levels.length ? zmax : levels[i],
      color: palette[i % palette.length],
    }));
    const position = (v: number) => Math.max(0, Math.min(1, (v - zmin) / (zmax - zmin)));
    const stops: ColorStop[] = [[0, bands[0].color]];
    levels.forEach((level, i) => {
      const t = position(level);
      stops.push([Math.max(0, t - 1e-6), bands[i].color]);
      stops.push([Math.min(1, t + 1e-6), bands[i + 1].color]);
    });
    stops.push([1, bands[bands.length - 1].color]);
    return {
      grid: { x, y, z: gridZ, nx, ny },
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
      wotLine: [],
      wotLabels: [],
      zmin,
      zmax,
      xName: 'N',
      xUnit: 'rpm',
      yName: 'PME',
      yUnit: 'bar',
      zName: 'BEFF',
      zUnit: 'g/kWh',
    };
  });
</script>

<svelte:head>
  <title>MapPlot 渲染验证</title>
</svelte:head>

<main class="min-h-screen bg-muted/20 p-6">
  <div class="mx-auto max-w-[1400px] space-y-4">
    <header class="flex items-center justify-between rounded-xl border border-border bg-background p-4">
      <div>
        <h1 class="text-lg font-semibold">MapPlot 渲染验证</h1>
        <p class="text-sm text-muted-foreground">
          {nonEquidistant ? '非等距：单条 contour value 数组' : '等距：单条 contour levels'}
        </p>
      </div>
      <button
        class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground"
        onclick={() => (nonEquidistant = !nonEquidistant)}
      >切换到{nonEquidistant ? '等距' : '非等距'}</button>
    </header>
    <div class="h-[700px] rounded-xl border border-border bg-background p-3 shadow-sm">
      <MapPlot {payload} />
    </div>
  </div>
</main>
