<script lang="ts">
  import { open as openFileDialog, save as saveFileDialog } from '@tauri-apps/plugin-dialog';
  import Layers from '@lucide/svelte/icons/layers';
  import X from '@lucide/svelte/icons/x';
  import { extractOptimalCurve, readTextFile, writeExport } from '$lib/api';
  import { errorMessage } from '$lib/errors';
  import type {
    Grid,
    MapDomain,
    OptimalCurveConstraints,
    OptimalObjective,
    OverlayCurve,
    OverlayCurveDash,
    OverlayCurvePoint,
  } from '$lib/api/types';

  const COLORS = ['#e11d48', '#0f9f8f', '#7c3aed', '#d97706', '#2563eb', '#be185d', '#15803d'];
  const MAX_POINTS = 100_000;
  const MAX_POWERS = 2000;

  let {
    open = $bindable(false),
    curves = $bindable<OverlayCurve[]>([]),
    domain = null,
    grid = null,
  }: {
    open: boolean;
    curves: OverlayCurve[];
    domain?: MapDomain | null;
    grid?: Grid | null;
  } = $props();

  let editingId = $state<string | null>(null);
  let name = $state('');
  let text = $state('');
  let color = $state(COLORS[0]);
  let dash = $state<OverlayCurveDash>('solid');
  let width = $state(2);
  let showMarkers = $state(true);
  let showLabels = $state(false);
  let powerInput = $state('20,40,60,80');
  let powerMode = $state<'list' | 'range'>('list');
  let powerStart = $state(20);
  let powerStep = $state(20);
  let powerEnd = $state(100);
  let error = $state('');
  let powerMessage = $state('');
  let optimalObjective = $state<OptimalObjective>('min');
  let optimalBusy = $state(false);
  let optimalMessage = $state('');
  let optimalFilterEnabled = $state(false);
  let optimalSamples = $state(256);
  let fileBusy = $state(false);
  let optimalZMin = $state('');
  let optimalZMax = $state('');
  let optimalRangeEnabled = $state(false);
  let optimalXMin = $state('');
  let optimalXMax = $state('');
  let optimalYMin = $state('');
  let optimalYMax = $state('');
  let exportBusy = $state(false);
  let exportMessage = $state('');
  let exportError = $state('');
  let seq = 0;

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

  function scanCurveText(raw: string, collect: boolean): { points: OverlayCurvePoint[]; count: number } | string {
    const points: OverlayCurvePoint[] = [];
    let count = 0;
    for (const line of raw.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('//')) continue;
      const fields = splitFields(trimmed).map(cleanField);
      if (fields.length < 2) continue;
      const x = parseNumber(fields[0]);
      const y = parseNumber(fields[1]);
      if (x === null || y === null) continue;
      count += 1;
      if (collect) {
        const label = fields.slice(2).join(' ').trim() || null;
        points.push(Object.freeze({ x, y, label }));
      }
      if (count > MAX_POINTS) {
        return `单条曲线点数不能超过 ${MAX_POINTS}`;
      }
    }
    if (count < 2) {
      return '至少需要两个有效的 x,y 点（格式：x,y[,label]）';
    }
    return { points, count };
  }

  function parseCurveText(raw: string): OverlayCurvePoint[] | string {
    const result = scanCurveText(raw, true);
    return typeof result === 'string' ? result : result.points;
  }

  let previewCount = $derived.by(() => {
    if (!text.trim()) return 0;
    const parsed = scanCurveText(text, false);
    return typeof parsed === 'string' ? 0 : parsed.count;
  });

  function nextColor(offset = 0) {
    return COLORS[(curves.length + offset) % COLORS.length];
  }

  function resetForm() {
    editingId = null;
    name = '';
    text = '';
    dash = 'solid';
    width = 2;
    showMarkers = true;
    showLabels = false;
    color = nextColor();
    error = '';
  }

  function addOrUpdate() {
    const parsed = parseCurveText(text);
    if (typeof parsed === 'string') {
      error = parsed;
      return;
    }
    const safeWidth = Number.isFinite(Number(width))
      ? Math.min(8, Math.max(0.5, Number(width)))
      : 2;
    const previous = editingId ? curves.find((item) => item.id === editingId) : undefined;
    const curve: OverlayCurve = {
      id: editingId ?? `curve-${Date.now()}-${++seq}`,
      name: name.trim() || `曲线 ${curves.length + 1}`,
      points: parsed,
      color,
      width: safeWidth,
      dash,
      showMarkers,
      showLabels,
      visible: previous?.visible ?? true,
    };
    curves = editingId
      ? curves.map((item) => (item.id === editingId ? curve : item))
      : [...curves, curve];
    powerMessage = '';
    optimalMessage = '';
    resetForm();
  }

  let powerRangeState = $derived.by(() => {
    const start = Number(powerStart);
    const step = Number(powerStep);
    const end = Number(powerEnd);
    if (!Number.isFinite(start) || start <= 0) {
      return { values: [] as number[], error: '起点必须为大于 0 的有限数值' };
    }
    if (!Number.isFinite(step) || step <= 0) {
      return { values: [] as number[], error: '步长必须为大于 0 的有限数值' };
    }
    if (!Number.isFinite(end) || end < start) {
      return { values: [] as number[], error: '终点必须为不小于起点的有限数值' };
    }
    const values: number[] = [];
    const epsilon = step * 1e-9;
    for (let value = start; value <= end + epsilon; value += step) {
      if (values.length >= MAX_POWERS) {
        return {
          values: [] as number[],
          error: `按当前步长会生成超过 ${MAX_POWERS} 个功率，请调大步长`,
        };
      }
      values.push(Number(value.toPrecision(12)));
    }
    if (values.length === 0) {
      return { values: [] as number[], error: '当前起点 / 步长 / 终点未生成任何功率' };
    }
    return { values, error: '' };
  });

  function parsePowers(): number[] | null {
    if (powerMode === 'range') {
      if (powerRangeState.error) {
        error = powerRangeState.error;
        return null;
      }
      return powerRangeState.values;
    }
    const powers = powerInput
      .split(/[,，;；\s]+/)
      .map(Number)
      .filter((value) => Number.isFinite(value) && value > 0);
    if (powers.length === 0) {
      error = '请输入大于 0 的功率值，例如 20,40,60,80';
      return null;
    }
    if (powers.length > MAX_POWERS) {
      error = `功率数量不能超过 ${MAX_POWERS} 个，请使用更紧凑的输入`;
      return null;
    }
    return powers;
  }

  function resetPowerFeedback() {
    error = '';
    powerMessage = '';
    optimalMessage = '';
    exportMessage = '';
    exportError = '';
  }

  function parseOptimalFilter(): { zMin: number | null; zMax: number | null } | null {
    if (!optimalFilterEnabled) return { zMin: null, zMax: null };
    const rawMin = optimalZMin.trim();
    const rawMax = optimalZMax.trim();
    if (!rawMin && !rawMax) {
      error = '请至少填写 Z 下限或上限之一，或关闭 Z 值过滤';
      return null;
    }
    let zMin: number | null = null;
    let zMax: number | null = null;
    if (rawMin) {
      const value = Number(rawMin);
      if (!Number.isFinite(value)) {
        error = 'Z 下限必须为有限数值';
        return null;
      }
      zMin = value;
    }
    if (rawMax) {
      const value = Number(rawMax);
      if (!Number.isFinite(value)) {
        error = 'Z 上限必须为有限数值';
        return null;
      }
      zMax = value;
    }
    if (zMin !== null && zMax !== null && zMin > zMax) {
      error = 'Z 下限不能大于 Z 上限';
      return null;
    }
    return { zMin, zMax };
  }

  function filterLabel(zMin: number | null, zMax: number | null) {
    const lo = zMin === null ? '-∞' : String(Number(zMin.toPrecision(8)));
    const hi = zMax === null ? '+∞' : String(Number(zMax.toPrecision(8)));
    return `[${lo}, ${hi}]`;
  }

  function parseOptionalNumber(raw: string, label: string): { value: number | null; error?: string } {
    const trimmed = raw.trim();
    if (!trimmed) return { value: null };
    const value = Number(trimmed);
    if (!Number.isFinite(value)) return { value: null, error: `${label}必须为有限数值` };
    return { value };
  }

  function parseRangeBounds(): {
    constraints: { xMin: number | null; xMax: number | null; yMin: number | null; yMax: number | null };
    activeRange: boolean;
  } | null {
    if (!optimalRangeEnabled) {
      return { constraints: { xMin: null, xMax: null, yMin: null, yMax: null }, activeRange: false };
    }
    const xmin = parseOptionalNumber(optimalXMin, '转速下限');
    if (xmin.error) { error = xmin.error; return null; }
    const xmax = parseOptionalNumber(optimalXMax, '转速上限');
    if (xmax.error) { error = xmax.error; return null; }
    const ymin = parseOptionalNumber(optimalYMin, '扭矩下限');
    if (ymin.error) { error = ymin.error; return null; }
    const ymax = parseOptionalNumber(optimalYMax, '扭矩上限');
    if (ymax.error) { error = ymax.error; return null; }
    if (xmin.value !== null && xmax.value !== null && xmin.value > xmax.value) {
      error = '转速下限不能大于转速上限';
      return null;
    }
    if (ymin.value !== null && ymax.value !== null && ymin.value > ymax.value) {
      error = '扭矩下限不能大于扭矩上限';
      return null;
    }
    const activeRange =
      xmin.value !== null || xmax.value !== null || ymin.value !== null || ymax.value !== null;
    return {
      constraints: { xMin: xmin.value, xMax: xmax.value, yMin: ymin.value, yMax: ymax.value },
      activeRange,
    };
  }

  function formatBound(value: number | null) {
    return value === null ? '不限' : String(Number(value.toPrecision(7)));
  }

  function csvEscape(text: string) {
    return /[",\n\r]/.test(text) ? `"${text.replace(/"/g, '""')}"` : text;
  }

  function curveCsvText(curve: OverlayCurve) {
    const lines = ['x,y,label'];
    for (const point of curve.points) {
      lines.push(`${point.x},${point.y},${point.label ? csvEscape(point.label) : ''}`);
    }
    return `${lines.join('\n')}\n`;
  }

  function allCurvesCsvText() {
    const lines = ['curve_name,point,x,y,label'];
    for (const curve of curves) {
      curve.points.forEach((point, index) => {
        lines.push(
          `${csvEscape(curve.name)},${index + 1},${point.x},${point.y},${point.label ? csvEscape(point.label) : ''}`,
        );
      });
    }
    return `${lines.join('\n')}\n`;
  }

  function safeCsvFileName(name: string) {
    const cleaned = name.trim().replace(/[\\/:*?"<>|]/g, '_');
    return (cleaned || 'curve') + '.csv';
  }

  function base64Utf8(text: string) {
    const bytes = new TextEncoder().encode(text);
    let binary = '';
    for (const byte of bytes) binary += String.fromCharCode(byte);
    return btoa(binary);
  }

  async function saveCsvWithDialog(defaultName: string, csv: string, onSaved: (path: string) => string) {
    if (exportBusy) return;
    exportError = '';
    exportMessage = '';
    exportBusy = true;
    try {
      const selected = await saveFileDialog({
        defaultPath: defaultName,
        filters: [{ name: 'CSV 表格', extensions: ['csv'] }],
      });
      if (typeof selected !== 'string' || !selected.trim()) return;
      let path = selected.trim();
      if (!/\.csv$/i.test(path)) path = `${path}.csv`;
      // 带 UTF-8 BOM，便于 Excel 直接双击打开中文曲线名与标签而不乱码。
      await writeExport(path, `data:text/csv;base64,${base64Utf8('\uFEFF' + csv)}`);
      exportMessage = onSaved(path);
    } catch (err) {
      exportError = errorMessage(err);
    } finally {
      exportBusy = false;
    }
  }

  async function exportSingleCurve(curve: OverlayCurve) {
    await saveCsvWithDialog(
      safeCsvFileName(curve.name),
      curveCsvText(curve),
      (path) => `已导出「${curve.name}」CSV：${curve.points.length} 点 → ${path}`,
    );
  }

  async function exportAllCurves() {
    if (curves.length === 0) {
      exportError = '当前没有可导出的曲线';
      return;
    }
    await saveCsvWithDialog(
      'curves.csv',
      allCurvesCsvText(),
      (path) => `已导出 ${curves.length} 条曲线汇总 CSV → ${path}`,
    );
  }

  async function loadCurveFile() {
    if (fileBusy) return;
    error = '';
    fileBusy = true;
    try {
      const selected = await openFileDialog({
        multiple: false,
        directory: false,
        filters: [
          { name: '曲线数据 CSV / TXT', extensions: ['csv', 'txt', 'tsv', 'dat', 'asc'] },
          { name: 'All files', extensions: ['*'] },
        ],
      });
      if (typeof selected !== 'string' || !selected.trim()) return;
      const normalized = selected.trim().replace(/^["']+|["']+$/g, '').trim();
      const content = await readTextFile(normalized);
      if (!content.trim()) {
        error = '文件为空，没有可载入的曲线数据';
        return;
      }
      text = content;
      if (!name.trim()) name = normalized.split(/[\\/]/).pop() || normalized;
      const parsed = parseCurveText(content);
      if (typeof parsed !== 'string' && parsed.length > 2000) {
        showMarkers = false;
      }
    } catch (err) {
      error = errorMessage(err);
    } finally {
      fileBusy = false;
    }
  }

  function editCurve(curve: OverlayCurve) {
    editingId = curve.id;
    name = curve.name;
    text = curve.points
      .map((point) =>
        point.label ? `${point.x},${point.y},${point.label}` : `${point.x},${point.y}`,
      )
      .join('\n');
    color = curve.color;
    dash = curve.dash;
    width = curve.width;
    showMarkers = curve.showMarkers;
    showLabels = Boolean(curve.showLabels);
    error = '';
    powerMessage = '';
    optimalMessage = '';
  }

  function removeCurve(id: string) {
    curves = curves.filter((curve) => curve.id !== id);
    if (editingId === id) resetForm();
  }

  function clearCurves() {
    curves = [];
    resetForm();
    powerMessage = '';
    optimalMessage = '';
  }

  function generatePowers() {
    error = '';
    powerMessage = '';
    optimalMessage = '';
    if (
      !domain ||
      !Number.isFinite(domain.xmin) ||
      !Number.isFinite(domain.xmax) ||
      !Number.isFinite(domain.ymin) ||
      !Number.isFinite(domain.ymax) ||
      domain.xmax <= domain.xmin ||
      domain.ymax <= domain.ymin
    ) {
      error = '当前没有可用网格范围，无法生成等功率线';
      return;
    }
    if (domain.xmax <= 0 || domain.ymin <= 0) {
      error = '等功率线需要正值的 X（转速）与 Y（扭矩）范围';
      return;
    }
    const powers = parsePowers();
    if (!powers) return;
    const added: OverlayCurve[] = [];
    let skipped = 0;
    for (const power of powers) {
      const nLow = Math.max(domain.xmin, (9550 * power) / domain.ymax);
      const nHigh = Math.min(domain.xmax, (9550 * power) / domain.ymin);
      if (!(nHigh > nLow + 1e-6)) {
        skipped += 1;
        continue;
      }
      const samples = 64;
      const points: OverlayCurvePoint[] = [];
      for (let i = 0; i < samples; i += 1) {
        const n = nLow + ((nHigh - nLow) * i) / (samples - 1);
        if (n <= 0) continue;
        points.push({
          x: Number(n.toFixed(6)),
          y: Number(((9550 * power) / n).toFixed(6)),
          label: null,
        });
      }
      if (points.length < 2) {
        skipped += 1;
        continue;
      }
      const label = Number(power.toPrecision(6)).toString();
      added.push({
        id: `power-${Date.now()}-${++seq}`,
        name: `等功率 ${label} kW`,
        points,
        color: nextColor(added.length),
        width: 1.5,
        dash: 'dash',
        showMarkers: false,
      });
    }
    if (added.length === 0) {
      error = '给定功率均超出当前转速 / 扭矩范围，未生成等功率线';
      return;
    }
    curves = [...curves, ...added];
    powerMessage =
      skipped > 0
        ? `已生成 ${added.length} 条等功率线，${skipped} 个功率超出当前图幅已跳过`
        : `已生成 ${added.length} 条等功率线`;
  }

  async function generateOptimal() {
    if (optimalBusy) return;
    error = '';
    optimalMessage = '';
    powerMessage = '';
    if (!grid) {
      error = '当前图件尚未生成网格，无法提取最优曲线';
      return;
    }
    const powers = parsePowers();
    if (!powers) return;
    const filter = parseOptimalFilter();
    if (!filter) return;
    const range = parseRangeBounds();
    if (!range) return;
    const filtered = filter.zMin !== null || filter.zMax !== null || range.activeRange;
    optimalBusy = true;
    exportMessage = '';
    exportError = '';
    try {
      const result = await extractOptimalCurve(
        grid,
        powers,
        optimalObjective,
        optimalSamples,
        { ...filter, ...range.constraints },
      );
      if (result.points.length < 2) {
        error =
          result.points.length === 1
            ? filtered
              ? '只找到 1 个有效最优点，请增加功率数量、调整功率范围或放宽过滤 / 区间约束'
              : '只找到 1 个有效最优点，请增加功率数量或调整功率范围'
            : filtered
              ? '未找到有效最优点，请检查功率范围、当前图件数据域或放宽过滤 / 区间约束'
              : '未找到有效最优点，请检查功率范围与当前图件数据域';
        return;
      }
      const objectiveLabel = optimalObjective === 'min' ? 'z 最小' : 'z 最大';
      const nameTags: string[] = [];
      const notes: string[] = [];
      if (filter.zMin !== null || filter.zMax !== null) {
        const label = filterLabel(filter.zMin, filter.zMax);
        nameTags.push(`Z${label}`);
        notes.push(`Z 值过滤 ${label}`);
      }
      if (range.activeRange) {
        const tagParts: string[] = [];
        if (range.constraints.xMin !== null || range.constraints.xMax !== null) {
          tagParts.push(`n[${formatBound(range.constraints.xMin)}, ${formatBound(range.constraints.xMax)}]`);
        }
        if (range.constraints.yMin !== null || range.constraints.yMax !== null) {
          tagParts.push(`T[${formatBound(range.constraints.yMin)}, ${formatBound(range.constraints.yMax)}]`);
        }
        nameTags.push(...tagParts);
        notes.push(`区间 ${tagParts.join(' ')}`);
      }
      const curveName = nameTags.length > 0
        ? `最优曲线（${objectiveLabel} · ${nameTags.join(' · ')}）`
        : `最优曲线（${objectiveLabel}）`;
      const curve: OverlayCurve = {
        id: `optimal-${Date.now()}-${++seq}`,
        name: curveName,
        points: result.points.map((point) => ({
          x: point.x,
          y: point.y,
          label: `${Number(point.power.toPrecision(6))} kW · z=${Number(point.z.toPrecision(5))}`,
        })),
        color: nextColor(curves.length),
        width: 2.2,
        dash: 'solid',
        showMarkers: true,
      };
      curves = [...curves, curve];
      const baseMessage =
        result.skippedPowers.length > 0
          ? `已生成最优曲线：${result.points.length} 个最优点，跳过 ${result.skippedPowers.length} 个功率`
          : `已生成最优曲线：${result.points.length} 个最优点`;
      optimalMessage = notes.length > 0 ? `${baseMessage}（${notes.join('，')}）` : baseMessage;
    } catch (err) {
      error = errorMessage(err);
    } finally {
      optimalBusy = false;
    }
  }

  function handleClose() {
    error = '';
    powerMessage = '';
    optimalMessage = '';
    exportMessage = '';
    exportError = '';
    open = false;
  }
</script>

<svelte:window onkeydown={(event) => open && event.key === 'Escape' && handleClose()} />

{#if open}
  <div
    class="ui-dialog-backdrop"
    role="presentation"
    onclick={(event) => {
      if (event.currentTarget === event.target) handleClose();
    }}
  >
    <div
      class="ui-dialog flex max-w-4xl flex-col"
      style="max-height: calc(100vh - 32px);"
      role="dialog"
      aria-modal="true"
      aria-labelledby="curve-dialog-title"
    >
      <header class="flex shrink-0 items-start justify-between gap-4 border-b border-border px-6 py-5">
        <div class="flex items-start gap-3">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <Layers size={18} strokeWidth={1.8} aria-hidden="true" />
          </div>
          <div>
            <p class="eyebrow">Curve Overlay · 自定义曲线</p>
            <h2 id="curve-dialog-title" class="mt-0.5 text-lg font-semibold tracking-tight">自定义曲线叠加</h2>
            <p class="mt-1 text-xs leading-5 text-muted-foreground">
              手动输入 / 粘贴 / 从文件载入曲线（每行 <code class="font-mono">x,y[,label]</code>），或按发动机等功率关系生成等功率线。曲线按输入顺序连接。
            </p>
          </div>
        </div>
        <button class="btn-icon" onclick={handleClose} aria-label="关闭自定义曲线">
          <X size={16} strokeWidth={1.9} aria-hidden="true" />
        </button>
      </header>

      <div class="min-h-0 flex-1 space-y-4 overflow-y-auto px-6 py-5">
        <div class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,320px)]">
          <section class="space-y-3 rounded-xl border border-border bg-muted/20 p-4">
            <div class="flex items-center justify-between gap-2">
              <h3 class="text-xs font-semibold uppercase tracking-[0.1em] text-muted-foreground">
                {editingId ? '编辑曲线' : '手动输入曲线'}
              </h3>
              <div class="flex items-center gap-2.5">
                <button
                  id="load-curve-file"
                  type="button"
                  class="btn-secondary px-2.5 py-1 text-[11px]"
                  disabled={fileBusy}
                  onclick={loadCurveFile}
                >{fileBusy ? '读取中…' : '从文件载入…'}</button>
                {#if editingId}
                  <button class="text-[11px] text-muted-foreground hover:text-foreground" onclick={resetForm}>取消编辑</button>
                {/if}
              </div>
            </div>
            <div class="grid grid-cols-2 gap-2.5">
              <label class="col-span-2 block">
                <span class="field-label">曲线名称</span>
                <input id="curve-name" class="field-input px-2.5" placeholder="例如 边界曲线 / 实际落点连线" bind:value={name} />
              </label>
              <label class="block">
                <span class="field-label">线色</span>
                <input id="curve-color" type="color" class="h-9 w-full rounded-lg border border-input bg-background p-1" bind:value={color} />
              </label>
              <label class="block">
                <span class="field-label">线型</span>
                <select id="curve-dash" class="field-input px-2.5" bind:value={dash}>
                  <option value="solid">实线</option>
                  <option value="dash">虚线</option>
                  <option value="dot">点线</option>
                  <option value="dashdot">点划线</option>
                </select>
              </label>
              <label class="block">
                <span class="field-label">线宽</span>
                <input id="curve-width" type="number" min="0.5" max="8" step="0.5" class="field-input px-2.5 font-mono" bind:value={width} />
              </label>
              <label class="flex items-end gap-2 pb-2 text-xs">
                <input id="curve-markers" type="checkbox" bind:checked={showMarkers} />
                显示数据点标记
              </label>
              <label class="col-span-2 flex items-center gap-2 text-xs">
                <input id="curve-labels" type="checkbox" bind:checked={showLabels} />
                在图上直接显示点标签（label 字段）
              </label>
            </div>
            <label class="block">
              <span class="field-label">曲线数据</span>
              <textarea
                id="curve-text"
                class="field-input min-h-[150px] resize-y font-mono text-[11px] leading-5"
                placeholder={'1000,30,起点\n3000,70,中部\n5000,40,终点'}
                bind:value={text}
                spellcheck="false"
                oninput={() => (error = '')}
              ></textarea>
            </label>
            <div class="flex items-center justify-between gap-2">
              <span class="text-[11px] text-muted-foreground">
                已解析 <span class="font-mono font-semibold text-foreground/85">{previewCount}</span> 个点
              </span>
              <button class="btn-primary px-3.5 py-2 text-xs" onclick={addOrUpdate}>
                {editingId ? '更新曲线' : '添加到叠加列表'}
              </button>
            </div>
          </section>

          <section class="space-y-3 rounded-xl border border-border bg-muted/20 p-4">
            <h3 class="text-xs font-semibold uppercase tracking-[0.1em] text-muted-foreground">
              发动机等功率线
            </h3>
            <p class="text-[11px] leading-5 text-muted-foreground">
              按 <code class="font-mono">P = T × n / 9550</code>（n: rpm，T: N·m，P: kW）在当前网格的 X/Y 范围内生成等功率曲线。
            </p>
            {#if domain}
              <div class="rounded-lg border border-border bg-background px-3 py-2 font-mono text-[10px] text-muted-foreground">
                X [{Number(domain.xmin.toPrecision(6))}, {Number(domain.xmax.toPrecision(6))}] ·
                Y [{Number(domain.ymin.toPrecision(6))}, {Number(domain.ymax.toPrecision(6))}]
              </div>
            {:else}
              <p class="rounded-lg border border-amber-500/25 bg-amber-500/10 px-3 py-2 text-[11px] text-amber-800 dark:text-amber-300">
                当前图件尚未生成网格，暂时无法生成等功率线。
              </p>
            {/if}
            <div class="space-y-2.5">
              <div class="flex rounded-lg border border-border bg-background p-0.5 text-[11px]" role="group" aria-label="功率输入方式">
                <button
                  id="power-mode-list"
                  class="flex-1 rounded-md px-2 py-1.5 font-medium transition-colors {powerMode === 'list' ? 'bg-primary text-primary-foreground shadow-sm' : 'text-muted-foreground hover:text-foreground'}"
                  aria-pressed={powerMode === 'list'}
                  onclick={() => {
                    powerMode = 'list';
                    resetPowerFeedback();
                  }}
                >手动列表</button>
                <button
                  id="power-mode-range"
                  class="flex-1 rounded-md px-2 py-1.5 font-medium transition-colors {powerMode === 'range' ? 'bg-primary text-primary-foreground shadow-sm' : 'text-muted-foreground hover:text-foreground'}"
                  aria-pressed={powerMode === 'range'}
                  onclick={() => {
                    powerMode = 'range';
                    resetPowerFeedback();
                  }}
                >起点 · 步长 · 终点</button>
              </div>
              {#if powerMode === 'list'}
                <label class="block">
                  <span class="field-label">功率列表 (kW)</span>
                  <input
                    id="power-values"
                    class="field-input px-2.5 font-mono"
                    placeholder="20,40,60,80"
                    bind:value={powerInput}
                    oninput={resetPowerFeedback}
                  />
                </label>
              {:else}
                <div class="grid grid-cols-3 gap-2">
                  <label class="block">
                    <span class="field-label">起点 (kW)</span>
                    <input
                      id="power-start"
                      type="number"
                      step="any"
                      min="0.001"
                      class="field-input px-2.5 font-mono"
                      bind:value={powerStart}
                      oninput={resetPowerFeedback}
                    />
                  </label>
                  <label class="block">
                    <span class="field-label">步长 (kW)</span>
                    <input
                      id="power-step"
                      type="number"
                      step="any"
                      min="0.001"
                      class="field-input px-2.5 font-mono"
                      bind:value={powerStep}
                      oninput={resetPowerFeedback}
                    />
                  </label>
                  <label class="block">
                    <span class="field-label">终点 (kW)</span>
                    <input
                      id="power-end"
                      type="number"
                      step="any"
                      class="field-input px-2.5 font-mono"
                      bind:value={powerEnd}
                      oninput={resetPowerFeedback}
                    />
                  </label>
                </div>
                {#if powerRangeState.error}
                  <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-[11px] leading-5 text-destructive">
                    {powerRangeState.error}
                  </p>
                {:else}
                  <p class="rounded-lg border border-border bg-background px-3 py-2 text-[10px] leading-4 text-muted-foreground">
                    将生成 <span class="font-mono font-semibold text-foreground/85">{powerRangeState.values.length}</span> 个功率：
                    <span class="font-mono">
                      {powerRangeState.values.slice(0, 6).join(', ')}{powerRangeState.values.length > 6
                        ? ` … ${powerRangeState.values.at(-1)}`
                        : ''}
                    </span>
                  </p>
                {/if}
              {/if}
            </div>
            <button class="btn-secondary w-full py-2 text-xs" disabled={!domain} onclick={generatePowers}>
              生成等功率线
            </button>
            {#if powerMessage}
              <p class="rounded-lg border border-primary/20 bg-primary/[0.05] px-3 py-2 text-[11px] leading-5 text-muted-foreground">
                {powerMessage}
              </p>
            {/if}

            <div class="space-y-3 border-t border-border pt-3">
              <h3 class="text-xs font-semibold uppercase tracking-[0.1em] text-muted-foreground">
                功率最优曲线
              </h3>
              <p class="text-[11px] leading-5 text-muted-foreground">
                沿上方功率列表对应的等功率线在当前 map 上采样 z，按目标选出每个功率的最优点并连成曲线（至少需要 2 个有效最优点）。
              </p>
              <label class="block">
                <span class="field-label">最优目标</span>
                <select id="optimal-objective" class="field-input px-2.5" bind:value={optimalObjective}>
                  <option value="min">z 最小（比油耗 / 综合油耗最低）</option>
                  <option value="max">z 最大（效率最高）</option>
                </select>
              </label>
              <label class="block">
                <span class="field-label">每功率采样点数（越大越精细）</span>
                <select id="optimal-samples" class="field-input px-2.5 font-mono" bind:value={optimalSamples}>
                  <option value={128}>128 点 · 快速预览</option>
                  <option value={256}>256 点 · 默认</option>
                  <option value={512}>512 点 · 精细</option>
                  <option value={1024}>1024 点 · 超精细</option>
                </select>
              </label>
              <label class="flex items-center gap-2 text-xs">
                <input
                  id="optimal-range-enabled"
                  type="checkbox"
                  bind:checked={optimalRangeEnabled}
                  onchange={() => {
                    error = '';
                    optimalMessage = '';
                  }}
                />
                限定转速 / 扭矩工作区间
              </label>
              {#if optimalRangeEnabled}
                <div class="grid grid-cols-2 gap-2">
                  <label class="block">
                    <span class="field-label">转速下限 rpm</span>
                    <input id="optimal-x-min" type="text" inputmode="decimal" class="field-input px-2.5 font-mono" placeholder="不限" value={optimalXMin} oninput={(e) => { optimalXMin = e.currentTarget.value; error = ''; optimalMessage = ''; }} />
                  </label>
                  <label class="block">
                    <span class="field-label">转速上限 rpm</span>
                    <input id="optimal-x-max" type="text" inputmode="decimal" class="field-input px-2.5 font-mono" placeholder="不限" value={optimalXMax} oninput={(e) => { optimalXMax = e.currentTarget.value; error = ''; optimalMessage = ''; }} />
                  </label>
                  <label class="block">
                    <span class="field-label">扭矩下限 N·m</span>
                    <input id="optimal-y-min" type="text" inputmode="decimal" class="field-input px-2.5 font-mono" placeholder="不限" value={optimalYMin} oninput={(e) => { optimalYMin = e.currentTarget.value; error = ''; optimalMessage = ''; }} />
                  </label>
                  <label class="block">
                    <span class="field-label">扭矩上限 N·m</span>
                    <input id="optimal-y-max" type="text" inputmode="decimal" class="field-input px-2.5 font-mono" placeholder="不限" value={optimalYMax} oninput={(e) => { optimalYMax = e.currentTarget.value; error = ''; optimalMessage = ''; }} />
                  </label>
                </div>
                <p class="text-[10px] leading-4 text-muted-foreground">
                  只搜索指定工作区间与当前图幅交集内的等功率线段；留空的边界不限，超出区间的功率计入跳过。
                </p>
              {/if}
              <label class="flex items-center gap-2 text-xs">
                <input
                  id="optimal-filter-enabled"
                  type="checkbox"
                  bind:checked={optimalFilterEnabled}
                  onchange={() => {
                    error = '';
                    optimalMessage = '';
                  }}
                />
                启用 Z 值区间过滤
              </label>
              {#if optimalFilterEnabled}
                <div class="grid grid-cols-2 gap-2">
                  <label class="block">
                    <span class="field-label">Z 下限（可选）</span>
                    <input
                      id="optimal-z-min"
                      type="text"
                      inputmode="decimal"
                      class="field-input px-2.5 font-mono"
                      placeholder="例如 85"
                      value={optimalZMin}
                      oninput={(event) => {
                        optimalZMin = event.currentTarget.value;
                        error = '';
                        optimalMessage = '';
                      }}
                    />
                  </label>
                  <label class="block">
                    <span class="field-label">Z 上限（可选）</span>
                    <input
                      id="optimal-z-max"
                      type="text"
                      inputmode="decimal"
                      class="field-input px-2.5 font-mono"
                      placeholder="例如 250"
                      value={optimalZMax}
                      oninput={(event) => {
                        optimalZMax = event.currentTarget.value;
                        error = '';
                        optimalMessage = '';
                      }}
                    />
                  </label>
                </div>
                <p class="text-[10px] leading-4 text-muted-foreground">
                  只保留 z 落在 [下限, 上限] 内的采样点（如效率 ≥ 85 或油耗 ≤ 250）；未填写的边界不限，不满足约束的功率计入跳过。
                </p>
              {/if}
              <button
                id="generate-optimal-curve"
                class="btn-secondary w-full py-2 text-xs disabled:opacity-45"
                disabled={optimalBusy || !grid}
                onclick={generateOptimal}
              >
                {optimalBusy ? '正在计算…' : '生成最优曲线'}
              </button>
              {#if optimalMessage}
                <p class="rounded-lg border border-primary/20 bg-primary/[0.05] px-3 py-2 text-[11px] leading-5 text-muted-foreground">
                  {optimalMessage}
                </p>
              {/if}
            </div>
          </section>
        </div>

        {#if error}
          <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-xs leading-5 text-destructive" role="alert">{error}</p>
        {/if}

        <section class="space-y-2.5">
          <div class="flex items-center justify-between gap-2">
            <h3 class="text-xs font-semibold uppercase tracking-[0.1em] text-muted-foreground">
              已添加曲线（{curves.length}）
            </h3>
            {#if curves.length > 0}
              <div class="flex items-center gap-3">
                <button
                  id="export-all-curves-csv"
                  class="text-[11px] font-medium text-primary hover:underline disabled:opacity-45"
                  disabled={exportBusy}
                  onclick={exportAllCurves}
                >导出全部 CSV</button>
                <button class="text-[11px] text-muted-foreground hover:text-destructive" onclick={clearCurves}>清空全部</button>
              </div>
            {/if}
          </div>
          {#if curves.length > 0}
            <div class="max-h-56 space-y-1.5 overflow-y-auto rounded-xl border border-border bg-background p-2">
              {#each curves as curve (curve.id)}
                <div class="flex items-center justify-between gap-3 rounded-lg px-2.5 py-2 text-xs hover:bg-muted/50">
                  <div class="flex min-w-0 items-center gap-2.5">
                    <span class="h-1 w-8 shrink-0 rounded-full" style={`background:${curve.color}`}></span>
                    <div class="min-w-0">
                      <div class="truncate font-medium text-foreground/90">{curve.name}</div>
                      <div class="text-[10px] text-muted-foreground">{curve.points.length} 点 · {curve.dash}{curve.showMarkers ? ' · 带标记' : ''}{curve.showLabels ? ' · 图上标签' : ''}{curve.visible === false ? ' · 已隐藏' : ''}</div>
                    </div>
                  </div>
                  <div class="flex shrink-0 items-center gap-1.5">
                    <button
                      class="rounded-md border border-border px-2 py-1 text-[10px] hover:bg-muted disabled:opacity-45"
                      aria-label={`导出曲线 ${curve.name} CSV`}
                      title="原生另存为 CSV（UTF-8 带 BOM，可直接用 Excel 打开或再次导入）"
                      disabled={exportBusy}
                      onclick={() => exportSingleCurve(curve)}
                    >CSV</button>
                    <button class="rounded-md border border-border px-2 py-1 text-[10px] hover:bg-muted" aria-label={`载入曲线 ${curve.name}`} onclick={() => editCurve(curve)}>编辑</button>
                    <button class="rounded-md border border-border px-2 py-1 text-[10px] hover:bg-muted" aria-label={`删除曲线 ${curve.name}`} onclick={() => removeCurve(curve.id)}>删除</button>
                  </div>
                </div>
              {/each}
            </div>
          {:else}
            <p class="rounded-xl border border-dashed border-border px-3.5 py-5 text-center text-[11px] text-muted-foreground">
              尚未添加曲线。可手动输入曲线，或在上方生成发动机等功率线。
            </p>
          {/if}
          {#if exportMessage}
            <p class="rounded-lg border border-primary/20 bg-primary/[0.05] px-3 py-2 text-[11px] leading-5 text-muted-foreground">
              {exportMessage}
            </p>
          {/if}
          {#if exportError}
            <p class="rounded-lg border border-destructive/20 bg-destructive/5 px-3 py-2 text-[11px] leading-5 text-destructive" role="alert">
              {exportError}
            </p>
          {/if}
        </section>
      </div>

      <footer class="flex shrink-0 items-center justify-between gap-3 border-t border-border bg-muted/25 px-6 py-4">
        <span class="text-[11px] text-muted-foreground">曲线叠加支持 2D 等值线与 3D 曲面视图，按当前图件独立保存。</span>
        <button class="btn-primary px-4 py-2" onclick={handleClose}>完成</button>
      </footer>
    </div>
  </div>
{/if}
