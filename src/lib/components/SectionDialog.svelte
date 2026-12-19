<script lang="ts">
  import type { CurveMode, SectionAxis } from '$lib/api/types';

  let {
    open = $bindable(false),
    onConst,
    onCurve,
    onStartPath,
    onEndPath,
    pathMode = false,
    pathPointCount = 0,
  }: {
    open: boolean;
    onConst: (expression: string, axis: SectionAxis) => void;
    onCurve: (path: Array<[number, number]>, mode: CurveMode) => void;
    onStartPath: () => void;
    onEndPath: () => void;
    pathMode: boolean;
    pathPointCount: number;
  } = $props();

  let expression = $state('20;60;100');
  let axis = $state<SectionAxis>('y');
  let curveMode = $state<CurveMode>('arc');
  let pathText = $state('');
  let error = $state('');

  function parsePath() {
    const parts = pathText.split(';').map((p) => p.trim()).filter(Boolean);
    if (parts.length < 2) {
      error = '路径至少需要两个点，格式：800,13;2400,20;6000,13';
      return null;
    }
    const path: Array<[number, number]> = [];
    for (const part of parts) {
      const [x, y] = part.split(',').map((v) => Number(v.trim()));
      if (!Number.isFinite(x) || !Number.isFinite(y)) {
        error = `无法解析路径点 "${part}"`;
        return null;
      }
      path.push([x, y]);
    }
    error = '';
    return path;
  }

  function submitCurve() {
    const path = parsePath();
    if (path) onCurve(path, curveMode);
  }
</script>

{#if open}
  <div class="ui-dialog-backdrop">
    <div class="ui-dialog max-w-2xl" role="dialog" aria-modal="true" aria-labelledby="section-dialog-title">
      <div class="flex items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div>
          <p class="eyebrow">Section Extract</p>
          <h2 id="section-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">生成截面页</h2>
          <p class="mt-1 text-xs leading-5 text-muted-foreground">常数截面使用分号，曲线截面按弧长采样 200 点。</p>
        </div>
        <button class="rounded-lg px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground" onclick={() => (open = false)}>关闭</button>
      </div>

      <div class="max-h-[calc(90vh-170px)] space-y-4 overflow-y-auto px-6 py-5">
        <div class="rounded-xl border border-border bg-muted/20 p-4">
          <h3 class="mb-3 text-xs font-semibold uppercase tracking-[0.1em] text-muted-foreground">y / x = 常数</h3>
          <div class="grid grid-cols-[minmax(0,1fr)_120px_auto] gap-2">
            <input class="field-input px-2.5" bind:value={expression} placeholder="20;60;100" />
            <select class="field-input px-2.5" bind:value={axis}>
              <option value="y">y = 常数</option>
              <option value="x">x = 常数</option>
            </select>
            <button class="btn-primary px-3.5" onclick={() => onConst(expression, axis)}>生成</button>
          </div>
        </div>

        <div class="rounded-xl border border-border bg-muted/20 p-4">
          <h3 class="mb-3 text-xs font-semibold uppercase tracking-[0.1em] text-muted-foreground">沿 2D 曲线截面</h3>
          <input class="field-input px-2.5 font-mono" bind:value={pathText} placeholder="800,13;2400,20;6000,13" />
          <div class="mt-3 grid grid-cols-[minmax(0,1fr)_auto_auto_auto] gap-2">
            <select class="field-input px-2.5" bind:value={curveMode}>
              <option value="arc">弧长 – z</option>
              <option value="x">x – z</option>
              <option value="y">y – z</option>
            </select>
            <button class="btn-secondary px-3 py-2" onclick={submitCurve}>生成</button>
            <button class="btn-secondary px-3 py-2" onclick={onStartPath}>点击取点</button>
            <button class="btn-secondary px-3 py-2" disabled={!pathMode || pathPointCount < 2} onclick={onEndPath}>右键结束</button>
          </div>
          <p class="mt-2.5 text-[11px] leading-5 text-muted-foreground">点击取点：左键在图上累积路径点，右键结束并生成 200 点截面。当前 {pathPointCount} 点。</p>
        </div>

        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive">{error}</p>
        {/if}
      </div>
    </div>
  </div>
{/if}
