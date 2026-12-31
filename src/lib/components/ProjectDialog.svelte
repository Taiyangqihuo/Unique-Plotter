<script lang="ts">
  import { open as openFileDialog, save as saveFileDialog } from '@tauri-apps/plugin-dialog';
  import { errorMessage } from '$lib/errors';

  let {
    open = $bindable(false),
    onSave,
    onOpen,
  }: {
    open: boolean;
    onSave: (path: string) => void | Promise<void>;
    onOpen: (path: string) => void | Promise<void>;
  } = $props();

  let path = $state('project.umap');
  let error = $state('');
  let busy = $state(false);

  async function browseSave() {
    error = '';
    try {
      const selected = await saveFileDialog({
        defaultPath: path.trim() || 'project.umap',
        filters: [{ name: 'Unique Plotter 工程', extensions: ['umap'] }],
      });
      if (typeof selected === 'string' && selected.trim()) {
        path = /\.[^\\/]+$/.test(selected) ? selected : `${selected}.umap`;
      }
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function browseOpen() {
    error = '';
    try {
      const selected = await openFileDialog({
        multiple: false,
        directory: false,
        filters: [
          { name: '工程文件', extensions: ['umap', 'zip'] },
          { name: 'All files', extensions: ['*'] },
        ],
      });
      if (typeof selected === 'string' && selected.trim()) {
        path = selected;
        await run('open', selected);
      }
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function run(kind: 'save' | 'open', explicitPath?: string) {
    const target = (explicitPath ?? path).trim();
    if (!target) {
      error = '请输入工程路径';
      return;
    }
    busy = true;
    error = '';
    try {
      if (kind === 'save') {
        await onSave(target);
      } else {
        await onOpen(target);
      }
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
            <p class="mt-1 text-xs leading-5 text-muted-foreground">保存为 ZIP（.umap）：包含数据、网格、样式与叠加配置；建议通过浏览按钮选择位置。</p>
          </div>
        </div>
        <button class="shrink-0 whitespace-nowrap rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground" onclick={() => (open = false)}>关闭</button>
      </div>
      <div class="space-y-3 px-6 py-5">
        <div>
          <label class="field-label" for="project-file-path">工程路径</label>
          <div class="grid grid-cols-[minmax(0,1fr)_auto] gap-2">
            <input
              id="project-file-path"
              class="field-input font-mono"
              bind:value={path}
              placeholder="project.umap"
              oninput={() => (error = '')}
            />
            <button class="btn-secondary px-3" disabled={busy} onclick={browseSave}>浏览…</button>
          </div>
        </div>
        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive" role="alert">{error}</p>
        {/if}
      </div>
      <div class="flex flex-wrap items-center justify-between gap-2 border-t border-border bg-muted/25 px-6 py-4">
        <button class="btn-secondary px-3 py-2 text-xs" disabled={busy} onclick={browseOpen}>选择已有工程…</button>
        <div class="flex gap-2">
          <button class="btn-secondary px-4 py-2" disabled={busy} onclick={() => run('open')}>打开工程</button>
          <button class="btn-primary px-4 py-2" disabled={busy} onclick={() => run('save')}>保存工程</button>
        </div>
      </div>
    </div>
  </div>
{/if}
