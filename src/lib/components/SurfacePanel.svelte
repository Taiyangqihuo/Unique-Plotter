<script lang="ts">
  import type { SurfaceKind, SurfaceStyle } from '$lib/api/types';

  let { style = $bindable<SurfaceStyle>() }: { style: SurfaceStyle } = $props();

  const kinds: Array<{ value: SurfaceKind; label: string }> = [
    { value: 'gridNoHiddenLineRemoval', label: 'Grid without Hidden Line Removal' },
    { value: 'solidColor', label: 'Surface in a Solid Color' },
    { value: 'colorGradient', label: 'Surface with Color Gradient' },
    { value: 'spikes', label: 'Spikes' },
    { value: 'bargraphSolid', label: 'Bargraph（纯色）' },
    { value: 'bargraphColor', label: 'Bargraph（按 z 着色）' },
    { value: 'gridAndIsolines', label: 'Grid and Isolines' },
  ];
</script>

<section class="space-y-5">
  <header class="panel-heading">
    <div>
      <p class="eyebrow">Surface · 三维曲面</p>
      <h2 class="panel-title mt-1">3D 曲面</h2>
      <p class="panel-desc">使用 Ctrl+2 / Ctrl+3 在 2D 与 3D 间切换。</p>
    </div>
    <span class="chip">3D</span>
  </header>

  <div>
    <label class="field-label" for="surface-kind">样式</label>
    <select id="surface-kind" class="field-input px-2.5" bind:value={style.kind}>
      {#each kinds as kind}
        <option value={kind.value}>{kind.label}</option>
      {/each}
    </select>
  </div>

  <div class="flex items-center justify-between rounded-xl border border-border bg-muted/25 px-3.5 py-3 text-xs font-medium">
    <span>纯色</span>
    <input type="color" class="h-8 w-14 rounded-lg border border-input bg-background p-0.5" bind:value={style.color} />
  </div>

  <label class="block text-xs font-medium">
    <span class="flex justify-between"><span>Bar 宽度</span><span class="font-mono text-muted-foreground">{(style.barWidthPct * 100).toFixed(0)}%</span></span>
    <input type="range" min="0.2" max="1" step="0.05" class="mt-1 w-full" bind:value={style.barWidthPct} />
  </label>

  <div class="grid gap-2.5 rounded-xl border border-border bg-muted/25 p-3.5 text-xs">
    <label class="flex items-center gap-2.5"><input type="checkbox" bind:checked={style.showSpikes} />显示 Spikes</label>
    <label class="flex items-center gap-2.5"><input type="checkbox" bind:checked={style.reverse} />反转色阶（Reverse）</label>
  </div>
</section>
