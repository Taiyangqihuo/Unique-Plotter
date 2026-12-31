<script lang="ts">
  import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
  import Layers from '@lucide/svelte/icons/layers';
  import Upload from '@lucide/svelte/icons/upload';
  import X from '@lucide/svelte/icons/x';
  import { readTextFile } from '$lib/api';
  import type { OverlayPoint } from '$lib/api/types';
  import { errorMessage } from '$lib/errors';

  const MAX_POINTS = 100_000;

  let {
    open = $bindable(false),
    text = $bindable(''),
    name = $bindable(''),
    pointCount = 0,
    onApply,
    onClear,
  }: {
    open: boolean;
    text: string;
    name: string;
    pointCount?: number;
    onApply: (points: OverlayPoint[], append?: boolean) => void;
    onClear: () => void;
  } = $props();

  let error = $state('');
  let reading = $state(false);
  let append = $state(false);

  function splitFields(line: string) {
    if (line.includes('\t')) return line.split('\t');
    if (line.includes(';')) return line.split(';');
    if (line.includes(',')) return line.split(',');
    return line.trim().split(/\s+/);
  }

  function cleanField(value: string) {
    return value.trim().replace(/^["']+|["']+$/g, '').trim();
  }

  function parseNumber(raw: string): number | null {
    let value = cleanField(raw);
    if (!value) return null;
    if (value.includes(',') && !value.includes('.')) value = value.replace(',', '.');
    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : null;
  }

  function scanText(raw: string, collect: boolean): { points: OverlayPoint[]; count: number } | string {
    const points: OverlayPoint[] = [];
    let count = 0;
    for (const line of raw.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('//')) continue;
      const fields = splitFields(trimmed).map(cleanField);
      if (fields.length < 2) continue;
      const x = parseNumber(fields[0]);
      const y = parseNumber(fields[1]);
      if (x === null || y === null) continue;
      const rest = fields.slice(2).filter((field) => field.length > 0);
      count += 1;
      if (collect) {
        let size: number | null = null;
        let label: string | null = null;
        if (rest.length > 0) {
          const maybeSize = parseNumber(rest[0]);
          if (maybeSize !== null) {
            size = maybeSize;
            label = rest.slice(1).join(' ').trim() || null;
          } else {
            label = rest.join(' ').trim() || null;
          }
        }
        points.push(Object.freeze({ x, y, size, label }));
      }
      if (count > MAX_POINTS) {
        return `落点数量超过 ${MAX_POINTS}，请先筛选后再导入`;
      }
    }
    if (count === 0) {
      return '没有解析到有效落点，请按 x,y[,size][,label] 格式提供数据';
    }
    return { points, count };
  }

  function parseText(raw: string): OverlayPoint[] | string {
    const result = scanText(raw, true);
    return typeof result === 'string' ? result : result.points;
  }

  let previewState = $derived.by(() => {
    if (!text.trim()) return { count: 0, message: '' };
    const parsed = scanText(text, false);
    if (typeof parsed === 'string') return { count: 0, message: parsed };
    return { count: parsed.count, message: '' };
  });

  async function chooseFile() {
    error = '';
    try {
      const selected = await openFileDialog({
        multiple: false,
        directory: false,
        filters: [
          { name: '落点数据 CSV / TXT', extensions: ['csv', 'txt', 'tsv', 'dat'] },
          { name: 'All files', extensions: ['*'] },
        ],
      });
      if (typeof selected !== 'string') return;
      const normalized = selected.trim().replace(/^["']+|["']+$/g, '').trim();
      reading = true;
      const content = await readTextFile(normalized);
      if (!content.trim()) {
        error = '文件为空，没有可导入的落点';
        return;
      }
      text = content;
      name = normalized.split(/[\\/]/).pop() || normalized;
    } catch (err) {
      error = errorMessage(err);
    } finally {
      reading = false;
    }
  }

  function apply() {
    if (!text.trim()) {
      error = '请先选择落点文件或粘贴 x,y[,size][,label] 数据';
      return;
    }
    const parsed = parseText(text);
    if (typeof parsed === 'string') {
      error = parsed;
      return;
    }
    error = '';
    onApply(parsed, append && pointCount > 0);
    append = false;
    open = false;
  }

  function clear() {
    error = '';
    text = '';
    name = '';
    append = false;
    onClear();
    open = false;
  }
</script>

<svelte:window onkeydown={(event) => { if (open && event.key === 'Escape') { append = false; open = false; } }} />

{#if open}
  <div
    class="ui-dialog-backdrop"
    role="presentation"
    onclick={(event) => {
      if (event.currentTarget === event.target) open = false;
    }}
  >
    <div
      class="ui-dialog flex max-w-2xl flex-col"
      role="dialog"
      aria-modal="true"
      aria-labelledby="overlay-dialog-title"
    >
      <header class="flex shrink-0 items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div class="flex items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <Layers size={18} strokeWidth={1.8} aria-hidden="true" />
          </div>
          <div>
            <p class="eyebrow">Actual Points · 落点叠加</p>
            <h2 id="overlay-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">实际落点叠加</h2>
            <p class="mt-1 text-xs leading-5 text-muted-foreground">
              在等值线 / 万有特性图上叠加实际工况落点；可用散点或按 size 缩放的气泡显示。文件或粘贴格式：x,y[,size][,label]。
            </p>
          </div>
        </div>
        <button class="btn-icon" onclick={() => { append = false; open = false; }} aria-label="关闭落点叠加">
          <X size={16} strokeWidth={1.9} aria-hidden="true" />
        </button>
      </header>

      <div class="min-h-0 flex-1 space-y-4 overflow-y-auto px-6 py-5">
        <div class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-border bg-muted/25 px-3.5 py-2.5 text-[11px]">
          <span class="min-w-0 truncate text-muted-foreground">
            {#if name}
              当前文件：<span class="font-medium text-foreground/85">{name}</span>
            {:else}
              支持 CSV / TXT / TSV，自动识别逗号、分号、Tab 或空白分隔
            {/if}
          </span>
          <button class="btn-secondary h-8 shrink-0 px-3 py-1.5 text-[11px]" disabled={reading} onclick={chooseFile}>
            <Upload size={13} strokeWidth={1.8} aria-hidden="true" />
            {reading ? '读取中…' : '选择文件'}
          </button>
        </div>

        <label class="block">
          <span class="field-label">落点数据 / 粘贴区域</span>
          <textarea
            id="overlay-points-text"
            class="field-input min-h-[210px] resize-y font-mono text-[11px] leading-5"
            placeholder={'转速,扭矩,频次,标签\n1500,30,2,低载\n2500,70,10,中载\n3500,90,5,高载'}
            bind:value={text}
            spellcheck="false"
            oninput={() => (error = '')}
          ></textarea>
        </label>

        <div class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-border bg-background px-3.5 py-2.5 text-[11px]">
          <span class="text-muted-foreground">
            已解析 <span class="font-mono font-semibold text-foreground/85">{previewState.count}</span> 个落点
            {#if pointCount > 0} · 当前图面已载入 {pointCount} 点{/if}
          </span>
          <span class="text-[10px] text-muted-foreground">完整读取文件（支持 UTF-8 / GBK）· 最多 {MAX_POINTS} 点 · 自动跳过非数字表头</span>
        </div>

        <label class="flex items-center gap-2 text-xs" class:opacity-50={pointCount === 0}>
          <input id="overlay-append" type="checkbox" bind:checked={append} disabled={pointCount === 0} />
          追加合并到当前图件已有落点（不替换；最多 {MAX_POINTS} 点）
        </label>

        {#if previewState.message}
          <p class="rounded-lg border border-amber-500/25 bg-amber-500/10 px-3 py-2 text-xs leading-5 text-amber-800 dark:text-amber-300">
            {previewState.message}
          </p>
        {/if}
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive" role="alert">{error}</p>
        {/if}
      </div>

      <footer class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-3 py-2 text-[11px]" onclick={clear}>清除落点</button>
        <div class="flex justify-end gap-2">
          <button class="btn-secondary px-4 py-2" onclick={() => (open = false)}>取消</button>
          <button class="btn-primary px-4 py-2" disabled={!text.trim() || previewState.count === 0} onclick={apply}>
            应用落点
          </button>
        </div>
      </footer>
    </div>
  </div>
{/if}
