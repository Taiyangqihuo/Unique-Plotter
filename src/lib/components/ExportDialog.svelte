<script lang="ts">
  import type { ExportFormat } from '$lib/api/types';

  let {
    open = $bindable(false),
    onExport,
    onPrint,
  }: {
    open: boolean;
    onExport: (format: ExportFormat, path: string) => void;
    onPrint: () => void;
  } = $props();

  let path = $state('export.png');
  let error = $state('');

  function run(format: ExportFormat) {
    if (format === 'pdf') {
      onPrint();
      open = false;
      return;
    }
    if (!path.trim()) {
      error = '请输入导出路径';
      return;
    }
    error = '';
    onExport(format, path);
    open = false;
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
        <label class="block">
          <span class="field-label">PNG / SVG 路径</span>
          <input class="field-input font-mono" bind:value={path} />
        </label>
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{error}</p>
        {/if}
      </div>
      <div class="flex flex-wrap justify-end gap-2 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-4 py-2" onclick={() => run('png')}>导出 PNG</button>
        <button class="btn-secondary px-4 py-2" onclick={() => run('svg')}>导出 SVG</button>
        <button class="btn-primary px-4 py-2" onclick={() => run('pdf')}>打印 / PDF</button>
      </div>
    </div>
  </div>
{/if}
