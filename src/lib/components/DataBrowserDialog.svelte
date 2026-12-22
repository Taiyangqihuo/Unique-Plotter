<script lang="ts">
  import Database from '@lucide/svelte/icons/database';
  import X from '@lucide/svelte/icons/x';
  import type { WotMark, XyzDataset } from '$lib/api/types';

  let {
    open = $bindable(false),
    dataset = null,
  }: {
    open: boolean;
    dataset?: XyzDataset | null;
  } = $props();

  type SortKey = 'index' | 'x' | 'y' | 'z' | 'label' | 'wotMark';
  type FilterKey = 'xMin' | 'xMax' | 'yMin' | 'yMax' | 'zMin' | 'zMax';

  const PAGE_SIZE = 50;
  const AXES = ['x', 'y', 'z'] as const;
  const WOT_TEXT: Record<WotMark, string> = {
    start: '起点',
    via: '中间',
    end: '终点',
    startQuiet: '静音起点',
    viaQuiet: '静音中间',
    endQuiet: '静音终点',
  };

  let filters = $state<Record<FilterKey, string>>({
    xMin: '',
    xMax: '',
    yMin: '',
    yMax: '',
    zMin: '',
    zMax: '',
  });
  let sortKey = $state<SortKey>('index');
  let sortDir = $state<'asc' | 'desc'>('asc');
  let page = $state(0);
  let sessionKey = '';

  function resetView() {
    filters = { xMin: '', xMax: '', yMin: '', yMax: '', zMin: '', zMax: '' };
    sortKey = 'index';
    sortDir = 'asc';
    page = 0;
  }

  $effect(() => {
    if (!open) {
      sessionKey = '';
      return;
    }
    const key = dataset?.id ?? '';
    if (sessionKey === key) return;
    sessionKey = key;
    resetView();
  });

  function bound(value: string): number | null {
    const text = value.trim();
    if (!text) return null;
    const parsed = Number(text);
    return Number.isFinite(parsed) ? parsed : null;
  }

  function inBounds(value: number, lo: number | null, hi: number | null) {
    if (lo === null && hi === null) return true;
    if (!Number.isFinite(value)) return false;
    return (lo === null || value >= lo) && (hi === null || value <= hi);
  }

  function setFilter(key: FilterKey, event: Event) {
    filters[key] = (event.currentTarget as HTMLInputElement).value;
    page = 0;
  }

  function clearFilters() {
    filters = { xMin: '', xMax: '', yMin: '', yMax: '', zMin: '', zMax: '' };
    page = 0;
  }

  function toggleSort(key: SortKey) {
    if (sortKey === key) {
      sortDir = sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      sortKey = key;
      sortDir = 'asc';
    }
    page = 0;
  }

  function formatNumber(value: number) {
    if (!Number.isFinite(value)) return '—';
    return Number(value.toPrecision(6)).toString();
  }

  function markText(mark: WotMark | null) {
    if (!mark) return '—';
    return WOT_TEXT[mark] ?? mark;
  }

  function compareRows(
    a: { index: number; point: XyzDataset['points'][number] },
    b: { index: number; point: XyzDataset['points'][number] },
    key: SortKey,
  ) {
    if (key === 'index') return a.index - b.index;
    if (key === 'label') {
      return (a.point.label ?? '').localeCompare(b.point.label ?? '', 'zh-Hans-CN', {
        numeric: true,
      });
    }
    if (key === 'wotMark') {
      return markText(a.point.wotMark).localeCompare(markText(b.point.wotMark), 'zh-Hans-CN');
    }
    const av = a.point[key];
    const bv = b.point[key];
    const aOk = Number.isFinite(av);
    const bOk = Number.isFinite(bv);
    if (aOk !== bOk) return aOk ? -1 : 1;
    return av - bv;
  }

  let rows = $derived(
    (dataset?.points ?? []).map((point, index) => ({ point, index })),
  );

  let bounds = $derived({
    xMin: bound(filters.xMin),
    xMax: bound(filters.xMax),
    yMin: bound(filters.yMin),
    yMax: bound(filters.yMax),
    zMin: bound(filters.zMin),
    zMax: bound(filters.zMax),
  });

  let hasFilter = $derived(
    Object.values(filters).some((value) => value.trim().length > 0),
  );

  let filteredRows = $derived.by(() => {
    const b = bounds;
    const list = rows.filter(({ point }) =>
      inBounds(point.x, b.xMin, b.xMax) &&
      inBounds(point.y, b.yMin, b.yMax) &&
      inBounds(point.z, b.zMin, b.zMax),
    );
    list.sort((a, bRow) => {
      const result = compareRows(a, bRow, sortKey);
      return sortDir === 'asc' ? result : -result;
    });
    return list;
  });

  let pageCount = $derived(Math.max(1, Math.ceil(filteredRows.length / PAGE_SIZE)));
  let currentPage = $derived(Math.min(Math.max(0, page), pageCount - 1));
  let visibleRows = $derived(
    filteredRows.slice(currentPage * PAGE_SIZE, (currentPage + 1) * PAGE_SIZE),
  );

  const rangeFields: Array<{
    key: FilterKey;
    axis: 'x' | 'y' | 'z';
    label: string;
    placeholder: string;
  }> = [
    { key: 'xMin', axis: 'x', label: 'X 最小值', placeholder: '最小' },
    { key: 'xMax', axis: 'x', label: 'X 最大值', placeholder: '最大' },
    { key: 'yMin', axis: 'y', label: 'Y 最小值', placeholder: '最小' },
    { key: 'yMax', axis: 'y', label: 'Y 最大值', placeholder: '最大' },
    { key: 'zMin', axis: 'z', label: 'Z 最小值', placeholder: '最小' },
    { key: 'zMax', axis: 'z', label: 'Z 最大值', placeholder: '最大' },
  ];

  function axisTitle(axis: 'x' | 'y' | 'z') {
    if (!dataset) return axis.toUpperCase();
    const name = axis === 'x' ? dataset.xName : axis === 'y' ? dataset.yName : dataset.zName;
    const unit = axis === 'x' ? dataset.xUnit : axis === 'y' ? dataset.yUnit : dataset.zUnit;
    const base = name || axis.toUpperCase();
    return unit.trim() ? `${base} [${unit}]` : base;
  }
</script>

<svelte:window onkeydown={(event) => open && event.key === 'Escape' && (open = false)} />

{#if open}
  <div class="ui-dialog-backdrop">
    <div
      class="ui-dialog flex max-w-6xl flex-col overflow-hidden"
      role="dialog"
      aria-modal="true"
      aria-labelledby="data-browser-title"
    >
      <header class="flex shrink-0 items-start justify-between gap-4 border-b border-border px-5 py-4">
        <div class="flex min-w-0 items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <Database size={18} strokeWidth={1.8} aria-hidden="true" />
          </div>
          <div class="min-w-0">
            <p class="eyebrow">Data Browser · 原始点表</p>
            <h2 id="data-browser-title" class="mt-0.5 text-lg font-semibold tracking-tight">数据浏览器</h2>
            <p class="mt-1 truncate text-xs leading-5 text-muted-foreground">
              {dataset ? dataset.sourceName : '尚未载入数据集'}
            </p>
          </div>
        </div>
        <button class="btn-icon" onclick={() => (open = false)} aria-label="关闭数据浏览器">
          <X size={16} strokeWidth={1.9} aria-hidden="true" />
        </button>
      </header>

      {#if dataset}
        <div class="shrink-0 border-b border-border bg-muted/20 px-5 py-3">
          <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
            <span class="text-[11px] font-semibold text-foreground/80">范围筛选</span>
            <div class="flex items-center gap-2">
              <span class="chip">{filteredRows.length.toLocaleString()} / {rows.length.toLocaleString()} 点</span>
              <button
                class="btn-secondary h-7 px-2.5 py-1 text-[10px] disabled:opacity-45"
                disabled={!hasFilter}
                onclick={clearFilters}
              >清除筛选</button>
            </div>
          </div>
          <div class="grid gap-2 sm:grid-cols-3">
            {#each AXES as axis}
              <div class="rounded-lg border border-border bg-background px-2.5 py-2">
                <div class="truncate text-[10px] font-medium text-muted-foreground" title={axisTitle(axis)}>
                  {axisTitle(axis)}
                </div>
                <div class="mt-1.5 grid grid-cols-2 gap-1.5">
                  {#each rangeFields.filter((field) => field.axis === axis) as field}
                    <input
                      type="number"
                      step="any"
                      class="field-input h-8 px-2 font-mono text-[11px]"
                      aria-label={field.label}
                      placeholder={field.placeholder}
                      value={filters[field.key]}
                      oninput={(event) => setFilter(field.key, event)}
                    />
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        </div>

        <div class="min-h-0 flex-1 overflow-auto">
          <table class="w-full min-w-[780px] border-collapse text-left text-[11px]">
            <thead class="sticky top-0 z-10 bg-muted/95 backdrop-blur">
              <tr class="border-b border-border text-[10px] uppercase tracking-[0.08em] text-muted-foreground">
                <th scope="col" class="w-14 px-3 py-2.5 font-semibold">#</th>
                <th scope="col" class="px-3 py-2.5 font-semibold">
                  <button class="inline-flex items-center gap-1 hover:text-foreground" aria-label="按 X 排序" onclick={() => toggleSort('x')}>
                    <span class="max-w-[150px] truncate normal-case">{axisTitle('x')}</span>
                    {#if sortKey === 'x'}<span class="font-mono text-primary">{sortDir === 'asc' ? '↑' : '↓'}</span>{/if}
                  </button>
                </th>
                <th scope="col" class="px-3 py-2.5 font-semibold">
                  <button class="inline-flex items-center gap-1 hover:text-foreground" aria-label="按 Y 排序" onclick={() => toggleSort('y')}>
                    <span class="max-w-[150px] truncate normal-case">{axisTitle('y')}</span>
                    {#if sortKey === 'y'}<span class="font-mono text-primary">{sortDir === 'asc' ? '↑' : '↓'}</span>{/if}
                  </button>
                </th>
                <th scope="col" class="px-3 py-2.5 font-semibold">
                  <button class="inline-flex items-center gap-1 hover:text-foreground" aria-label="按 Z 排序" onclick={() => toggleSort('z')}>
                    <span class="max-w-[150px] truncate normal-case">{axisTitle('z')}</span>
                    {#if sortKey === 'z'}<span class="font-mono text-primary">{sortDir === 'asc' ? '↑' : '↓'}</span>{/if}
                  </button>
                </th>
                <th scope="col" class="px-3 py-2.5 font-semibold">
                  <button class="inline-flex items-center gap-1 hover:text-foreground" aria-label="按标签排序" onclick={() => toggleSort('label')}>
                    标签
                    {#if sortKey === 'label'}<span class="font-mono text-primary">{sortDir === 'asc' ? '↑' : '↓'}</span>{/if}
                  </button>
                </th>
                <th scope="col" class="px-3 py-2.5 font-semibold">
                  <button class="inline-flex items-center gap-1 hover:text-foreground" aria-label="按 WOT 排序" onclick={() => toggleSort('wotMark')}>
                    WOT
                    {#if sortKey === 'wotMark'}<span class="font-mono text-primary">{sortDir === 'asc' ? '↑' : '↓'}</span>{/if}
                  </button>
                </th>
              </tr>
            </thead>
            <tbody>
              {#if visibleRows.length === 0}
                <tr>
                  <td colspan="6" class="px-4 py-10 text-center text-xs text-muted-foreground">
                    {rows.length === 0 ? '当前数据集没有可显示的点' : '没有符合筛选条件的点'}
                  </td>
                </tr>
              {:else}
                {#each visibleRows as { point, index } (index)}
                  <tr class="border-b border-border/60 last:border-0 hover:bg-muted/35">
                    <td class="px-3 py-2 font-mono text-[10px] text-muted-foreground">{index + 1}</td>
                    <td class="px-3 py-2 font-mono text-foreground/85">{formatNumber(point.x)}</td>
                    <td class="px-3 py-2 font-mono text-foreground/85">{formatNumber(point.y)}</td>
                    <td class="px-3 py-2 font-mono text-foreground/85">{formatNumber(point.z)}</td>
                    <td class="max-w-[220px] truncate px-3 py-2 text-foreground/75" title={point.label ?? ''}>
                      {point.label ?? '—'}
                    </td>
                    <td class="px-3 py-2">
                      {#if point.wotMark}
                        <span class="chip-accent px-1.5 py-0.5 text-[9px]" title={point.wotMark}>{markText(point.wotMark)}</span>
                      {:else}
                        <span class="text-muted-foreground">—</span>
                      {/if}
                    </td>
                  </tr>
                {/each}
              {/if}
            </tbody>
          </table>
        </div>

        <footer class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t border-border bg-muted/25 px-5 py-3">
          <p class="text-[11px] text-muted-foreground">
            共 <span class="font-mono text-foreground/85">{rows.length.toLocaleString()}</span> 点，筛选后
            <span class="font-mono text-foreground/85">{filteredRows.length.toLocaleString()}</span> 点，每页 {PAGE_SIZE} 条
          </p>
          <div class="flex items-center gap-2">
            <button
              class="btn-secondary h-8 px-2.5 py-1 text-[11px] disabled:opacity-45"
              disabled={currentPage <= 0}
              onclick={() => (page = currentPage - 1)}
            >上一页</button>
            <span class="min-w-[74px] text-center font-mono text-[11px] text-muted-foreground">
              第 {currentPage + 1} / {pageCount} 页
            </span>
            <button
              class="btn-secondary h-8 px-2.5 py-1 text-[11px] disabled:opacity-45"
              disabled={currentPage >= pageCount - 1}
              onclick={() => (page = currentPage + 1)}
            >下一页</button>
          </div>
        </footer>
      {:else}
        <div class="px-6 py-14 text-center text-xs text-muted-foreground">导入数据集后即可浏览原始点表。</div>
      {/if}
    </div>
  </div>
{/if}
