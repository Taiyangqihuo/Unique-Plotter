<script lang="ts">
  import { save as saveFileDialog } from '@tauri-apps/plugin-dialog';
  import type { ExportFormat } from '$lib/api/types';
  import { errorMessage } from '$lib/errors';

  let {
    open = $bindable(false),
    onExport,
    onPrint,
  }: {
    open: boolean;
    onExport: (format: ExportFormat, path: string) => void | Promise<void>;
    onPrint: () => void;
  } = $props();

  let path = $state('export.png');
  let error = $state('');
  let busy = $state(false);

  function withExtension(raw: string, format: 'png' | 'svg') {
    const trimmed = raw.trim();
    if (/\.(png|svg)$/i.test(trimmed)) {
      return trimmed.replace(/\.(png|svg)$/i, `.${format}`);
    }
    return `${trimmed}.${format}`;
  }

  async function browse() {
    error = '';
    try {
      const selected = await saveFileDialog({
        defaultPath: path.trim() || 'export.png',
        filters: [
          { name: 'PNG 图像', extensions: ['png'] },
          { name: 'SVG 矢量图', extensions: ['svg'] },
        ],
      });
      if (typeof selected === 'string' && selected.trim()) path = selected;
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function run(format: ExportFormat) {
    if (format === 'pdf') {
      onPrint();
      open = false;
      return;
    }
    if (!path.trim()) {
      error = '请输入导出路径';
      return;
    }
    const target = withExtension(path, format);
    busy = true;
    error = '';
    try {
      await onExport(format, target);
      path = target;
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
    <div class="ui-dialog max-w-lg" role="dialog" aria-modal="true" aria-labelledby="export-dialog-title">
      <div class="flex items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div class="flex items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" aria-hidden="true">
              <path d="M12 4v11m0 0 4-4m-4 4-4-4M5 19h14" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </div>
          <div>
            <p class="eyebrow">Export</p>
            <h2 id="export-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">导出页面</h2>
            <p class="mt-1 text-xs leading-5 text-muted-foreground">图例包含在 PNG/SVG 中；PDF 使用浏览器打印（A4 横向）。</p>
          </div>
        </div>
        <button class="rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground" onclick={() => (open = false)}>关闭</button>
      </div>
      <div class="space-y-3 px-6 py-5">
        <div>
          <label class="field-label" for="export-file-path">PNG / SVG 路径</label>
          <div class="grid grid-cols-[minmax(0,1fr)_auto] gap-2">
            <input
              id="export-file-path"
              class="field-input font-mono"
              bind:value={path}
              oninput={() => (error = '')}
            />
            <button class="btn-secondary px-3" onclick={browse}>浏览…</button>
          </div>
        </div>
        <p class="text-[11px] text-muted-foreground">
          导出时会按格式自动匹配 .png / .svg 扩展名，避免把 SVG 写进 .png 文件。也可直接输入本地路径。
        </p>
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive" role="alert">{error}</p>
        {/if}
      </div>
      <div class="flex flex-wrap justify-end gap-2 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-4 py-2" disabled={busy} onclick={() => run('png')}>导出 PNG</button>
        <button class="btn-secondary px-4 py-2" disabled={busy} onclick={() => run('svg')}>导出 SVG</button>
        <button class="btn-primary px-4 py-2" disabled={busy} onclick={() => run('pdf')}>打印 / PDF</button>
      </div>
    </div>
  </div>
{/if}
