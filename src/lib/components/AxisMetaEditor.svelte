<script lang="ts">
  import {
    MAP_PRESETS,
    QUANTITY_GROUPS,
    cloneLabels,
    defaultUnitForQuantity,
    quantityGroup,
    quantityLabel,
    type AxisLabels,
    type AxisMeta,
  } from '$lib/units';

  let {
    labels,
    presetId = 'custom',
    onChange,
  }: {
    labels: AxisLabels;
    presetId?: string;
    onChange: (labels: AxisLabels, presetId: string) => void;
  } = $props();

  const uid = `axis-meta-${Math.random().toString(36).slice(2, 8)}`;
  const axes: Array<{ key: 'x' | 'y' | 'z'; label: string }> = [
    { key: 'x', label: 'X 轴' },
    { key: 'y', label: 'Y 轴' },
    { key: 'z', label: 'Z 轴' },
  ];

  function applyPreset(id: string) {
    const preset = MAP_PRESETS.find((item) => item.id === id);
    if (!preset) return;
    onChange(cloneLabels(preset.labels), preset.id);
  }

  function patchAxis(axis: 'x' | 'y' | 'z', patch: Partial<AxisMeta>) {
    onChange(
      {
        ...labels,
        [axis]: { ...labels[axis], ...patch },
      },
      'custom',
    );
  }

  function changeQuantity(axis: 'x' | 'y' | 'z', nextQuantity: string) {
    const current = labels[axis];
    const groupUnits = quantityGroup(nextQuantity)?.units ?? [];
    const keepUnit = groupUnits.some((item) => item.unit === current.unit);
    patchAxis(axis, {
      quantity: nextQuantity,
      unit: keepUnit ? current.unit : defaultUnitForQuantity(nextQuantity),
    });
  }
</script>

<div class="space-y-3">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div>
      <div class="text-xs font-semibold text-foreground">量纲与单位预设</div>
      <p class="mt-0.5 text-[11px] text-muted-foreground">选择预设后仍可修改任意名称、量纲和单位。</p>
    </div>
    <span class="chip">
      {presetId === 'custom' ? '自定义修改' : quantityLabel(labels.x.quantity)}
    </span>
  </div>

  <div class="flex flex-wrap gap-1.5" role="group" aria-label="量纲单位预设">
    {#each MAP_PRESETS as preset}
      <button
        type="button"
        class="rounded-lg border px-2.5 py-1.5 text-left transition-all {presetId === preset.id
          ? 'border-primary/45 bg-primary/10 text-primary shadow-[0_1px_2px_rgba(15,23,42,0.05)]'
          : 'border-border bg-background text-muted-foreground hover:border-input hover:text-foreground'}"
        aria-pressed={presetId === preset.id}
        aria-label={`预设 ${preset.label}`}
        title={preset.description}
        onclick={() => applyPreset(preset.id)}
      >
        <span class="block text-[11px] font-semibold leading-none">{preset.label}</span>
        <span class="mt-1 block text-[9px] leading-none opacity-70">{preset.description}</span>
      </button>
    {/each}
  </div>

  <div class="grid gap-2.5 sm:grid-cols-3">
    {#each axes as axis}
      {@const meta = labels[axis.key]}
      {@const group = quantityGroup(meta.quantity)}
      <div class="space-y-2 rounded-xl border border-border bg-muted/20 p-2.5">
        <div class="flex items-center justify-between">
          <span class="text-[11px] font-semibold text-foreground">{axis.label}</span>
          <span class="text-[9px] font-medium uppercase tracking-[0.1em] text-muted-foreground">
            {group?.label ?? '自定义'}
          </span>
        </div>
        <label class="block">
          <span class="mb-1 block text-[10px] font-medium text-muted-foreground">名称</span>
          <input
            class="field-input px-2 py-1.5 text-xs"
            aria-label={`${axis.label}名称`}
            value={meta.name}
            placeholder="字段名称"
            oninput={(event) => patchAxis(axis.key, { name: (event.currentTarget as HTMLInputElement).value })}
          />
        </label>
        <div class="grid grid-cols-2 gap-1.5">
          <label class="block">
            <span class="mb-1 block text-[10px] font-medium text-muted-foreground">量纲</span>
            <select
              class="field-input px-1.5 py-1.5 text-[11px]"
              aria-label={`${axis.label}量纲`}
              value={meta.quantity}
              onchange={(event) => changeQuantity(axis.key, (event.currentTarget as HTMLSelectElement).value)}
            >
              {#each QUANTITY_GROUPS as item}
                <option value={item.id}>{item.label}</option>
              {/each}
            </select>
          </label>
          <label class="block">
            <span class="mb-1 block text-[10px] font-medium text-muted-foreground">单位</span>
            <input
              class="field-input px-2 py-1.5 font-mono text-[11px]"
              aria-label={`${axis.label}单位`}
              value={meta.unit}
              list={`${uid}-${axis.key}`}
              placeholder="可自定义"
              oninput={(event) => patchAxis(axis.key, { unit: (event.currentTarget as HTMLInputElement).value })}
            />
            <datalist id={`${uid}-${axis.key}`}>
              {#each group?.units ?? [] as unit}
                <option value={unit.unit}></option>
              {/each}
            </datalist>
          </label>
        </div>
      </div>
    {/each}
  </div>
</div>
