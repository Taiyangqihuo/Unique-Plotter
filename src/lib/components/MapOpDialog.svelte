<script lang="ts">
  import { untrack } from 'svelte';
  import { combineByFormula, combineEfficiencyMaps, mapOperation } from '$lib/api';
  import { errorMessage } from '$lib/errors';
  import type {
    EfficiencyUnit,
    MapOp,
    MapOpResult,
    MapOperand,
    OpType,
  } from '$lib/api/types';

  interface SavedMapPreset {
    id: string;
    kind: 'formula' | 'efficiency';
    name: string;
    formula?: string;
    m2XScale?: number;
    m2YScale?: number;
    formulaOpType?: OpType;
    speedRatio?: number;
    mechanicalEfficiency?: number;
    efficiencyUnit?: EfficiencyUnit;
    m1Id?: string;
    m2Id?: string;
  }

  interface LastMapOpSettings {
    mode?: 'algebra' | 'efficiency' | 'formula';
    op?: MapOp;
    formula?: string;
    m2XScale?: number;
    m2YScale?: number;
    formulaOpType?: OpType;
    speedRatio?: number;
    mechanicalEfficiency?: number;
    efficiencyUnit?: EfficiencyUnit;
  }

  const PRESETS_STORAGE_KEY = 'unique-plotter.map-op-presets.v1';
  const LAST_SETTINGS_KEY = 'unique-plotter.map-op-last-settings.v1';

  function readStorageJson(key: string): unknown {
    if (typeof window === 'undefined') return undefined;
    try {
      const raw = window.localStorage.getItem(key);
      return raw ? JSON.parse(raw) : undefined;
    } catch {
      return undefined;
    }
  }

  function writeStorageJson(key: string, value: unknown): boolean {
    if (typeof window === 'undefined') return false;
    try {
      window.localStorage.setItem(key, JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  }

  function loadSavedPresets(): SavedMapPreset[] {
    const parsed = readStorageJson(PRESETS_STORAGE_KEY);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is SavedMapPreset =>
        Boolean(
          item &&
            typeof item === 'object' &&
            typeof (item as SavedMapPreset).id === 'string' &&
            typeof (item as SavedMapPreset).name === 'string' &&
            ((item as SavedMapPreset).kind === 'formula' ||
              (item as SavedMapPreset).kind === 'efficiency'),
        ),
    );
  }

  function loadLastSettings(): LastMapOpSettings {
    const parsed = readStorageJson(LAST_SETTINGS_KEY);
    return parsed && typeof parsed === 'object' ? (parsed as LastMapOpSettings) : {};
  }

  function finiteOr(value: unknown, fallback: number) {
    const num = typeof value === 'number' ? value : Number.NaN;
    return Number.isFinite(num) ? num : fallback;
  }

  function validOpType(value: unknown): OpType | undefined {
    return value === 'byM1Coords' || value === 'byM2Coords' || value === 'byMatrix'
      ? value
      : undefined;
  }

  function validUnit(value: unknown): EfficiencyUnit | undefined {
    return value === 'auto' || value === 'fraction' || value === 'percent'
      ? value
      : undefined;
  }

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
      meta: { shortName: string; op?: MapOp; operandIds: [string, string] },
    ) => void;
  } = $props();

  const lastSettings = loadLastSettings();
  const initialMode =
    lastSettings.mode === 'formula' || lastSettings.mode === 'efficiency'
      ? lastSettings.mode
      : 'algebra';
  const initialOpType = validOpType(lastSettings.formulaOpType) ?? 'byM1Coords';

  let m1Id = $state('');
  let m2Id = $state('');
  let op = $state<MapOp>('diff');
  let opType = $state<OpType>('byMatrix');
  let mode = $state<'algebra' | 'efficiency' | 'formula'>(initialMode);
  let formula = $state(
    typeof lastSettings.formula === 'string' && lastSettings.formula.trim()
      ? lastSettings.formula
      : 'M1 - M2',
  );
  let m2XScale = $state(finiteOr(lastSettings.m2XScale, 1));
  let m2YScale = $state(finiteOr(lastSettings.m2YScale, 1));
  let formulaOpType = $state<OpType>(initialOpType);
  let speedRatio = $state(finiteOr(lastSettings.speedRatio, 1));
  let mechanicalEfficiency = $state(finiteOr(lastSettings.mechanicalEfficiency, 0.92));
  let efficiencyUnit = $state<EfficiencyUnit>(validUnit(lastSettings.efficiencyUnit) ?? 'auto');
  let busy = $state(false);
  let error = $state('');

  let savedPresets = $state<SavedMapPreset[]>(loadSavedPresets());
  let selectedPresetId = $state('');
  let presetName = $state('');
  let presetNotice = $state('');
  let presetError = $state('');

  let modePresets = $derived(savedPresets.filter((item) => item.kind === mode));

  $effect(() => {
    if (!open) return;
    const ids = operands.map((item) => item.id);
    const activeId = currentId;
    error = '';
    // 保留上次模式与公式 / 效率参数，仅校正当前图件下拉选择。
    untrack(() => {
      const nextM1 = ids.includes(activeId)
        ? activeId
        : ids.includes(m1Id)
          ? m1Id
          : (ids[0] ?? '');
      const nextM2 =
        ids.includes(m2Id) && m2Id !== nextM1
          ? m2Id
          : (ids.find((id) => id !== nextM1) ?? '');
      m1Id = nextM1;
      m2Id = nextM2;
      selectedPresetId = '';
    });
  });

  $effect(() => {
    const settings: LastMapOpSettings = {
      mode,
      op,
      formula,
      m2XScale,
      m2YScale,
      formulaOpType,
      speedRatio,
      mechanicalEfficiency,
      efficiencyUnit,
    };
    writeStorageJson(LAST_SETTINGS_KEY, settings);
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

  function setMode(next: 'algebra' | 'efficiency' | 'formula') {
    mode = next;
    error = '';
    selectedPresetId = '';
    presetError = '';
    presetNotice = '';
  }

  const formulaPresets = [
    {
      label: '差值 M1 − M2',
      formula: 'M1 - M2',
      kx: 1,
      ky: 1,
    },
    {
      label: '相对偏差 %',
      formula: '(M1 - M2) / M2 * 100',
      kx: 1,
      ky: 1,
    },
    {
      label: '效率折算（M2 百分数 0–100）',
      formula: 'M1 / (0.92 * (M2 / 100))',
      kx: 1,
      ky: 0.92,
    },
    {
      label: '效率折算（M2 小数 0–1）',
      formula: 'M1 / (0.92 * M2)',
      kx: 1,
      ky: 0.92,
    },
    {
      label: '加权合成 0.7M1 + 0.3M2',
      formula: '0.7 * M1 + 0.3 * M2',
      kx: 1,
      ky: 1,
    },
  ];

  function applyFormulaPreset(item: (typeof formulaPresets)[number]) {
    formula = item.formula;
    m2XScale = item.kx;
    m2YScale = item.ky;
    error = '';
  }

  let presetSeq = 0;

  function buildCurrentPreset(id: string, name: string): SavedMapPreset | null {
    if (mode === 'formula') {
      return {
        id,
        name,
        kind: 'formula',
        formula: formula.trim(),
        m2XScale,
        m2YScale,
        formulaOpType,
        m1Id,
        m2Id,
      };
    }
    if (mode === 'efficiency') {
      return {
        id,
        name,
        kind: 'efficiency',
        speedRatio,
        mechanicalEfficiency,
        efficiencyUnit,
        m1Id,
        m2Id,
      };
    }
    return null;
  }

  function saveCurrentAsPreset() {
    presetError = '';
    presetNotice = '';
    const name = presetName.trim();
    if (!name) {
      presetError = '请先输入方案名称';
      return;
    }
    if (mode !== 'formula' && mode !== 'efficiency') return;
    if (mode === 'formula' && !formula.trim()) {
      presetError = '公式为空，无法保存为方案';
      return;
    }
    const existing = savedPresets.find(
      (item) => item.kind === mode && item.name === name,
    );
    const id =
      existing?.id ?? `mp-${Date.now().toString(36)}-${++presetSeq}`;
    const record = buildCurrentPreset(id, name);
    if (!record) return;
    const next = existing
      ? savedPresets.map((item) => (item.id === existing.id ? record : item))
      : [...savedPresets, record];
    if (!writeStorageJson(PRESETS_STORAGE_KEY, next)) {
      presetError = '本机存储不可用，方案未能保存';
      return;
    }
    savedPresets = next;
    selectedPresetId = id;
    presetName = '';
    presetNotice = existing ? `已更新方案「${name}」` : `已保存方案「${name}」`;
  }

  function applySelectedPreset() {
    const preset = savedPresets.find((item) => item.id === selectedPresetId);
    if (!preset || preset.kind !== mode) return;
    const hasM1 = (id?: string) =>
      Boolean(id) && operands.some((item) => item.id === id);
    const nextM1 = hasM1(preset ? preset.m1Id : undefined) ? preset.m1Id! : m1Id;
    const nextM2 = hasM1(preset ? preset.m2Id : undefined) ? preset.m2Id! : m2Id;
    if (preset.kind === 'formula' || nextM1 !== nextM2) {
      m1Id = nextM1;
      m2Id = nextM2;
    }
    if (preset.kind === 'formula') {
      formula = preset.formula ?? formula;
      m2XScale = preset.m2XScale ?? m2XScale;
      m2YScale = preset.m2YScale ?? m2YScale;
      formulaOpType = preset.formulaOpType ?? formulaOpType;
    } else {
      speedRatio = preset.speedRatio ?? speedRatio;
      mechanicalEfficiency = preset.mechanicalEfficiency ?? mechanicalEfficiency;
      efficiencyUnit = preset.efficiencyUnit ?? efficiencyUnit;
    }
    presetError = '';
    error = '';
    presetNotice = `已套用方案「${preset.name}」`;
  }

  function deleteSelectedPreset() {
    const target = savedPresets.find((item) => item.id === selectedPresetId);
    if (!target) return;
    const next = savedPresets.filter((item) => item.id !== target.id);
    if (!writeStorageJson(PRESETS_STORAGE_KEY, next)) {
      presetError = '本机存储不可用，删除方案未能保存';
      return;
    }
    savedPresets = next;
    selectedPresetId = '';
    presetError = '';
    presetNotice = `已删除方案「${target.name}」`;
  }

  function shortName(name: string) {
    return name.replace(/\.(csv|asc|txt|dat)$/i, '');
  }

  let efficiencyRelation = $derived.by(() => {
    const ratio = Number(speedRatio);
    const mech = Number(mechanicalEfficiency);
    const ratioText = Number.isFinite(ratio) ? Number(ratio.toPrecision(6)).toString() : '—';
    const mechText = Number.isFinite(mech) ? Number(mech.toPrecision(6)).toString() : '—';
    const transformed = Number.isFinite(ratio) && ratio !== 0 && Number.isFinite(mech)
      ? `y_base × ${mechText} / ${ratioText}`
      : '—';
    return {
      x: `x_aux = ${ratioText} × x_base`,
      y: `y_aux = ${transformed}`,
      mech: mechText,
      ratio: ratioText,
    };
  });

  async function apply() {
    if (sameSelection && mode !== 'formula') {
      error = mode === 'efficiency'
        ? '基础图与辅助图不能是同一幅图，请选择两幅不同数据。'
        : 'M1 与 M2 不能是同一幅图，请选择两幅不同数据。';
      return;
    }
    busy = true;
    error = '';
    try {
      const m1 = await resolveOperand(m1Id);
      const m2 = await resolveOperand(m2Id);
      if (mode === 'efficiency') {
        const ratio = Number(speedRatio);
        const mech = Number(mechanicalEfficiency);
        if (!Number.isFinite(ratio) || ratio <= 0) {
          error = '传动比必须大于 0';
          return;
        }
        if (!Number.isFinite(mech) || mech <= 0 || mech > 1) {
          error = '机械传动效率必须在 (0, 1] 范围内，例如 0.92';
          return;
        }
        const result = await combineEfficiencyMaps({
          base: m1,
          aux: m2,
          speedRatio: ratio,
          mechanicalEfficiency: mech,
          efficiencyUnit,
        });
        const label = `效率折算 · 基础 ${m1Name} / (${mech} × 辅助 ${m2Name}) · 传动比 ${ratio}`;
        const shortNameValue = `效率折算 · ${shortName(m1Name)} × ${shortName(m2Name)}`;
        onApply(result, label, {
          shortName: shortNameValue,
          operandIds: [m1Id, m2Id],
        });
        open = false;
        return;
      }
      if (mode === 'formula') {
        const cleanFormula = formula.trim();
        if (!cleanFormula) {
          error = '请输入公式，例如 M1 - M2 或 M1 / (0.92 * (M2 / 100))';
          return;
        }
        const kx = Number(m2XScale);
        const ky = Number(m2YScale);
        if (!Number.isFinite(kx) || !Number.isFinite(ky)) {
          error = 'M2 坐标倍率必须为有限数值';
          return;
        }
        const result = await combineByFormula({
          m1,
          m2,
          formula: cleanFormula,
          m2XScale: kx,
          m2YScale: ky,
          opType: formulaOpType,
        });
        const shortExpr = cleanFormula.length > 18 ? `${cleanFormula.slice(0, 18)}…` : cleanFormula;
        const scaleNote = kx !== 1 || ky !== 1 ? ` · kx=${kx}, ky=${ky}` : '';
        const label = `自定义公式 · ${cleanFormula} · M1=${m1Name}, M2=${m2Name}${scaleNote}`;
        onApply(result, label, {
          shortName: `公式 ${shortExpr}`,
          operandIds: [m1Id, m2Id],
        });
        open = false;
        return;
      }
      const result = await mapOperation(m1, m2, op, opType);
      const label = `${currentOp.label} ${currentOp.expr} · ${m1Name} ${op === 'diff' ? '−' : '↔'} ${m2Name}`;
      const shortNameValue = op === 'diff'
        ? `${shortName(m1Name)} − ${shortName(m2Name)}`
        : `${currentOp.label} · ${shortName(m1Name)} / ${shortName(m2Name)}`;
      onApply(result, label, { shortName: shortNameValue, op, operandIds: [m1Id, m2Id] });
      open = false;
    } catch (err) {
      error = errorMessage(err);
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div class="ui-dialog-backdrop">
    <div
      class="ui-dialog flex max-w-3xl flex-col"
      style="max-height: calc(100vh - 32px);"
      role="dialog"
      aria-modal="true"
      aria-labelledby="mapop-dialog-title"
    >
      <div class="flex shrink-0 items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div>
          <p class="eyebrow">Map Combine · 图运算与效率折算</p>
          <h2 id="mapop-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">
            {mode === 'algebra' ? '两幅 Map 图运算' : mode === 'formula' ? '自定义公式运算' : '效率折算组合'}
          </h2>
          <p class="mt-1 text-xs leading-5 text-muted-foreground">
            {mode === 'algebra'
              ? '逐点叠置两幅网格化地图；默认计算差值 M1 − M2，结果裁剪到两图数据域交集并按 M1 样式显示。'
              : mode === 'formula'
                ? '用安全数学表达式（非脚本）组合 M1 与 M2，可附加 M2 坐标倍率映射与重采样网格，自动生成派生图。'
                : '按传动比对齐两幅图，把辅助效率图与机械传动效率折算进基础图，生成组合后的派生地图。'}
          </p>
        </div>
        <button class="rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground" onclick={() => (open = false)}>关闭</button>
      </div>

      <div class="grid min-h-0 flex-1 content-start gap-4 overflow-y-auto px-6 py-5">
        <div class="flex flex-wrap items-center gap-2 rounded-xl border border-border bg-muted/25 p-1.5" role="group" aria-label="运算模式">
          <button
            class="flex-1 rounded-lg px-3 py-1.5 text-xs font-medium transition-colors {mode === 'algebra' ? 'bg-background text-foreground shadow-sm' : 'text-muted-foreground hover:text-foreground'}"
            aria-pressed={mode === 'algebra'}
            onclick={() => setMode('algebra')}
          >图代数运算</button>
          <button
            class="flex-1 rounded-lg px-3 py-1.5 text-xs font-medium transition-colors {mode === 'efficiency' ? 'bg-background text-foreground shadow-sm' : 'text-muted-foreground hover:text-foreground'}"
            aria-pressed={mode === 'efficiency'}
            onclick={() => setMode('efficiency')}
          >效率折算组合 · 发动机 × 电机</button>
          <button
            class="flex-1 rounded-lg px-3 py-1.5 text-xs font-medium transition-colors {mode === 'formula' ? 'bg-background text-foreground shadow-sm' : 'text-muted-foreground hover:text-foreground'}"
            aria-pressed={mode === 'formula'}
            onclick={() => setMode('formula')}
          >自定义公式</button>
        </div>

        <div class="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-end gap-2">
          <label class="block">
            <span class="field-label">{mode === 'algebra' ? 'M1 · 被减 / 基准图' : mode === 'formula' ? 'M1 · 公式变量' : '基础图 · 发动机 BSFC / 主指标'}</span>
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
            <span class="field-label">{mode === 'algebra' ? 'M2 · 参考图' : mode === 'formula' ? 'M2 · 公式变量 / 映射源图' : '辅助图 · 电机 / 发电机效率'}</span>
            <select class="field-input px-2.5" bind:value={m2Id} aria-label="M2 图">
              {#each operands as item}
                <option value={item.id}>{item.meta ? `${item.label} · ${item.meta}` : item.label}</option>
              {/each}
            </select>
          </label>
        </div>

        {#if mode === 'algebra'}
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
        {:else if mode === 'efficiency'}
          <div class="rounded-xl border border-border bg-muted/30 p-3.5">
            <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-muted-foreground">折算关系</div>
            <div class="mt-1 font-mono text-sm font-semibold text-foreground">
              z_out = z_base / (η_mech × η_aux)
            </div>
            <div class="mt-1.5 font-mono text-[11px] text-muted-foreground">
              {efficiencyRelation.x}；{efficiencyRelation.y}
            </div>
            <p class="mt-2 text-[11px] leading-5 text-muted-foreground">
              传动比 i = 辅助（电机）转速 / 基础（发动机）转速；机械传动效率按 0–1 输入。辅助效率图按变形后的坐标插值，超出辅助图范围或效率非法的格点记为缺失。
            </p>
          </div>

          <div class="grid gap-3 sm:grid-cols-3">
            <label class="block">
              <span class="field-label">传动比 i</span>
              <input
                id="eff-speed-ratio"
                type="number"
                step="any"
                min="0.000001"
                class="field-input font-mono"
                bind:value={speedRatio}
              />
            </label>
            <label class="block">
              <span class="field-label">机械传动效率 η_mech</span>
              <input
                id="eff-mech-efficiency"
                type="number"
                step="0.01"
                min="0.001"
                max="1"
                class="field-input font-mono"
                bind:value={mechanicalEfficiency}
              />
            </label>
            <label class="block">
              <span class="field-label">辅助效率图单位</span>
              <select id="eff-unit" class="field-input px-2.5" bind:value={efficiencyUnit}>
                <option value="auto">自动识别（&gt;1 视作百分比）</option>
                <option value="fraction">小数 (0–1)</option>
                <option value="percent">百分比 (0–100)</option>
              </select>
            </label>
          </div>

          <div class="rounded-xl border border-primary/20 bg-primary/[0.04] p-3.5 text-[11px] leading-5 text-muted-foreground">
            <span class="font-medium text-foreground/85">典型用法：</span>
            发动机万有特性 BSFC map 作为基础图，电机 / 发电机效率 map 作为辅助图；输入传动比与机械传动效率后得到劣化后的增程器综合万有特性图（g/kWh）。同样适用于其他“基础指标 × 辅助效率”的折算。
          </div>
        {:else}
          <div class="space-y-3 rounded-xl border border-border bg-muted/30 p-3.5">
            <div class="flex items-center justify-between gap-2">
              <span class="text-[10px] font-semibold uppercase tracking-[0.12em] text-muted-foreground">公式表达式</span>
              <span class="chip">非脚本 · 纯数学表达式</span>
            </div>
            <textarea
              id="formula-input"
              rows="2"
              class="field-input resize-y font-mono text-sm"
              placeholder="M1 / (0.92 * (M2 / 100))"
              bind:value={formula}
              oninput={() => (error = '')}
              spellcheck="false"
            ></textarea>
            <div class="flex flex-wrap gap-1.5" aria-label="公式预置">
              {#each formulaPresets as preset}
                <button
                  type="button"
                  class="rounded-lg border border-border bg-background px-2 py-1 text-[11px] text-foreground/85 hover:border-primary/40 hover:bg-primary/[0.05]"
                  onclick={() => applyFormulaPreset(preset)}
                >{preset.label}</button>
              {/each}
            </div>
            <p class="text-[11px] leading-5 text-muted-foreground">
              变量 <code class="font-mono">M1</code>、<code class="font-mono">M2</code>（不区分大小写）；
              运算 <code class="font-mono">+ - * / ^</code>（^ 为幂，右结合）与括号；
              函数 <code class="font-mono">sqrt</code>、<code class="font-mono">abs</code>、<code class="font-mono">min</code>、<code class="font-mono">max</code>、<code class="font-mono">pow</code> 和常数 <code class="font-mono">pi</code>。除零、负数开方等无效点自动记为缺失。
            </p>
            <div class="grid gap-3 sm:grid-cols-3">
              <label class="block">
                <span class="field-label">M2 X 坐标倍率 kx</span>
                <input id="m2-x-scale" type="number" step="any" class="field-input font-mono" bind:value={m2XScale} />
              </label>
              <label class="block">
                <span class="field-label">M2 Y 坐标倍率 ky</span>
                <input id="m2-y-scale" type="number" step="any" class="field-input font-mono" bind:value={m2YScale} />
              </label>
              <label class="block">
                <span class="field-label">输出网格坐标</span>
                <select id="formula-op-type" class="field-input px-2.5" bind:value={formulaOpType}>
                  {#each types as item}
                    <option value={item.value}>{item.label}</option>
                  {/each}
                </select>
              </label>
            </div>
            <p class="text-[11px] leading-5 text-muted-foreground">
              M2 采样坐标为 <code class="font-mono">(kx × x, ky × y)</code>。与“效率折算”等价的做法：取 kx = 传动比 i、ky = 机械效率 / i（如 i = 2、η_mech = 0.92 时填 kx = 2、ky = 0.46），公式写 <code class="font-mono">M1 / (0.92 * (M2 / 100))</code>（M2 为百分数时）或 <code class="font-mono">M1 / (0.92 * M2)</code>（M2 为小数时）。超出辅助图范围的点自动变为缺失。
            </p>
          </div>
        {/if}

        {#if mode === 'formula' || mode === 'efficiency'}
          <details class="rounded-xl border border-border bg-muted/20 px-3.5 py-2.5">
            <summary class="cursor-pointer text-xs font-medium text-foreground/85">
              方案预置（保存在本机，跨会话可用）· 当前模式已存 {modePresets.length} 个
            </summary>
            <div class="mt-3 space-y-2.5">
              <div class="grid grid-cols-[minmax(0,1fr)_auto_auto] gap-2">
                <select
                  id="preset-select"
                  class="field-input h-8 px-2 text-xs"
                  bind:value={selectedPresetId}
                  aria-label="已保存方案"
                >
                  <option value="">选择已保存方案…</option>
                  {#each modePresets as preset (preset.id)}
                    <option value={preset.id}>{preset.name}</option>
                  {/each}
                </select>
                <button
                  id="apply-preset"
                  type="button"
                  class="btn-secondary h-8 px-2.5 text-xs"
                  disabled={!selectedPresetId}
                  onclick={applySelectedPreset}
                >套用</button>
                <button
                  id="delete-preset"
                  type="button"
                  class="btn-secondary h-8 px-2.5 text-xs"
                  disabled={!selectedPresetId}
                  onclick={deleteSelectedPreset}
                >删除</button>
              </div>
              <div class="grid grid-cols-[minmax(0,1fr)_auto] gap-2">
                <input
                  id="preset-name-input"
                  class="field-input h-8 px-2.5 text-xs"
                  placeholder="方案名称，如 增程器 i=2.0 / η=0.93"
                  bind:value={presetName}
                />
                <button
                  id="save-preset"
                  type="button"
                  class="btn-secondary h-8 px-3 text-xs"
                  onclick={saveCurrentAsPreset}
                >保存当前为方案</button>
              </div>
              <p class="text-[10px] leading-4 text-muted-foreground">
                保存公式/倍率或传动比/效率参数；若对应 M1 / M2 图件仍存在则一并恢复图件选择。同名方案会更新。
              </p>
              {#if presetNotice}
                <p class="text-[11px] leading-4 text-primary">{presetNotice}</p>
              {/if}
              {#if presetError}
                <p class="text-[11px] leading-4 text-destructive" role="alert">{presetError}</p>
              {/if}
            </div>
          </details>
        {/if}

        <div class="grid grid-cols-2 gap-2 text-[11px]">
          <div class="rounded-lg border border-border bg-background px-3 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">{mode === 'efficiency' ? '基础图' : 'M1'}</div>
            <div class="mt-0.5 truncate font-medium text-foreground/85">{m1Name}</div>
          </div>
          <div class="rounded-lg border border-border bg-background px-3 py-2">
            <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">{mode === 'efficiency' ? '辅助图' : 'M2'}</div>
            <div class="mt-0.5 truncate font-medium text-foreground/85">{m2Name}</div>
          </div>
        </div>

        {#if sameSelection && mode !== 'formula'}
          <p class="rounded-lg border border-amber-500/25 bg-amber-500/10 px-3 py-2 text-xs leading-5 text-amber-800 dark:text-amber-300">
            {mode === 'algebra'
              ? 'M1 与 M2 当前是同一幅图，差值为 0；请选择两幅不同数据集。'
              : '基础图与辅助图当前是同一幅图；请选择两幅不同数据集。'}
          </p>
        {/if}
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive" role="alert">{error}</p>
        {/if}
      </div>

      <div class="flex shrink-0 justify-end gap-2 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-4 py-2" onclick={() => (open = false)}>取消</button>
        <button class="btn-primary px-4 py-2" disabled={busy || (sameSelection && mode !== 'formula') || !m1Id || !m2Id} onclick={apply}>
          {busy ? '计算中…' : mode === 'algebra' ? '应用运算' : mode === 'formula' ? '生成公式结果' : '生成折算图'}
        </button>
      </div>
    </div>
  </div>
{/if}
