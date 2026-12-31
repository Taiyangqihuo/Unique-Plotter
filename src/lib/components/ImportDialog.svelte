<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
  import { importMap, importMatrix, previewFile } from '$lib/api';
  import type {
    Dec,
    ImportOptions,
    MatrixImportOptions,
    Sep,
    XyzDataset,
  } from '$lib/api/types';
  import AxisMetaEditor from '$lib/components/AxisMetaEditor.svelte';
  import { errorMessage } from '$lib/errors';
  import { cloneLabels, presetLabels, type AxisLabels } from '$lib/units';

  type FileWithPath = File & { path?: string };

  let {
    open = $bindable(false),
    onImported,
  }: {
    open: boolean;
    onImported: (dataset: XyzDataset) => void;
  } = $props();

  let path = $state('');
  let inputKind = $state<'scatter' | 'matrix'>('scatter');
  let presetId = $state('engine');
  let labels = $state<AxisLabels>(presetLabels('engine'));
  let separator = $state<Sep>('auto');
  let decimal = $state<Dec>('auto');
  let headerRows = $state(2);
  let colX = $state(0);
  let colY = $state(1);
  let colZ = $state(2);
  let hasWot = $state(true);
  let preview = $state<string[]>([]);
  let previewPath = $state('');
  let previewBusy = $state(false);
  let previewSeq = 0;
  let error = $state('');
  let busy = $state(false);
  let dragActive = $state(false);
  let unlistenDrop: (() => void) | undefined;

  const separators: Array<{ value: Sep; label: string }> = [
    { value: 'auto', label: '自动识别' },
    { value: 'whitespace', label: '空白' },
    { value: 'semicolon', label: '分号 ;' },
    { value: 'tab', label: '制表符' },
    { value: 'comma', label: '逗号 ,' },
  ];
  const decimals: Array<{ value: Dec; label: string }> = [
    { value: 'auto', label: '自动识别' },
    { value: 'dot', label: '点 .' },
    { value: 'comma', label: '逗号 ,' },
  ];
  const columns = [0, 1, 2, 3, 4, 5];
  const columnLetters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
  const separatorLabels: Record<string, string> = {
    auto: '自动',
    whitespace: '空白',
    semicolon: '分号 ;',
    tab: 'Tab',
    comma: '逗号 ,',
  };

  function detectSeparator(line: string): Sep {
    if (line.includes('\t')) return 'tab';
    if (line.includes(';')) return 'semicolon';
    if (line.includes(',')) return 'comma';
    return 'whitespace';
  }

  function splitPreviewLine(line: string, sep: Sep): string[] {
    if (!line.trim()) return [];
    if (sep === 'whitespace') return line.trim().split(/\s+/);
    const delimiter = sep === 'tab' ? '\t' : sep === 'semicolon' ? ';' : ',';
    return line.split(delimiter).map((cell) => cell.trim());
  }

  let previewTable = $derived.by(() => {
    const sample =
      preview.find((line) => /[\t;,]/.test(line)) ??
      preview.find((line) => line.trim().length > 0) ??
      '';
    const resolved = separator === 'auto' ? detectSeparator(sample) : separator;
    const rows = preview.map((line) => splitPreviewLine(line, resolved));
    const columnCount = Math.max(1, ...rows.map((row) => row.length));
    return {
      rows,
      columnCount,
      separatorLabel: separator === 'auto'
        ? `自动 → ${separatorLabels[resolved] ?? resolved}`
        : (separatorLabels[separator] ?? separator),
    };
  });

  function columnRoles(index: number): string[] {
    if (inputKind !== 'scatter') return [];
    const roles: string[] = [];
    if (colX === index) roles.push('X');
    if (colY === index) roles.push('Y');
    if (colZ === index) roles.push('Z');
    if (hasWot && index === 3) roles.push('WOT');
    return roles;
  }

  function handleLabelsChange(next: AxisLabels, nextPreset: string) {
    labels = next;
    presetId = nextPreset;
  }

  function matrixOptions(): MatrixImportOptions {
    return {
      separator,
      decimal,
      xName: labels.x.name.trim() || 'X',
      xUnit: labels.x.unit.trim(),
      yName: labels.y.name.trim() || 'Y',
      yUnit: labels.y.unit.trim(),
      zName: labels.z.name.trim() || 'Z',
      zUnit: labels.z.unit.trim(),
    };
  }

  function normalizePath(value: string): string {
    return value.trim().replace(/^["']+|["']+$/g, '').trim();
  }

  function resetPreview() {
    previewSeq += 1;
    previewBusy = false;
    preview = [];
    previewPath = '';
  }

  function handlePathInput(event: Event) {
    path = (event.currentTarget as HTMLInputElement).value;
    error = '';
    if (previewPath && normalizePath(path) !== previewPath) resetPreview();
  }

  function handlePathKeydown(event: KeyboardEvent) {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    void refreshPreview();
  }

  async function refreshPreview() {
    const normalized = normalizePath(path);
    path = normalized;
    error = '';
    if (!normalized) {
      resetPreview();
      error = '请先选择数据文件或输入文件路径，再点击预览';
      return;
    }
    const seq = ++previewSeq;
    previewBusy = true;
    try {
      const lines = await previewFile(normalized, 5);
      if (seq !== previewSeq) return;
      preview = lines;
      previewPath = normalized;
      if (inputKind === 'scatter' && lines.length > 0) {
        const sample =
          lines.find((line) => /[\t;,]/.test(line)) ??
          lines.find((line) => line.trim().length > 0) ??
          '';
        const resolved = separator === 'auto' ? detectSeparator(sample) : separator;
        const numericRow = lines.findIndex((line) => {
          const cells = splitPreviewLine(line, resolved);
          if (cells.length < 2) return false;
          return cells.slice(0, 2).every((cell) => {
            const text = cell.trim().replace(',', '.');
            return /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?%?$/.test(text) && Number.isFinite(Number(text.replace(/%$/, '')));
          });
        });
        if (numericRow >= 0 && numericRow <= 10) headerRows = numericRow;
      }
      if (lines.length === 0) error = '文件为空，没有可预览的内容';
    } catch (err) {
      if (seq !== previewSeq) return;
      preview = [];
      previewPath = '';
      error = errorMessage(err);
    } finally {
      if (seq === previewSeq) previewBusy = false;
    }
  }

  async function chooseFile() {
    error = '';
    try {
      const selected = await openFileDialog({
        multiple: false,
        directory: false,
        filters: [
          { name: 'ASC / CSV', extensions: ['asc', 'csv', 'txt', 'dat'] },
          { name: 'All files', extensions: ['*'] },
        ],
      });
      if (typeof selected !== 'string') return;
      resetPreview();
      path = normalizePath(selected);
      await refreshPreview();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function isTauri() {
    return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
  }

  onMount(() => {
    let disposed = false;
    if (isTauri()) {
      // 用 Promise 链包裹，确保 getCurrentWebview() 同步抛错也会进入 catch；
      // 拖拽监听失败属于非关键能力，静默降级而不阻塞弹窗文件选择。
      Promise.resolve()
        .then(() => getCurrentWebview().onDragDropEvent((event) => {
          const payload = event.payload as { type?: string; paths?: string[] };
          if (payload.type === 'enter' || payload.type === 'over') {
            dragActive = true;
            return;
          }
          if (payload.type === 'leave') {
            dragActive = false;
            return;
          }
          if (payload.type !== 'drop') return;
          dragActive = false;
          const dropped = payload.paths?.find((item) => /\.(asc|csv|txt|dat)$/i.test(item));
          const chosen = dropped ?? payload.paths?.[0];
          if (!chosen) return;
          resetPreview();
          path = normalizePath(chosen);
          void refreshPreview();
        }))
        .then((unlisten) => {
          if (disposed) unlisten();
          else unlistenDrop = unlisten;
        })
        .catch(() => undefined);
    }
    return () => {
      disposed = true;
      unlistenDrop?.();
    };
  });

  async function handleDrop(event: DragEvent) {
    event.preventDefault();
    dragActive = false;
    const file = event.dataTransfer?.files[0] as FileWithPath | undefined;
    if (!file) return;
    if (file.path) {
      resetPreview();
      path = normalizePath(file.path);
      await refreshPreview();
      return;
    }
    const text = await file.text();
    preview = text.split(/\r?\n/).slice(0, 5);
    error = '浏览器环境只能预览文本；请在 Tauri 窗口中选择或拖入文件后导入。';
  }

  function options(): ImportOptions {
    return {
      separator,
      decimal,
      headerRows,
      colX,
      colY,
      colZ,
      colWot: hasWot ? 3 : null,
    };
  }

  async function confirm() {
    if (busy) return;
    const normalized = normalizePath(path);
    path = normalized;
    if (!normalized) {
      error = '请先选择数据文件或输入文件路径，再确认导入';
      return;
    }
    busy = true;
    error = '';
    try {
      let dataset: XyzDataset;
      if (inputKind === 'matrix') {
        dataset = await importMatrix(normalized, matrixOptions());
      } else {
        const imported = await importMap(normalized, options());
        dataset = {
          ...imported,
          xName: labels.x.name.trim() || imported.xName,
          xUnit: labels.x.unit.trim(),
          yName: labels.y.name.trim() || imported.yName,
          yUnit: labels.y.unit.trim(),
          zName: labels.z.name.trim() || imported.zName,
          zUnit: labels.z.unit.trim(),
        };
      }
      onImported(dataset);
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
      class="ui-dialog flex max-w-6xl flex-col"
      style="max-height: calc(100vh - 32px);"
      role="dialog"
      aria-modal="true"
      aria-labelledby="import-dialog-title"
    >
      <div class="flex shrink-0 items-start justify-between gap-4 border-b border-border px-6 py-4">
        <div>
          <p class="eyebrow">Data Import · 散点 / 矩阵</p>
          <h2 id="import-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">
            {inputKind === 'scatter' ? '导入三列散点' : '导入矩阵表格成图'}
          </h2>
          <p class="mt-1 text-xs leading-5 text-muted-foreground">
            {inputKind === 'scatter'
              ? '三列 X/Y/Z 散点经插值生成 Map；也可切换为矩阵表格直接成图。预览只读，确认导入才写入数据。'
              : '首行 X 坐标、首列 Y 坐标、内部单元格 Z，直接形成网格 Map，不重新插值。'}
          </p>
        </div>
        <button
          class="rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground"
          onclick={() => (open = false)}
          aria-label="关闭"
        >关闭</button>
      </div>

      <div class="min-h-0 flex-1 space-y-3 overflow-y-auto px-6 py-4">

        <div>
          <label class="mb-1 block text-sm font-medium" for="import-path">文件路径</label>
          <div class="flex flex-wrap gap-2">
            <input
              id="import-path"
              class="min-w-0 flex-1 rounded-md border border-input bg-background px-3 py-2 text-sm"
              placeholder="选择文件、拖入文件，或输入绝对路径（粘贴路径后可点预览）"
              bind:value={path}
              oninput={handlePathInput}
              onkeydown={handlePathKeydown}
            />
            <button
              class="btn-primary px-3 py-2"
              onclick={chooseFile}
            >选择文件</button>
            <button
              class="btn-secondary px-3 py-2"
              disabled={previewBusy}
              onclick={refreshPreview}
              title="读取文件前 5 行，仅用于核对列与分隔符，不会导入数据"
            >
              {#if previewBusy}
                <span class="h-3 w-3 animate-spin rounded-full border-[1.5px] border-primary/25 border-t-primary"></span>
                读取中…
              {:else}
                预览
              {/if}
            </button>
          </div>
          {#if error}
            <p class="mt-2 rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive" role="alert">{error}</p>
          {/if}
          <div
            class="mt-2 rounded-lg border border-dashed px-4 py-2 text-center text-xs {dragActive
              ? 'border-primary bg-primary/10 text-primary'
              : 'border-border text-muted-foreground'}"
            ondragover={(e) => {
              e.preventDefault();
              dragActive = true;
            }}
            ondragleave={() => (dragActive = false)}
            ondrop={handleDrop}
            role="presentation"
          >
            {dragActive ? '松开鼠标以导入文件' : '将文件拖到此处'}
          </div>
        </div>
          <div class="grid gap-4 lg:grid-cols-[minmax(0,1.06fr)_minmax(0,0.94fr)]">
            <div class="space-y-3">
        <div class="md:col-span-2">
          <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border bg-muted/25 px-3.5 py-3">
            <div>
              <div class="text-xs font-semibold text-foreground">导入方式</div>
              <p class="mt-0.5 text-[11px] text-muted-foreground">
                {inputKind === 'scatter'
                  ? '三列不规则散点 → 插值网格 → 等值线 / 3D 曲面'
                  : '规则矩阵表 → 原始 X/Y 网格 → 直接成图，不插值'}
              </p>
            </div>
            <div class="flex shrink-0 rounded-lg border border-border bg-background p-0.5">
              <button
                type="button"
                class="rounded-md px-2.5 py-1.5 text-[11px] font-semibold transition-all {inputKind === 'scatter'
                  ? 'bg-primary text-primary-foreground shadow-sm'
                  : 'text-muted-foreground hover:text-foreground'}"
                aria-pressed={inputKind === 'scatter'}
                onclick={() => (inputKind = 'scatter')}
              >散点插值</button>
              <button
                type="button"
                class="rounded-md px-2.5 py-1.5 text-[11px] font-semibold transition-all {inputKind === 'matrix'
                  ? 'bg-primary text-primary-foreground shadow-sm'
                  : 'text-muted-foreground hover:text-foreground'}"
                aria-pressed={inputKind === 'matrix'}
                onclick={() => (inputKind = 'matrix')}
              >矩阵表格</button>
            </div>
          </div>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <div>
            <label class="mb-1 block text-sm font-medium" for="sep">分隔符</label>
            <select id="sep" class="w-full rounded-md border border-input bg-background px-2 py-2 text-sm" bind:value={separator}>
              {#each separators as item}
                <option value={item.value}>{item.label}</option>
              {/each}
            </select>
          </div>
          <div>
            <label class="mb-1 block text-sm font-medium" for="dec">小数点</label>
            <select id="dec" class="w-full rounded-md border border-input bg-background px-2 py-2 text-sm" bind:value={decimal}>
              {#each decimals as item}
                <option value={item.value}>{item.label}</option>
              {/each}
            </select>
          </div>
          {#if inputKind === 'scatter'}
            <label class="col-span-2 flex items-center gap-2 text-sm">
              <input type="checkbox" bind:checked={hasWot} />
              最后一列包含 A/V/E 全负荷标记
            </label>
          {/if}
        </div>

        {#if inputKind === 'scatter'}
          <div class="grid grid-cols-3 gap-3">
            <div>
              <label class="mb-1 block text-sm font-medium" for="col-x">X 列</label>
              <select id="col-x" class="field-input px-2.5" bind:value={colX}>
                {#each columns as c}<option value={c}>列 {c} · {columnLetters[c]}</option>{/each}
              </select>
            </div>
            <div>
              <label class="mb-1 block text-sm font-medium" for="col-y">Y 列</label>
              <select id="col-y" class="field-input px-2.5" bind:value={colY}>
                {#each columns as c}<option value={c}>列 {c} · {columnLetters[c]}</option>{/each}
              </select>
            </div>
            <div>
              <label class="mb-1 block text-sm font-medium" for="col-z">Z 列</label>
              <select id="col-z" class="field-input px-2.5" bind:value={colZ}>
                {#each columns as c}<option value={c}>列 {c} · {columnLetters[c]}</option>{/each}
              </select>
            </div>
          </div>
        {:else}
          <div class="md:col-span-2 rounded-xl border border-dashed border-primary/30 bg-primary/[0.04] px-3.5 py-3 text-[11px] leading-5 text-muted-foreground">
            <span class="font-semibold text-foreground">矩阵表格格式：</span>
            首行为 X 坐标（左上角可写 <code class="font-mono">Y\X</code> 或留空），首列为 Y 坐标，内部单元格为 Z。
            支持 Tab / 逗号 / 分号 / 空白分隔；缺失单元格可写 <code class="font-mono">*</code> 或 <code class="font-mono">NaN</code>。
            矩阵坐标会原样保留，不再做散点插值。
          </div>
        {/if}

          {#if inputKind === 'scatter'}
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border bg-muted/20 px-3.5 py-2.5">
              <div>
                <label class="block text-xs font-semibold text-foreground" for="header-rows">列名行距首数据行的行数</label>
                <p class="mt-0.5 text-[10px] text-muted-foreground">位于预览上方；灰色“表头”行不计入数据点。</p>
              </div>
              <input id="header-rows" type="number" min="0" max="10" class="w-24 rounded-lg border border-input bg-background px-3 py-1.5 text-right font-mono text-sm" bind:value={headerRows} />
            </div>
          {/if}

        <div class="md:col-span-2">
          <div class="mb-2 flex flex-wrap items-end justify-between gap-2">
            <div>
              <div class="text-sm font-semibold">预览前 5 行</div>
              <p class="mt-0.5 text-[11px] text-muted-foreground">
                {inputKind === 'scatter'
                  ? '按当前分隔符拆分为列，并标出 X / Y / Z / WOT 列映射；预览内容不会写入工程。'
                  : '矩阵模式：核对分隔符、左上角标签、X 行与 Y 列是否对齐；预览内容不会写入工程。'}
              </p>
            </div>
            {#if previewBusy}
              <div class="flex flex-wrap items-center gap-1.5">
                <span class="chip">正在读取前 5 行…</span>
              </div>
            {:else if preview.length > 0}
              <div class="flex flex-wrap items-center gap-1.5">
                <span class="chip-accent">已读取 {preview.length} 行</span>
                <span class="chip">分隔符：{previewTable.separatorLabel}</span>
                <span class="chip">{previewTable.columnCount} 列</span>
                {#if inputKind === 'scatter'}
                  <span class="chip">表头 {headerRows} 行</span>
                {:else}
                  <span class="chip">矩阵表格</span>
                {/if}
              </div>
            {/if}
          </div>

          {#if preview.length > 0}
            <div class="overflow-hidden rounded-xl border border-border bg-background">
              <div class="max-h-64 overflow-auto">
                <table class="w-full border-collapse text-left text-xs">
                  <thead class="sticky top-0 z-10 bg-muted/95 backdrop-blur">
                    <tr>
                      <th class="w-16 border-b border-border px-2.5 py-1.5 text-[10px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">行</th>
                      {#each Array.from({ length: previewTable.columnCount }, (_, i) => i) as col}
                        <th class="min-w-[96px] border-b border-l border-border px-2.5 py-1.5">
                          <div class="flex items-center gap-1.5">
                            <span class="font-mono text-[10px] font-semibold text-muted-foreground">{columnLetters[col] ?? `C${col + 1}`}</span>
                            {#each columnRoles(col) as role}
                              <span class="rounded bg-primary/10 px-1 py-px text-[9px] font-semibold text-primary">{role}</span>
                            {/each}
                          </div>
                        </th>
                      {/each}
                    </tr>
                  </thead>
                  <tbody>
                    {#each previewTable.rows as row, r}
                      {@const isHeader = inputKind === 'scatter' && r < headerRows}
                      <tr class={isHeader ? 'bg-muted/45' : r % 2 === 0 ? 'bg-background' : 'bg-muted/15'}>
                        <td class="whitespace-nowrap border-t border-border px-2.5 py-1 font-mono text-[10px] text-muted-foreground">
                          {isHeader
                            ? '表头'
                            : inputKind === 'matrix'
                              ? `R${r + 1}`
                              : `#${r - headerRows + 1}`}
                        </td>
                        {#each Array.from({ length: previewTable.columnCount }, (_, c) => c) as col}
                          <td
                            class="max-w-[240px] truncate border-l border-t border-border px-2.5 py-1 font-mono {isHeader
                              ? 'font-semibold text-foreground'
                              : 'text-foreground/85'}"
                            title={row[col] ?? ''}
                          >{row[col] ?? ''}</td>
                        {/each}
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            </div>
            {#if inputKind === 'scatter'}
              <p class="mt-2 text-[11px] leading-5 text-muted-foreground">
                灰色“表头”行由“列名行距首数据行的行数”控制；列 A、B、C… 上的 X / Y / Z / WOT 标签表示下方列映射当前选中的列。
              </p>
              {#if hasWot && previewTable.columnCount < 4}
                <p class="mt-1.5 text-[11px] leading-5 text-amber-700 dark:text-amber-300">
                  已勾选“最后一列包含 A/V/E 全负荷标记”，但预览只识别到 {previewTable.columnCount} 列；请检查分隔符或取消该选项。
                </p>
              {/if}
            {:else}
              <p class="mt-2 text-[11px] leading-5 text-muted-foreground">
                矩阵模式：第 1 行应为 X 坐标，之后每行首字段为 Y 坐标；超出首行 X 列数的单元格会被忽略。
              </p>
            {/if}
          {:else}
            <div class="flex h-28 flex-col items-center justify-center rounded-xl border border-dashed border-border bg-muted/15 text-xs text-muted-foreground">
              <span>暂无预览</span>
              <span class="mt-1 text-[10px]">选择或拖入文件会自动预览；也可输入路径后点击“预览”</span>
            </div>
          {/if}
        </div>
            </div>
            <div class="space-y-3">
        <div class="md:col-span-2 rounded-xl border border-border bg-background p-4">
          <AxisMetaEditor {labels} {presetId} onChange={handleLabelsChange} />
        </div>
            </div>
          </div>
        </div>

      <div class="flex shrink-0 justify-end gap-2 border-t border-border bg-muted/25 px-6 py-3">
        <button class="btn-secondary px-4 py-2" onclick={() => (open = false)}>取消</button>
        <button
          class="btn-primary px-4 py-2"
          disabled={!path.trim() || busy}
          onclick={confirm}
        >{busy ? '导入中…' : '确认导入'}</button>
      </div>
    </div>
  </div>
{/if}
