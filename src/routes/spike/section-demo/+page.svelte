<script lang="ts">
  import SectionPlot from '$lib/components/SectionPlot.svelte';
  import type { Series } from '$lib/api/types';

  const series: Series[] = [20, 60, 100].map((v) => ({
    name: `y=${v}`,
    x: Array.from({ length: 30 }, (_, i) => 800 + i * 180),
    y: Array.from({ length: 30 }, (_, i) => 205 - 8 * Math.exp(-Math.pow((i - 15) / 6, 2)) + (v - 60) * 0.12 + Math.sin(i / 4)),
    labels: Array(30).fill(null),
  }));
  const curve: Series = {
    name: 'arc–z',
    x: Array.from({ length: 200 }, (_, i) => (i / 199) * 6000),
    y: Array.from({ length: 200 }, (_, i) => 200 + 12 * Math.sin((Math.PI * i) / 199) - 6 * Math.cos((2 * Math.PI * i) / 199)),
    labels: Array(200).fill(null),
  };
</script>

<svelte:head><title>截面绘制验证</title></svelte:head>

<main class="min-h-screen bg-muted/20 p-6">
  <div class="mx-auto max-w-[1400px] space-y-3">
    <header class="rounded-xl border border-border bg-background p-4">
      <h1 class="text-lg font-semibold">截面绘制验证</h1>
      <p class="text-sm text-muted-foreground">上方 3 条常数截面，下方 200 点曲线截面。</p>
    </header>
    <div class="h-[360px] rounded-xl border border-border bg-background p-3"><SectionPlot series={series} /></div>
    <div class="h-[360px] rounded-xl border border-border bg-background p-3"><SectionPlot series={[curve]} /></div>
  </div>
</main>
