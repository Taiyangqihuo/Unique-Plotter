<script lang="ts">
  import { mapOperation } from '$lib/api';
  import type { MapOp, MapOpResult, MapOperand, OpType } from '$lib/api/types';

  let {
    open = $bindable(false),
    operands = [],
    currentId = '',
    resolveOperand,
    onApply,
  }: {
    open: boolean;
    operands: Array<{ id: string; label: string; meta?: string }>;
    currentId: string;
    resolveOperand: (id: string) => Promise<MapOperand>;
    onApply: (
      result: MapOpResult,
      label: string,
      meta: { shortName: string; op: MapOp; operandIds: [string, string] },
    ) => void;
  } = $props();

  let m1Id = $state('');
  let m2Id = $state('');
  let op = $state<MapOp>('diff');
  let opType = $state<OpType>('byMatrix');
  let busy = $state(false);
  let error = $state('');

  $effect(() => {
    if (!open) return;
    const ids = operands.map((item) => item.id);
    m1Id = ids.includes(currentId) ? currentId : (ids[0] ?? '');
    m2Id = operands.find((item) => item.id !== m1Id)?.id ?? '';
    error = '';
  });

  const ops: Array<{
    value: MapOp;
    label: string;
    expr: string;
    hint: string;
  }> = [
    {
      value: 'diff',
      label: '差值',
      expr: 'M1 − M2',
      hint: '逐点计算 M1 − M2；正值表示 M1 高于 M2，负值表示 M1 低于 M2。',
    },
    {
      value: 'sum',
      label: '求和',
      expr: 'M1 + M2',
      hint: '逐点相加两幅图在同一点的数值。',
    },
    {
      value: 'mean',
      label: '均值',
      expr: '(M1 + M2) / 2',
      hint: '逐点计算两幅图的算术平均值。',
    },
    {
      value: 'relToM1',
      label: '相对 M1 偏差',
      expr: '(M1 − M2) / M1 × 100%',
      hint: '以 M1 为基准的百分比偏差；M1 为 0 处结果为缺失。',
    },
    {
      value: 'relToM2',
      label: '相对 M2 偏差',
      expr: '(M1 − M2) / M2 × 100%',
      hint: '以 M2 为基准的百分比偏差；M2 为 0 处结果为缺失。',
    },
    {
      value: 'mul',
      label: '相乘',
      expr: 'M1 × M2',
      hint: '逐点相乘两幅图的数值。',
    },
    {
      value: 'div',
      label: '相除',
      expr: 'M1 / M2',
      hint: '逐点相除；M2 为 0 处结果为缺失。',
    },
  ];

  const types: Array<{ value: OpType; label: string }> = [
    { value: 'byMatrix', label: '按矩阵重采样（By Matrix）' },
    { value: 'byM1Coords', label: '按 M1 坐标（By M1 Coordinates）' },
    { value: 'byM2Coords', label: '按 M2 坐标（By M2 Coordinates）' },
  ];

  let currentOp = $derived(ops.find((item) => item.value === op) ?? ops[0]);
  let m1Name = $derived(operands.find((item) => item.id === m1Id)?.label ?? 'M1');
  let m2Name = $derived(operands.find((item) => item.id === m2Id)?.label ?? 'M2');
  let sameSelection = $derived(Boolean(m1Id && m2Id && m1Id === m2Id));

  function swapOperands() {
    const previous = m1Id;
    m1Id = m2Id;
    m2Id = previous;
    error = '';
  }

  async function apply() {
    if (sameSelection) {
      error = 'M1 与 M2 不能是同一幅图，请选择两幅不同数据。';
      return;
    }
    busy = true;
    error = '';
    try {
      const m1 = await resolveOperand(m1Id);
      const m2 = await resolveOperand(m2Id);
      const result = await mapOperation(m1, m2, op, opType);
      const label = `${currentOp.label} ${currentOp.expr} · ${m1Name} ${op === 'diff' ? '−' : '↔'} ${m2Name}`;
      const short = (name: string) => name.replace(/\.(csv|asc|txt|dat)$/i, '');
      const shortName = op === 'diff'
        ? `${short(m1Name)} − ${short(m2Name)}`
        : `${currentOp.label} · ${short(m1Name)} / ${short(m2Name)}`;
      onApply(result, label, { shortName, op, operandIds: [m1Id, m2Id] });
      open = false;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div class="ui-dialog-backdrop">
    <div class="ui-dialog max-w-xl" role="dialog" aria-modal="true" aria-labelledby="mapop-dialog-title">
      <div class="flex items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div>
          <p class="eyebrow">Map Algebra · 两图运算</p>
          <h2 id="mapop-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">两幅 Map 图运算</h2>
          <p class="mt-1 text-xs leading-5 text-muted-foreground">
            逐点叠置两幅网格化地图；默认计算差值 M1 − M2，结果裁剪到两图数据域交集并按 M1 样式显示。
          </p>
        </div>
        <button class="rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground" onclick={() => (open = false)}>关闭</button>
      </div>

      <div class="grid gap-4 px-6 py-5">
        <div class="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-end gap-2">
          <label class="block">
            <span class="field-label">M1 · 被减 / 基准图</span>
            <select class="field-input px-2.5" bind:value={m1Id} aria-label="M1 图">
              {#each operands as item}
                <option value={item.id}>{item.meta ? `${item.label} · ${item.meta}` : item.label}</option>
              {/each}
            </select>
          </label>
          <button
            class="btn-icon mb-0.5"
            title="交换 M1 与 M2"
            aria-label="交换 M1 与 M2"
            onclick={swapOperands}
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" aria-hidden="true">
              <path d="M7 7h11m0 0-3-3m3 3-3 3M17 17H6m0 0 3-3m-3 3 3 3" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </button>
          <label class="block">
            <span class="field-label">M2 · 参考图</span>
            <select class="field-input px-2.5" bind:value={m2Id} aria-label="M2 图">
              {#each operands as item}
                <option value={item.id}>{item.meta ? `${item.label} · ${item.meta}` : item.label}</option>
              {/each}
            </select>
          </label>
        </div>

        <div class="rounded-xl border border-border bg-muted/30 p-3.5">
          <div class="flex items-center justify-between gap-3">
            <div class="min-w-0">
              <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-muted-foreground">运算表达式</div>
              <div class="mt-1 truncate font-mono text-sm font-semibold text-foreground">{currentOp.expr}</div>
            </div>
            <span class="chip-accent shrink-0">{currentOp.label}</span>
          </div>
          <p class="mt-2 text-[11px] leading-5 text-muted-foreground">{currentOp.hint}</p>
        </div>

        <div class="grid grid-cols-2 gap-3">
          <label class="block">
            <span class="field-label">运算</span>
            <select class="field-input px-2.5" bind:value={op} aria-label="运算">
              {#each ops as item}
                <option value={item.value}>{item.label} · {item.expr}</option>
              {/each}
            </select>
          </label>
          <label class="block">
            <span class="field-label">重采样方式</span>
            <select class="field-input px-2.5" bind:value={opType}>
              {#each types as item}
                <option value={item.value}>{item.label}</option>
              {/each}
            </select>
          </label>
        </div>

        <div class="grid grid-cols-2 gap-2 text-[11px]">
          <div class="rounded-lg border border-border bg-background px-3 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">M1</div>
            <div class="mt-0.5 truncate font-medium text-foreground/85">{m1Name}</div>
          </div>
          <div class="rounded-lg border border-border bg-background px-3 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">M2</div>
            <div class="mt-0.5 truncate font-medium text-foreground/85">{m2Name}</div>
          </div>
        </div>

        {#if sameSelection}
          <p class="rounded-lg border border-amber-500/25 bg-amber-500/10 px-3 py-2 text-xs leading-5 text-amber-800 dark:text-amber-300">
            M1 与 M2 当前是同一幅图，差值为 0；请选择两幅不同数据集。
          </p>
        {/if}
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{error}</p>
        {/if}
      </div>

      <div class="flex justify-end gap-2 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-4 py-2" onclick={() => (open = false)}>取消</button>
        <button class="btn-primary px-4 py-2" disabled={busy || sameSelection || !m1Id || !m2Id} onclick={apply}>
          {busy ? '计算中…' : '应用运算'}
        </button>
      </div>
    </div>
  </div>
{/if}
