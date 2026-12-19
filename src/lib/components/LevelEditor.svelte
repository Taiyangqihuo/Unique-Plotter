<script lang="ts">
  import type { AutoMode, Connection } from '$lib/api/types';

  let {
    expression = $bindable('100,10,130'),
    autoMode = $bindable<AutoMode>('manual'),
    autoCount = $bindable(10),
    levels = [],
    labelDecimals = $bindable(1),
    labelExponential = $bindable(false),
    labelShadow = $bindable(false),
    lineColor = $bindable('#2b2b2b'),
    lineWidth = $bindable(1),
    lineSmoothing = $bindable(0),
    connection = $bindable<Connection>('polygon'),
    showScatter = $bindable(false),
    showExtremes = $bindable(false),
    hasScatterPoints = false,
    busy = false,
  }: {
    expression: string;
    autoMode: AutoMode;
    autoCount: number;
    levels: number[];
    labelDecimals: number;
    labelExponential: boolean;
    labelShadow: boolean;
    lineColor: string;
    lineWidth: number;
    lineSmoothing: number;
    connection: Connection;
    showScatter?: boolean;
    showExtremes?: boolean;
    hasScatterPoints?: boolean;
    busy: boolean;
  } = $props();

  let selected = $state(-1);
  let draft = $state('');
  const maxLevels = 99;

  const autoModes: Array<{ value: AutoMode; label: string }> = [
    { value: 'manual', label: '手动输入' },
    { value: 'standard', label: 'Standard（等距均布）' },
    { value: 'steps125', label: 'Steps 1,2,5' },
    { value: 'linear', label: 'Linear' },
  ];

  function joinLevels(values: number[]) {
    return values
      .slice()
      .sort((a, b) => a - b)
      .map((v) => Number(v.toFixed(10)).toString())
      .join(',');
  }

  function commitLevels(values: number[]) {
    expression = joinLevels(values);
    autoMode = 'manual';
    draft = '';
  }

  function insert() {
    const value = Number(draft);
    if (!Number.isFinite(value) || levels.length >= maxLevels) return;
    commitLevels([...levels, value]);
  }

  function change() {
    const value = Number(draft);
    if (!Number.isFinite(value) || selected < 0 || selected >= levels.length) return;
    const next = [...levels];
    next[selected] = value;
    commitLevels(next);
  }

  function remove() {
    if (selected < 0 || selected >= levels.length) return;
    commitLevels(levels.filter((_, i) => i !== selected));
    selected = -1;
  }
</script>

<section class="space-y-5">
  <header class="panel-heading">
    <div>
      <p class="eyebrow">Levels · 等值线</p>
      <h2 class="panel-title mt-1">等值线与标签</h2>
      <p class="panel-desc">支持 `100,10,130` 与任意逗号分隔数值；最多 99 条。</p>
    </div>
    <span class="chip">{levels.length} 条</span>
  </header>

  <div class="rounded-xl border border-border bg-muted/25 p-3.5">
    <div class="mb-2 flex items-center justify-between">
      <span class="text-xs font-semibold text-foreground">Map 叠加层</span>
      <span class="text-[10px] text-muted-foreground">Plotly scatter overlay</span>
    </div>
    <div class="grid gap-2 text-xs" class:opacity-55={!hasScatterPoints}>
      <label class="flex items-center gap-2.5">
        <input type="checkbox" bind:checked={showScatter} disabled={!hasScatterPoints} />
        显示实测散点（数据集原始点）
      </label>
      <label class="flex items-center gap-2.5">
        <input type="checkbox" bind:checked={showExtremes} disabled={!hasScatterPoints} />
        标记 Z 极值点（min / max）
      </label>
    </div>
    {#if !hasScatterPoints}
      <p class="mt-2 text-[10px] leading-4 text-muted-foreground">派生图件不由原始散点直接生成，叠加层不可用；切回原始图即可。</p>
    {/if}
  </div>

  <div>
    <label class="field-label" for="level-expression">等值线数值</label>
    <input
      id="level-expression"
      class="field-input font-mono"
      bind:value={expression}
      disabled={autoMode !== 'manual'}
    />
  </div>

  <div class="grid grid-cols-2 gap-3">
    <div>
      <label class="field-label" for="auto-mode">Autoscale</label>
      <select id="auto-mode" class="field-input px-2.5" bind:value={autoMode}>
        {#each autoModes as item}
          <option value={item.value}>{item.label}</option>
        {/each}
      </select>
    </div>
    <div>
      <label class="field-label" for="auto-count">分级数量</label>
      <input id="auto-count" type="number" min="1" max="99" class="field-input font-mono" bind:value={autoCount} disabled={autoMode === 'manual'} />
    </div>
  </div>

  <div class="overflow-hidden rounded-xl border border-border">
    <div class="flex items-center justify-between border-b border-border bg-muted/35 px-3 py-2.5">
      <span class="text-xs font-semibold">当前等值线</span>
      <span class="flex items-center gap-1.5 text-[10px] text-muted-foreground">
        <span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
        {busy ? '重绘中…' : '已同步'}
      </span>
    </div>
    <div class="max-h-44 overflow-y-auto p-1.5">
      {#each levels as level, i}
        <button
          class="flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-xs hover:bg-muted/70 {selected === i
            ? 'bg-primary/10 text-primary'
            : ''}"
          onclick={() => {
            selected = i;
            draft = level.toString();
          }}
        >
          <span class="flex items-center gap-2">
            <span class="w-4 text-right font-mono text-[10px] opacity-50">{i + 1}</span>
            <span class="font-mono font-medium">{level.toFixed(labelDecimals)}</span>
          </span>
          <span class="font-mono text-[10px] opacity-45">{level.toFixed(labelDecimals)}</span>
        </button>
      {:else}
        <p class="px-2 py-4 text-center text-xs text-muted-foreground">暂无等值线</p>
      {/each}
    </div>
  </div>

  <div class="grid grid-cols-[minmax(0,1fr)_auto_auto_auto] gap-1.5">
    <input class="rounded-lg border border-input bg-background px-2.5 py-1.5 text-xs" placeholder="新数值 / 选中值" bind:value={draft} />
    <button class="rounded-lg border border-border px-2 py-1.5 text-xs hover:bg-muted disabled:opacity-40" disabled={autoMode !== 'manual' || levels.length >= maxLevels} onclick={insert}>Insert</button>
    <button class="rounded-lg border border-border px-2 py-1.5 text-xs hover:bg-muted disabled:opacity-40" disabled={autoMode !== 'manual' || selected < 0} onclick={change}>Change</button>
    <button class="rounded-lg border border-border px-2 py-1.5 text-xs hover:bg-muted disabled:opacity-40" disabled={autoMode !== 'manual' || selected < 0} onclick={remove}>Delete</button>
  </div>
  {#if levels.length >= maxLevels}
    <p class="text-sm text-amber-700 dark:text-amber-300">已达到 99 条上限，无法继续 Insert。</p>
  {/if}

  <details class="rounded-xl border border-border bg-muted/20 p-3.5" open>
    <summary class="cursor-pointer text-xs font-semibold">标签与线条外观</summary>
    <div class="mt-3 grid gap-3">
      <label class="flex items-center justify-between text-sm">
        <span>小数位</span>
        <input type="number" min="0" max="6" class="w-20 rounded-md border border-input bg-background px-2 py-1" bind:value={labelDecimals} />
      </label>
      <label class="flex items-center gap-2 text-sm"><input type="checkbox" bind:checked={labelExponential} />指数格式</label>
      <label class="flex items-center gap-2 text-sm"><input type="checkbox" bind:checked={labelShadow} />带框标签（Plotly shadow 近似）</label>
      <label class="flex items-center justify-between text-sm">
        <span>线色</span>
        <input type="color" class="h-8 w-14 rounded border border-input bg-background" bind:value={lineColor} />
      </label>
      <label class="flex items-center justify-between text-sm">
        <span>线宽</span>
        <input type="number" min="0" max="5" step="0.5" class="w-20 rounded-md border border-input bg-background px-2 py-1" bind:value={lineWidth} />
      </label>
      <label class="block text-sm">
        <span class="flex justify-between"><span>平滑</span><span>{lineSmoothing.toFixed(1)}</span></span>
        <input type="range" min="0" max="1.3" step="0.1" class="w-full" bind:value={lineSmoothing} />
      </label>
      <label class="flex items-center justify-between text-sm">
        <span>连线方式</span>
        <select class="rounded-md border border-input bg-background px-2 py-1" bind:value={connection}>
          <option value="polygon">Polygon</option>
          <option value="spline">Spline</option>
        </select>
      </label>
    </div>
  </details>
</section>
