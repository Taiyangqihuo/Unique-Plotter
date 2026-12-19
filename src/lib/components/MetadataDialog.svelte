<script lang="ts">
  import Ruler from '@lucide/svelte/icons/ruler';
  import X from '@lucide/svelte/icons/x';
  import AxisMetaEditor from '$lib/components/AxisMetaEditor.svelte';
  import type { XyzDataset } from '$lib/api/types';
  import {
    MAP_PRESETS,
    cloneLabels,
    convertUnitValue,
    formatConversion,
    inferQuantity,
    unitConversion,
    type AxisLabels,
  } from '$lib/units';

  let {
    open = $bindable(false),
    dataset = null,
    onApply,
  }: {
    open: boolean;
    dataset?: XyzDataset | null;
    onApply: (labels: AxisLabels, convert: boolean) => void;
  } = $props();

  let labels = $state<AxisLabels>({
    x: { quantity: 'custom', name: 'X', unit: '' },
    y: { quantity: 'custom', name: 'Y', unit: '' },
    z: { quantity: 'custom', name: 'Z', unit: '' },
  });
  let presetId = $state('custom');
  let convert = $state(true);
  let initializedFor = '';

  function labelsFromDataset(source: XyzDataset): AxisLabels {
    return {
      x: { quantity: inferQuantity(source.xUnit), name: source.xName, unit: source.xUnit },
      y: { quantity: inferQuantity(source.yUnit), name: source.yName, unit: source.yUnit },
      z: { quantity: inferQuantity(source.zUnit), name: source.zName, unit: source.zUnit },
    };
  }

  function detectPreset(next: AxisLabels): string {
    const match = MAP_PRESETS.find(
      (preset) =>
        preset.labels.x.unit === next.x.unit &&
        preset.labels.y.unit === next.y.unit &&
        preset.labels.z.unit === next.z.unit,
    );
    return match?.id ?? 'custom';
  }

  $effect(() => {
    if (!open || !dataset) return;
    const key = `${dataset.id}|${dataset.xName}|${dataset.xUnit}|${dataset.yName}|${dataset.yUnit}|${dataset.zName}|${dataset.zUnit}`;
    if (initializedFor === key) return;
    initializedFor = key;
    labels = labelsFromDataset(dataset);
    presetId = detectPreset(labels);
    convert = true;
  });

  let conversionPreview = $derived.by(() => {
    if (!dataset) return null;
    const items = [
      { key: 'x', label: 'X', oldUnit: dataset.xUnit, newUnit: labels.x.unit, meta: labels.x },
      { key: 'y', label: 'Y', oldUnit: dataset.yUnit, newUnit: labels.y.unit, meta: labels.y },
      { key: 'z', label: 'Z', oldUnit: dataset.zUnit, newUnit: labels.z.unit, meta: labels.z },
    ];
    return items.map((item) => {
      const conversion = unitConversion(item.oldUnit, item.newUnit);
      const same = item.oldUnit.trim() === item.newUnit.trim();
      return {
        ...item,
        same,
        conversion,
        text: same
          ? '单位不变'
          : conversion
            ? `${item.oldUnit || '—'} → ${item.newUnit || '—'} · ${formatConversion(conversion)}`
            : '非同一量纲/自定义单位：仅修改标签，不换算数值',
        sample:
          conversion && !same && dataset.points.length > 0
            ? `${Number(dataset.points[0][item.key as 'x' | 'y' | 'z'].toPrecision(6))} → ${Number(convertUnitValue(dataset.points[0][item.key as 'x' | 'y' | 'z'], conversion).toPrecision(6))}`
            : '',
      };
    });
  });

  function handleLabelsChange(next: AxisLabels, nextPreset: string) {
    labels = next;
    presetId = nextPreset;
  }

  function submit() {
    onApply(cloneLabels(labels), convert);
    open = false;
  }
</script>

{#if open}
  <div class="ui-dialog-backdrop">
    <div class="ui-dialog max-w-3xl" role="dialog" aria-modal="true" aria-labelledby="metadata-dialog-title">
      <div class="flex items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div class="flex items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <Ruler size={18} strokeWidth={1.8} aria-hidden="true" />
          </div>
          <div>
            <p class="eyebrow">Map Metadata · 量纲与单位</p>
            <h2 id="metadata-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">编辑坐标量纲与单位</h2>
            <p class="mt-1 text-xs leading-5 text-muted-foreground">
              修改当前原始图件的 X / Y / Z 名称、量纲与单位；名称和单位会同步到等值线、3D 曲面、hover、XY 图和剖面入口。
            </p>
          </div>
        </div>
        <button class="btn-icon" onclick={() => (open = false)} aria-label="关闭量纲单位编辑">
          <X size={16} strokeWidth={1.9} aria-hidden="true" />
        </button>
      </div>

      <div class="max-h-[calc(90vh-190px)] space-y-4 overflow-y-auto px-6 py-5">
        {#if dataset}
          <div class="flex flex-wrap items-center gap-2 rounded-xl border border-border bg-muted/25 px-3.5 py-2.5 text-[11px]">
            <span class="chip">当前原始图件</span>
            <span class="min-w-0 flex-1 truncate font-medium text-foreground/85">{dataset.sourceName}</span>
            {#if dataset.matrix}
              <span class="chip-accent">矩阵 {dataset.matrix.nx} × {dataset.matrix.ny}</span>
            {:else}
              <span class="chip">{dataset.points.length.toLocaleString()} 点</span>
            {/if}
          </div>

          <AxisMetaEditor {labels} {presetId} onChange={handleLabelsChange} />

          <div class="rounded-xl border border-border bg-muted/20 p-3.5">
            <label class="flex items-start gap-2.5 text-xs font-medium text-foreground">
              <input type="checkbox" class="mt-0.5" bind:checked={convert} />
              <span>
                若新旧单位属于同一量纲，按换算关系同步数据数值
                <span class="mt-0.5 block text-[10px] font-normal leading-4 text-muted-foreground">
                  勾选后会同步缩放原始数据并重新网格化；依赖旧数值的派生差值图会失效并移除。
                </span>
              </span>
            </label>
            {#if conversionPreview}
              <div class="mt-3 grid gap-2">
                {#each conversionPreview as item}
                  <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-background px-3 py-2 text-[11px]">
                    <span class="flex min-w-0 items-center gap-2">
                      <span class="flex h-5 w-5 shrink-0 items-center justify-center rounded bg-primary/10 font-mono text-[10px] font-semibold text-primary">{item.label}</span>
                      <span class="truncate font-medium text-foreground/85">{item.meta.name || item.label}</span>
                    </span>
                    <span class="font-mono text-[10px] text-muted-foreground">{item.text}</span>
                    {#if item.sample && convert}
                      <span class="font-mono text-[10px] text-primary">示例 {item.sample}</span>
                    {/if}
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        {:else}
          <p class="rounded-xl border border-dashed border-border px-4 py-8 text-center text-xs text-muted-foreground">
            尚未选择原始图件
          </p>
        {/if}
      </div>

      <div class="flex flex-wrap items-center justify-between gap-3 border-t border-border bg-muted/25 px-6 py-4">
        <p class="text-[10px] leading-4 text-muted-foreground">
          预置仅填充默认名称与单位；实际管线单位不同时请手动修改或取消换算。
        </p>
        <div class="flex justify-end gap-2">
          <button class="btn-secondary px-4 py-2" onclick={() => (open = false)}>取消</button>
          <button class="btn-primary px-4 py-2" disabled={!dataset} onclick={submit}>应用量纲与单位</button>
        </div>
      </div>
    </div>
  </div>
{/if}
