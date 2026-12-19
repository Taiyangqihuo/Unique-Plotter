<script lang="ts">
  import type { ColorBand } from '$lib/api/types';

  let {
    palette = $bindable('viridis'),
    paletteNames = [],
    bands = [],
    reverse = $bindable(false),
    fillEnabled = $bindable(true),
    showColorLegend = $bindable(true),
    onBandColorChange,
    onRedistribute,
  }: {
    palette: string;
    paletteNames: string[];
    bands: ColorBand[];
    reverse: boolean;
    fillEnabled: boolean;
    showColorLegend: boolean;
    onBandColorChange: (index: number, color: string) => void;
    onRedistribute: () => void;
  } = $props();

  let selected = $state(0);
  let currentColor = $derived(bands[selected]?.color ?? '#000000');
</script>

<section class="space-y-5">
  <header class="panel-heading">
    <div>
      <p class="eyebrow">Palette · 色阶</p>
      <h2 class="panel-title mt-1">分色填充与色阶</h2>
      <p class="panel-desc">色块为纯色硬边，颜色图例由 Plotly colorbar 生成。</p>
    </div>
    <span class="chip">{palette}</span>
  </header>

  <div>
    <label class="field-label" for="palette">色表</label>
    <select id="palette" class="field-input px-2.5" bind:value={palette}>
      {#each paletteNames as name}
        <option value={name}>{name}</option>
      {/each}
    </select>
  </div>

  <div class="grid gap-2.5 rounded-xl border border-border bg-muted/25 p-3.5 text-xs">
    <label class="flex items-center gap-2.5"><input type="checkbox" bind:checked={fillEnabled} />等值线之间填色</label>
    <label class="flex items-center gap-2.5" class:opacity-45={!fillEnabled}><input type="checkbox" bind:checked={showColorLegend} disabled={!fillEnabled} />显示颜色图例</label>
    <label class="flex items-center gap-2.5"><input type="checkbox" bind:checked={reverse} />反转色阶（Reverse）</label>
  </div>

  <div>
    <div class="field-label">色带预览</div>
    <div class="flex overflow-hidden rounded-lg border border-border shadow-inner" style="height: 42px">
      {#each bands as band, i}
        <button
          class="relative h-full flex-1 border-r border-white/40 last:border-r-0"
          class:ring-2={selected === i}
          class:ring-inset={selected === i}
          class:ring-foreground={selected === i}
          style={`background:${band.color}`}
          title={`${band.lo.toFixed(1)} – ${band.hi.toFixed(1)}`}
          aria-label={`选择第 ${i + 1} 个色带`}
          onclick={() => (selected = i)}
        ></button>
      {:else}
        <div class="h-full w-full bg-muted"></div>
      {/each}
    </div>
  </div>

  {#if bands.length > 0}
    <div class="flex items-center justify-between rounded-xl border border-border p-3.5">
      <div>
        <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-muted-foreground">色带 {selected + 1}</div>
        <div class="mt-1 font-mono text-xs text-foreground/85">
          {bands[selected].lo.toFixed(1)} – {bands[selected].hi.toFixed(1)}
        </div>
      </div>
      <input
        type="color"
        class="h-9 w-14 rounded-lg border border-input bg-background p-0.5"
        value={currentColor}
        oninput={(e) => onBandColorChange(selected, (e.currentTarget as HTMLInputElement).value)}
      />
    </div>
  {/if}

  <button
    class="btn-secondary w-full"
    onclick={onRedistribute}
  >按当前等值线数量重新分配颜色</button>
</section>
