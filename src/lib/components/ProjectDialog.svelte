<script lang="ts">
  let {
    open = $bindable(false),
    onSave,
    onOpen,
  }: {
    open: boolean;
    onSave: (path: string) => void;
    onOpen: (path: string) => void;
  } = $props();

  let path = $state('project.umap');
  let error = $state('');
  let busy = $state(false);

  async function run(kind: 'save' | 'open') {
    if (!path.trim()) {
      error = '请输入工程路径';
      return;
    }
    busy = true;
    error = '';
    try {
      if (kind === 'save') {
        await onSave(path);
      } else {
        await onOpen(path);
      }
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
    <div class="ui-dialog max-w-lg" role="dialog" aria-modal="true" aria-labelledby="project-dialog-title">
      <div class="flex items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div class="flex items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" aria-hidden="true">
              <path d="M3.5 7.5A2 2 0 0 1 5.5 5.5h4l2 2h7a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2V7.5Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
              <path d="M8 13h8M8 16h5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
            </svg>
          </div>
          <div>
            <p class="eyebrow">Project Archive</p>
            <h2 id="project-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">工程文件</h2>
            <p class="mt-1 text-xs leading-5 text-muted-foreground">保存为 ZIP：manifest.json、data/；包含数据、网格与当前样式。</p>
          </div>
        </div>
        <button class="rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground" onclick={() => (open = false)}>关闭</button>
      </div>
      <div class="space-y-3 px-6 py-5">
        <label class="block">
          <span class="field-label">工程路径</span>
          <input class="field-input font-mono" bind:value={path} placeholder="project.umap" />
        </label>
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{error}</p>
        {/if}
      </div>
      <div class="flex justify-end gap-2 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-4 py-2" disabled={busy} onclick={() => run('open')}>打开工程</button>
        <button class="btn-primary px-4 py-2" disabled={busy} onclick={() => run('save')}>保存工程</button>
      </div>
    </div>
  </div>
{/if}
