<script lang="ts">
  import { untrack } from 'svelte';
  import type { Grid, InterpOptions } from '$lib/api/types';

  let {
    options,
    onApply,
    grid = null,
    busy = false,
    error = '',
  }: {
    options: InterpOptions;
    onApply: (next: InterpOptions) => void;
    grid?: Grid | null;
    busy?: boolean;
    error?: string;
  } = $props();

  let draft = $state<InterpOptions>(untrack(() => ({ ...options })));

  $effect(() => {
    draft = { ...options };
  });

  let dirty = $derived(
    draft.nx !== options.nx ||
      draft.ny !== options.ny ||
      draft.alignToTicks !== options.alignToTicks ||
      draft.xTick !== options.xTick ||
      draft.yTick !== options.yTick ||
      (draft.method ?? 'linear') !== (options.method ?? 'linear'),
  );

  const methods: Array<{ value: InterpOptions['method']; label: string; hint: string }> = [
    {
      value: 'linear',
      label: 'Linear · 三角剖分线性（默认）',
      hint: 'scirs2 griddata Linear（Delaunay）；稳定、无过冲，凸包外裁剪。',
    },
    {
      value: 'nearest',
      label: 'Nearest · 最近邻',
      hint: 'scirs2 griddata Nearest；块状分区，适合分类/离散等级数据。',
    },
    {
      value: 'cubic',
      label: 'Cubic · Clough-Tocher C1',
      hint: 'scirs2 griddata Cubic；2D 平滑插值，可能产生轻微过冲，凸包外裁剪。',
    },
    {
      value: 'rbf',
      label: 'RBF · 径向基（线性核）',
      hint: 'scirs2 griddata Rbf；适合较平滑曲面，点很多时会变慢。',
    },
    {
      value: 'rbfCubic',
      label: 'RBF Cubic · 三次核',
      hint: 'scirs2 griddata RbfCubic；更平滑但可能过冲；凸包外结果仍裁剪。',
    },
    {
      value: 'rbfThinPlate',
      label: 'RBF Thin Plate · 薄板样条',
      hint: 'scirs2 griddata RbfThinPlate（薄板样条）；平滑曲面常用，点很多时会变慢。',
    },
  ];

  let currentMethod = $derived(methods.find((item) => item.value === (draft.method ?? 'linear')) ?? methods[0]);

  let valid = $derived(
    Number.isInteger(draft.nx) &&
      draft.nx >= 100 &&
      draft.nx <= 1000 &&
      Number.isInteger(draft.ny) &&
      draft.ny >= 100 &&
      draft.ny <= 1000,
  );

  function update(patch: Partial<InterpOptions>) {
    draft = { ...draft, ...patch };
  }

  const presets = [
    { label: '轻量', nx: 200, ny: 140 },
    { label: '标准', nx: 300, ny: 180 },
    { label: '精细', nx: 500, ny: 300 },
  ];

  function numberValue(event: Event, fallback: number): number {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    return Number.isFinite(value) ? value : fallback;
  }

  let nanRatio = $derived.by(() => {
    if (!grid) return 0;
    const cells = grid.z.length;
    const nan = grid.z.filter((v) => v === null || Number.isNaN(v)).length;
    return cells === 0 ? 0 : nan / cells;
  });

  let zRange = $derived.by(() => {
    if (!grid) return null;
    let lo = Number.POSITIVE_INFINITY;
    let hi = Number.NEGATIVE_INFINITY;
    for (const value of grid.z) {
      if (value === null || Number.isNaN(value)) continue;
      lo = Math.min(lo, value);
      hi = Math.max(hi, value);
    }
    return Number.isFinite(lo) && Number.isFinite(hi) ? [lo, hi] : null;
  });
</script>

<section class="space-y-5">
  <header class="panel-heading">
    <div>
      <p class="eyebrow">Grid · 插值网格</p>
      <h2 class="panel-title mt-1">网格化插值</h2>
      <p class="panel-desc">修改参数后点击“重绘”才重算；默认 300 × 180，兼顾速度与边界精度。</p>
    </div>
    <span class="chip">01</span>
  </header>

  <div class="grid gap-4">
    <div>
      <div class="mb-2 flex items-center justify-between">
        <span class="field-label mb-0">快速预设</span>
        <span class="text-[10px] text-muted-foreground">仅填入草稿，仍需点击重绘</span>
      </div>
      <div class="grid grid-cols-3 gap-2">
        {#each presets as preset}
          <button
            class="rounded-lg border px-2 py-2 text-center transition-all {draft.nx === preset.nx && draft.ny === preset.ny
              ? 'border-primary bg-primary/10 text-primary'
              : 'border-border bg-background hover:border-input'}"
            onclick={() => update({ nx: preset.nx, ny: preset.ny })}
          >
            <span class="block text-xs font-semibold">{preset.label}</span>
            <span class="mt-0.5 block font-mono text-[10px] opacity-65">{preset.nx}×{preset.ny}</span>
          </button>
        {/each}
      </div>
    </div>

    <div>
      <label class="field-label" for="grid-method">插值方法（scirs2 griddata）</label>
      <select
        id="grid-method"
        class="field-input px-2.5"
        value={draft.method ?? 'linear'}
        onchange={(e) => update({ method: (e.currentTarget as HTMLSelectElement).value as InterpOptions['method'] })}
      >
        {#each methods as item}
          <option value={item.value}>{item.label}</option>
        {/each}
      </select>
      <p class="mt-1.5 text-[11px] leading-5 text-muted-foreground">{currentMethod.hint}</p>
    </div>

    <div class="grid grid-cols-2 gap-3">
      <div>
        <label class="field-label" for="grid-nx">列数 nx</label>
        <input id="grid-nx" type="number" min="100" max="1000" class="field-input font-mono" value={draft.nx} oninput={(e) => update({ nx: numberValue(e, 100) })} />
      </div>
      <div>
        <label class="field-label" for="grid-ny">行数 ny</label>
        <input id="grid-ny" type="number" min="100" max="1000" class="field-input font-mono" value={draft.ny} oninput={(e) => update({ ny: numberValue(e, 100) })} />
      </div>
    </div>

    <div class="rounded-xl border border-border bg-muted/25 p-3.5">
      <label class="flex items-center gap-2.5 text-sm">
        <input type="checkbox" checked={draft.alignToTicks} onchange={(e) => update({ alignToTicks: (e.currentTarget as HTMLInputElement).checked })} />
        <span>网格对齐坐标刻度</span>
      </label>
      {#if draft.alignToTicks}
        <div class="mt-3 grid grid-cols-2 gap-3 border-t border-border pt-3">
          <div>
            <label class="field-label" for="x-tick">X 刻度间隔</label>
            <input id="x-tick" type="number" min="0" step="any" class="field-input font-mono" value={draft.xTick ?? ''} oninput={(e) => update({ xTick: numberValue(e, 0) })} />
          </div>
          <div>
            <label class="field-label" for="y-tick">Y 刻度间隔</label>
            <input id="y-tick" type="number" min="0" step="any" class="field-input font-mono" value={draft.yTick ?? ''} oninput={(e) => update({ yTick: numberValue(e, 0) })} />
          </div>
        </div>
      {/if}
    </div>

    <div class="flex items-start gap-3">
      <button
        class="btn-primary px-4 py-2.5 disabled:shadow-none"
        disabled={!dirty || !valid || busy}
        onclick={() => onApply({ ...draft })}
      >{busy ? '重绘中…' : '重绘'}</button>
      {#if dirty}
        <span class="pt-2 text-[11px] leading-4 text-muted-foreground">{valid ? '参数已修改，点击重绘生效。' : '行列数必须是 100–1000 的整数。'}</span>
      {:else}
        <span class="pt-2 text-[11px] leading-4 text-muted-foreground">当前已应用 {options.nx} × {options.ny} 网格。</span>
      {/if}
    </div>

    {#if busy}
      <div class="space-y-2 rounded-xl border border-border p-3" aria-label="正在重算网格">
        <div class="h-3 w-3/4 animate-pulse rounded bg-muted"></div>
        <div class="h-3 w-1/2 animate-pulse rounded bg-muted"></div>
      </div>
    {/if}
    {#if error}
      <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{error}</p>
    {/if}
    {#if grid}
      <div class="rounded-xl border border-border bg-muted/30 p-3.5">
        <div class="flex items-center justify-between">
          <span class="text-xs font-semibold">当前网格</span>
          <span class="chip-accent font-mono">{grid.nx} × {grid.ny}</span>
        </div>
        <div class="mt-2.5 grid grid-cols-2 gap-2 text-[11px] text-muted-foreground">
          <div class="rounded-lg bg-background/80 px-2.5 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] opacity-70">X 范围</div>
            <div class="mt-0.5 font-mono text-foreground/80">{grid.x[0]?.toFixed(1)} – {grid.x.at(-1)?.toFixed(1)}</div>
          </div>
          <div class="rounded-lg bg-background/80 px-2.5 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] opacity-70">Y 范围</div>
            <div class="mt-0.5 font-mono text-foreground/80">{grid.y[0]?.toFixed(2)} – {grid.y.at(-1)?.toFixed(2)}</div>
          </div>
          <div class="rounded-lg bg-background/80 px-2.5 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] opacity-70">掩码</div>
            <div class="mt-0.5 font-mono text-foreground/80">NaN {(nanRatio * 100).toFixed(1)}%</div>
          </div>
          <div class="rounded-lg bg-background/80 px-2.5 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] opacity-70">Z 范围</div>
            <div class="mt-0.5 font-mono text-foreground/80">{#if zRange}{zRange[0].toFixed(1)} – {zRange[1].toFixed(1)}{:else}—{/if}</div>
          </div>
        </div>
      </div>
    {/if}
  </div>
</section>
