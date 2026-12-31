<script lang="ts">
  import { untrack } from 'svelte';
  import {
    buildMap,
    buildSurface,
    buildWot,
    constSection,
    curveSection,
    interpolateGrid,
    loadProject,
    matrixGrid,
    saveColormap,
    saveProject,
    writeExport,
  } from '$lib/api';
  import Plotly from 'plotly.js-dist-min';
  import Box from '@lucide/svelte/icons/box';
  import Calculator from '@lucide/svelte/icons/calculator';
  import ChartLine from '@lucide/svelte/icons/chart-line';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Database from '@lucide/svelte/icons/database';
  import Download from '@lucide/svelte/icons/download';
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Grid3x3 from '@lucide/svelte/icons/grid-3x3';
  import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
  import Layers from '@lucide/svelte/icons/layers';
  import MapIcon from '@lucide/svelte/icons/map';
  import Palette from '@lucide/svelte/icons/palette';
  import Ruler from '@lucide/svelte/icons/ruler';
  import Scissors from '@lucide/svelte/icons/scissors';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Upload from '@lucide/svelte/icons/upload';
  import X from '@lucide/svelte/icons/x';
  import Workflow from '@lucide/svelte/icons/workflow';
  import type {
    AutoMode,
    ColorStop,
    Connection,
    ContourLineDash,
    CurveMode,
    ExportFormat,
    Grid,
    InterpOptions,
    MapOp,
    MapOpResult,
    MapOperand,
    MapPlotPayload,
    MapDomain,
    OverlayCurve,
    OverlayPoint,
    ProjectFile,
    SavedProject,
    Series,
    SurfacePayload,
    SurfaceStyle,
    WotMark,
    XyzDataset,
    XyzPoint,
  } from '$lib/api/types';
  import ColorScaleEditor from '$lib/components/ColorScaleEditor.svelte';
  import DataBrowserDialog from '$lib/components/DataBrowserDialog.svelte';
  import ExportDialog from '$lib/components/ExportDialog.svelte';
  import ImportDialog from '$lib/components/ImportDialog.svelte';
  import InterpPanel from '$lib/components/InterpPanel.svelte';
  import LevelEditor from '$lib/components/LevelEditor.svelte';
  import CurveOverlayDialog from '$lib/components/CurveOverlayDialog.svelte';
  import MapOpDialog from '$lib/components/MapOpDialog.svelte';
  import MapPlot from '$lib/components/MapPlot.svelte';
  import MetadataDialog from '$lib/components/MetadataDialog.svelte';
  import OverlayLayerDialog from '$lib/components/OverlayLayerDialog.svelte';
  import ProjectDialog from '$lib/components/ProjectDialog.svelte';
  import RoadmapDialog from '$lib/components/RoadmapDialog.svelte';
  import SectionDialog from '$lib/components/SectionDialog.svelte';
  import SectionPlot from '$lib/components/SectionPlot.svelte';
  import SurfacePanel from '$lib/components/SurfacePanel.svelte';
  import WotPlot from '$lib/components/WotPlot.svelte';
  import XYWorkspace from '$lib/components/XYWorkspace.svelte';
  import { convertUnitValue, unitConversion, type AxisLabels } from '$lib/units';
  import { errorMessage } from '$lib/errors';

  type Tab = 'interp' | 'levels' | 'colors' | 'surface';
  type ViewKind = 'source' | 'derived';

  interface ViewStyle {
    interpOptions: InterpOptions;
    levelExpression: string;
    autoMode: AutoMode;
    autoCount: number;
    palette: string;
    reverse: boolean;
    fillEnabled: boolean;
    showColorLegend: boolean;
    labelDecimals: number;
    labelExponential: boolean;
    labelShadow: boolean;
    lineColor: string;
    lineWidth: number;
    lineSmoothing: number;
    lineDash: ContourLineDash;
    showContourLabels: boolean;
    contourLabelSize: number;
    connection: Connection;
    surfaceStyle: SurfaceStyle;
    viewMode: '2d' | '3d';
    overlayCurves: OverlayCurve[];
    showCurves: boolean;
    overlayPoints: OverlayPoint[];
    showOverlay: boolean;
    overlayMode: 'scatter' | 'bubble';
    overlayLabels: boolean;
    overlayLegend: boolean;
    overlayName: string;
    showScatter: boolean;
    showExtremes: boolean;
  }

  interface MapView {
    id: string;
    kind: ViewKind;
    datasetId: string;
    name: string;
    resultLabel: string;
    grid: Grid | null;
    displayGrid: Grid | null;
    hull: Array<[number, number]>;
    gridKey?: string;
    style: ViewStyle;
    op?: MapOp;
    operandIds?: [string, string];
  }

  interface OperandChoice {
    id: string;
    label: string;
    meta: string;
  }

  interface MapOpMeta {
    shortName: string;
    op?: MapOp;
    operandIds: [string, string];
  }

  let importOpen = $state(false);
  let browserOpen = $state(false);
  let projectOpen = $state(false);
  let exportOpen = $state(false);
  let roadmapOpen = $state(false);
  let metaOpen = $state(false);
  let activeTab = $state<Tab>('levels');
  let dataset = $state<XyzDataset | null>(null);
  let interpOptions = $state<InterpOptions>({
    nx: 300,
    ny: 180,
    alignToTicks: false,
    xTick: null,
    yTick: null,
    method: 'linear',
  });
  let interpBusy = $state(false);
  let interpError = $state('');
  let grid = $state<Grid | null>(null);
  let displayGrid = $state<Grid | null>(null);
  let hull = $state<Array<[number, number]>>([]);
  let resultLabel = $state('');
  let wot = $state<Series | null>(null);
  let map = $state<MapPlotPayload | null>(null);
  let chartMode = $state<'contour' | 'xy'>('contour');
  let viewMode = $state<'2d' | '3d'>('2d');
  let surface = $state<SurfacePayload | null>(null);
  let surfaceStyle = $state<SurfaceStyle>({
    kind: 'colorGradient',
    color: '#3b82f6',
    barWidthPct: 0.8,
    showSpikes: false,
    reverse: false,
  });
  let mapError = $state('');
  let mapBusy = $state(false);
  let paletteNames = $state<string[]>([]);
  let mapRatio = $state(70);
  let showScatter = $state(false);
  let showExtremes = $state(false);
  let overlayOpen = $state(false);
  let overlayPoints = $state<OverlayPoint[]>([]);
  let overlayText = $state('');
  let overlayName = $state('');
  let overlayMode = $state<'scatter' | 'bubble'>('scatter');
  let showOverlay = $state(false);
  let overlayLabels = $state(false);
  let overlayLegend = $state(false);
  let renderMaxDim = $state(180);
  let curvesOpen = $state(false);
  let overlayCurves = $state<OverlayCurve[]>([]);
  let showCurves = $state(false);
  let dragging = $state(false);
  let splitEl = $state<HTMLDivElement | null>(null);
  let buildSeq = 0;
  let interpSeq = 0;
  let datasets = $state<XyzDataset[]>([]);
  let views = $state<MapView[]>([]);
  let activeViewId = $state('');
  let derivedSeq = 0;
  let pageMode = $state<'map' | 'section'>('map');
  let sectionOpen = $state(false);
  let sectionSeries = $state<Series[]>([]);
  let pathMode = $state(false);
  let pathPoints = $state<Array<[number, number]>>([]);
  let opOpen = $state(false);
  const operandCache = new Map<string, MapOperand>();
  const wotCache = new Map<string, Series>();
  const VIEW_CACHE_LIMIT = 6;
  const MAX_OVERLAY_POINTS = 100_000;
  const mapCache = new Map<
    string,
    {
      payload: MapPlotPayload;
      grid: Grid;
      hullKey: string;
      wotKey: string;
      styleKey: string;
    }
  >();
  const surfaceCache = new Map<
    string,
    {
      payload: SurfacePayload;
      grid: Grid;
      styleKey: string;
    }
  >();
  let surfaceSeq = 0;

  let levelExpression = $state('100,10,130');
  let autoMode = $state<AutoMode>('manual');
  let autoCount = $state(10);
  let palette = $state('viridis');
  let reverse = $state(false);
  let fillEnabled = $state(true);
  let showColorLegend = $state(true);
  let labelDecimals = $state(1);
  let labelExponential = $state(false);
  let labelShadow = $state(false);
  let lineColor = $state('#2b2b2b');
  let lineWidth = $state(1);
  let lineSmoothing = $state(0);
  let lineDash = $state<ContourLineDash>('solid');
  let showContourLabels = $state(true);
  let contourLabelSize = $state(11);
  let connection = $state<Connection>('polygon');
  let rebuildNonce = $state(0);

  const CONTOUR_DASHES: ContourLineDash[] = ['solid', 'dash', 'dot', 'dashdot', 'longdash'];

  function normalizeContourDash(value: unknown): ContourLineDash {
    return CONTOUR_DASHES.includes(value as ContourLineDash)
      ? (value as ContourLineDash)
      : 'solid';
  }

  function clampContourLabelSize(value: unknown): number {
    const num = Number(value);
    if (!Number.isFinite(num)) return 11;
    return Math.min(24, Math.max(6, Math.round(num)));
  }

  const tabs: Array<{ id: Tab; label: string; code: string; icon: any }> = [
    { id: 'interp', label: '插值', code: '01', icon: Grid3x3 },
    { id: 'levels', label: '等值线', code: '02', icon: Layers },
    { id: 'colors', label: '颜色', code: '03', icon: Palette },
    { id: 'surface', label: '曲面', code: '04', icon: Box },
  ];

  const railModules = [
    {
      key: 'contour',
      label: '等值线',
      icon: MapIcon,
      available: true,
      ariaLabel: '等值线图',
      title: '等值线与 3D 曲面工作区',
    },
    {
      key: 'xy',
      label: 'XY 图',
      icon: ChartLine,
      available: true,
      ariaLabel: '二维 XY 图',
      title: '二维 XY 多轴图表工作区（新增）',
    },
    {
      key: 'data',
      label: '数据',
      icon: Database,
      available: false,
      ariaLabel: '数据（规划中）',
      title: '数据浏览器与派生列 · 规划中，点击查看功能蓝图',
    },
    {
      key: 'analysis',
      label: '分析',
      icon: FlaskConical,
      available: false,
      ariaLabel: '分析（规划中）',
      title: '扩展分析工具 · 规划中，点击查看功能蓝图',
    },
    {
      key: 'pages',
      label: '排版',
      icon: LayoutDashboard,
      available: false,
      ariaLabel: '排版（规划中）',
      title: '页面排版与绘图对象 · 规划中，点击查看功能蓝图',
    },
    {
      key: 'automation',
      label: '自动化',
      icon: Workflow,
      available: false,
      ariaLabel: '自动化（规划中）',
      title: '批处理、脚本与报告自动化 · 规划中，点击查看功能蓝图',
    },
  ];

  let activeView = $derived(views.find((view) => view.id === activeViewId) ?? null);

  let operandChoices = $derived.by<OperandChoice[]>(() => {
    const list: OperandChoice[] = [];
    for (const source of datasets) {
      const ready = views.some(
        (view) => view.kind === 'source' && view.datasetId === source.id && view.grid,
      );
      list.push({
        id: source.id,
        label: source.sourceName,
        meta: ready ? '原始图 · 已网格化' : '原始图 · 待网格化',
      });
    }
    for (const view of views) {
      if (view.kind === 'derived' && view.grid) {
        list.push({ id: view.id, label: view.name, meta: '派生图' });
      }
    }
    return list;
  });

  let activeOperandId = $derived.by(() => {
    if (!activeView) return dataset?.id ?? '';
    return activeView.kind === 'source' ? activeView.datasetId : activeView.id;
  });

  function operandName(id: string): string {
    return (
      operandChoices.find((item) => item.id === id)?.label ??
      views.find((view) => view.id === id)?.name ??
      id
    );
  }

  let showAux = $derived(pageMode === 'section' || Boolean(wot && wot.x.length > 0));

  let curveDomain = $derived.by<MapDomain | null>(() => {
    const g = grid;
    if (!g || g.x.length < 2 || g.y.length < 2) return null;
    const xmin = Math.min(...g.x);
    const xmax = Math.max(...g.x);
    const ymin = Math.min(...g.y);
    const ymax = Math.max(...g.y);
    if (![xmin, xmax, ymin, ymax].every(Number.isFinite)) return null;
    return { xmin, xmax, ymin, ymax };
  });

  let curvesOwnerView = '';
  let lastOverlayCurveCount = 0;
  $effect(() => {
    const viewId = activeViewId;
    const count = overlayCurves.length;
    if (viewId !== curvesOwnerView) {
      curvesOwnerView = viewId;
      lastOverlayCurveCount = count;
      return;
    }
    if (count > lastOverlayCurveCount) showCurves = true;
    lastOverlayCurveCount = count;
  });

  let mapTitle = $derived.by(() => {
    if (resultLabel) return resultLabel;
    if (!map) return '等值线与曲面工作区';
    const unit = map.zUnit?.trim() ?? '';
    if (!unit) return map.zName;
    return map.zName.toLowerCase().includes(unit.toLowerCase())
      ? map.zName
      : `${map.zName} · ${unit}`;
  });

  function interpKey(options: InterpOptions): string {
    return [
      options.method ?? 'linear',
      options.nx,
      options.ny,
      options.alignToTicks ? 1 : 0,
      options.xTick ?? '',
      options.yTick ?? '',
    ].join('|');
  }

  function mapStyleSignature(source: XyzDataset): string {
    return [
      levelExpression,
      autoMode,
      autoCount,
      palette,
      reverse,
      fillEnabled,
      showColorLegend,
      labelDecimals,
      labelExponential,
      labelShadow,
      lineColor,
      lineWidth,
      lineSmoothing,
      rebuildNonce,
      source.id,
      source.xName,
      source.xUnit,
      source.yName,
      source.yUnit,
      source.zName,
      source.zUnit,
    ].join('\u001f');
  }

  function surfaceKey(
    style: SurfaceStyle,
    colorscale: Array<[number, string]>,
    zmin: number,
    zmax: number,
    maxDim: number,
  ) {
    return JSON.stringify([style, colorscale, zmin, zmax, maxDim]);
  }

  function wotSignature(series: Series | null) {
    return series ? JSON.stringify([series.name, series.x, series.y, series.labels]) : '';
  }

  function sameGrid(a: Grid | null | undefined, b: Grid | null | undefined) {
    if (a === b) return true;
    if (!a || !b) return false;
    if (a.nx !== b.nx || a.ny !== b.ny || a.x.length !== b.x.length || a.y.length !== b.y.length) {
      return false;
    }
    for (let i = 0; i < a.x.length; i += 1) {
      if (a.x[i] !== b.x[i]) return false;
    }
    for (let i = 0; i < a.y.length; i += 1) {
      if (a.y[i] !== b.y[i]) return false;
    }
    if (a.z.length !== b.z.length) return false;
    for (let i = 0; i < a.z.length; i += 1) {
      const va = a.z[i];
      const vb = b.z[i];
      if (va === vb) continue;
      if (typeof va !== 'number' || typeof vb !== 'number') return false;
      if (Number.isNaN(va) && Number.isNaN(vb)) continue;
      if (Math.abs(va - vb) > 1e-9) return false;
    }
    return true;
  }

  function setBoundedCache<T>(cache: Map<string, T>, key: string, value: T) {
    cache.delete(key);
    cache.set(key, value);
    while (cache.size > VIEW_CACHE_LIMIT) {
      const oldest = cache.keys().next().value as string | undefined;
      if (!oldest || oldest === key) break;
      cache.delete(oldest);
    }
  }

  function cloneCurves(list: OverlayCurve[]): OverlayCurve[] {
    // 显式字段 + untrack：避免对响应式代理逐元素展开触发 ownKeys 陷阱，
    // 也避免外层 $effect 订阅到成千上万个点位字段信号。
    return untrack(() =>
      list.map((curve) => ({
        id: curve.id,
        name: curve.name,
        points: curve.points.map((point) => ({
          x: point.x,
          y: point.y,
          label: point.label,
        })),
        color: curve.color,
        width: curve.width,
        dash: curve.dash,
        showMarkers: curve.showMarkers,
        visible: curve.visible,
        showLabels: curve.showLabels,
      })),
    );
  }

  function cloneOverlayPoints(list: OverlayPoint[]): OverlayPoint[] {
    return untrack(() =>
      list.map((point) => ({
        x: point.x,
        y: point.y,
        size: point.size,
        label: point.label,
      })),
    );
  }

  function captureStyle(): ViewStyle {
    return {
      interpOptions: { ...interpOptions },
      levelExpression,
      autoMode,
      autoCount,
      palette,
      reverse,
      fillEnabled,
      showColorLegend,
      labelDecimals,
      labelExponential,
      labelShadow,
      lineColor,
      lineWidth,
      lineSmoothing,
      lineDash,
      showContourLabels,
      contourLabelSize,
      connection,
      surfaceStyle: { ...surfaceStyle },
      viewMode,
      overlayCurves: cloneCurves(overlayCurves),
      showCurves,
      overlayPoints: cloneOverlayPoints(overlayPoints),
      showOverlay,
      overlayMode,
      overlayLabels,
      overlayLegend,
      overlayName,
      showScatter,
      showExtremes,
    };
  }

  function applyStyle(style: ViewStyle) {
    interpOptions = { ...style.interpOptions };
    levelExpression = style.levelExpression;
    autoMode = style.autoMode;
    autoCount = style.autoCount;
    palette = style.palette;
    reverse = style.reverse;
    fillEnabled = style.fillEnabled;
    showColorLegend = style.showColorLegend;
    labelDecimals = style.labelDecimals;
    labelExponential = style.labelExponential;
    labelShadow = style.labelShadow;
    lineColor = style.lineColor;
    lineWidth = style.lineWidth;
    lineSmoothing = style.lineSmoothing;
    lineDash = normalizeContourDash(style.lineDash);
    showContourLabels = style.showContourLabels !== false;
    contourLabelSize = clampContourLabelSize(style.contourLabelSize);
    connection = style.connection;
    surfaceStyle = { ...style.surfaceStyle };
    viewMode = style.viewMode;
    overlayCurves = cloneCurves(style.overlayCurves ?? []);
    showCurves = Boolean(style.showCurves) && overlayCurves.length > 0;
    overlayPoints = cloneOverlayPoints(style.overlayPoints ?? []);
    showOverlay = Boolean(style.showOverlay) && overlayPoints.length > 0;
    overlayMode = style.overlayMode ?? 'scatter';
    overlayLabels = Boolean(style.overlayLabels);
    overlayLegend = Boolean(style.overlayLegend);
    overlayName = style.overlayName ?? '';
    showScatter = Boolean(style.showScatter);
    showExtremes = Boolean(style.showExtremes);
    overlayText = '';
  }

  function defaultStyleFor(source: XyzDataset, base: ViewStyle): ViewStyle {
    const span = source.extent.zmax - source.extent.zmin;
    const step = Math.max(1, Math.ceil((span / 10) / 5) * 5);
    return {
      ...base,
      interpOptions: { ...base.interpOptions },
      surfaceStyle: { ...base.surfaceStyle },
      levelExpression: `${source.extent.zmin.toFixed(1)},${step},${(Math.ceil(source.extent.zmax / step) * step).toFixed(1)}`,
      autoMode: 'standard',
      autoCount: 10,
      labelDecimals: span > 100 ? 0 : 1,
      viewMode: '2d',
      overlayCurves: [],
      showCurves: false,
      overlayPoints: [],
      showOverlay: false,
      overlayMode: 'scatter',
      overlayLabels: false,
      overlayLegend: false,
      overlayName: '',
      showScatter: false,
      showExtremes: false,
    };
  }

  function removeDerivedViews(rootId: string): string[] {
    const removed = new Set<string>();
    let changed = true;
    while (changed) {
      changed = false;
      for (const view of views) {
        if (
          view.kind === 'derived' &&
          !removed.has(view.id) &&
          view.operandIds?.some((id) => id === rootId || removed.has(id))
        ) {
          removed.add(view.id);
          changed = true;
        }
      }
    }
    if (removed.size > 0) {
      views = views.filter((view) => !removed.has(view.id));
      for (const id of removed) {
        operandCache.delete(id);
        mapCache.delete(id);
        surfaceCache.delete(id);
      }
    }
    return [...removed];
  }

  function activateView(id: string) {
    const target = views.find((view) => view.id === id);
    if (!target) return;
    if (activeViewId && activeViewId !== id) {
      const current = untrack(() => views.find((view) => view.id === activeViewId));
      if (current) current.style = captureStyle();
    }
    activeViewId = id;
    interpSeq += 1;
    surfaceSeq += 1;
    interpBusy = false;
    interpError = '';
    const source = datasets.find((item) => item.id === target.datasetId) ?? null;
    if (source && dataset?.id !== source.id) dataset = source;
    applyStyle(target.style);
    grid = target.grid;
    displayGrid = target.displayGrid ?? target.grid;
    hull = target.hull;
    resultLabel = target.kind === 'derived' ? target.resultLabel : '';
    map = mapCache.get(id)?.payload ?? null;
    mapError = '';
    surface = surfaceCache.get(id)?.payload ?? null;
    sectionSeries = [];
    pageMode = 'map';
    pathMode = false;
    chartMode = 'contour';
  }

  function handleImported(next: XyzDataset) {
    const baseStyle = captureStyle();
    const exists = datasets.some((item) => item.id === next.id);
    datasets = exists
      ? datasets.map((item) => (item.id === next.id ? next : item))
      : [...datasets, next];
    operandCache.delete(next.id);
    wotCache.delete(next.id);
    mapCache.delete(`src:${next.id}`);
    surfaceCache.delete(`src:${next.id}`);
    surfaceSeq += 1;
    removeDerivedViews(next.id);
    const style = defaultStyleFor(next, baseStyle);
    let sourceView = views.find(
      (view) => view.kind === 'source' && view.datasetId === next.id,
    );
    if (sourceView) {
      sourceView.name = next.sourceName;
      sourceView.grid = null;
      sourceView.displayGrid = null;
      sourceView.hull = [];
      sourceView.gridKey = undefined;
      sourceView.style = style;
    } else {
      sourceView = {
        id: `src:${next.id}`,
        kind: 'source',
        datasetId: next.id,
        name: next.sourceName,
        resultLabel: '',
        grid: null,
        displayGrid: null,
        hull: [],
        style,
      };
      views = [...views, sourceView];
    }
    activeViewId = sourceView.id;
    dataset = next;
    applyStyle(style);
    surfaceSeq += 1;
    interpBusy = false;
    interpError = '';
    grid = null;
    displayGrid = null;
    hull = [];
    resultLabel = '';
    map = null;
    wot = null;
    surface = null;
    sectionSeries = [];
    pageMode = 'map';
    pathMode = false;
    chartMode = 'contour';
    mapError = '';
  }

  function extentFromPoints(points: XyzPoint[], fallback: XyzDataset['extent']) {
    let xmin = Number.POSITIVE_INFINITY;
    let xmax = Number.NEGATIVE_INFINITY;
    let ymin = Number.POSITIVE_INFINITY;
    let ymax = Number.NEGATIVE_INFINITY;
    let zmin = Number.POSITIVE_INFINITY;
    let zmax = Number.NEGATIVE_INFINITY;
    for (const p of points) {
      if (![p.x, p.y, p.z].every(Number.isFinite)) continue;
      xmin = Math.min(xmin, p.x);
      xmax = Math.max(xmax, p.x);
      ymin = Math.min(ymin, p.y);
      ymax = Math.max(ymax, p.y);
      zmin = Math.min(zmin, p.z);
      zmax = Math.max(zmax, p.z);
    }
    return Number.isFinite(xmin)
      ? { xmin, xmax, ymin, ymax, zmin, zmax }
      : fallback;
  }

  function applyDatasetMetadata(labels: AxisLabels, convert: boolean) {
    const current = dataset;
    if (!current || activeView?.kind !== 'source') return;
    let next: XyzDataset = {
      ...current,
      xName: labels.x.name.trim() || current.xName,
      xUnit: labels.x.unit.trim(),
      yName: labels.y.name.trim() || current.yName,
      yUnit: labels.y.unit.trim(),
      zName: labels.z.name.trim() || current.zName,
      zUnit: labels.z.unit.trim(),
    };
    const convertAxis = (from: string, to: string) => {
      if (!convert) return null;
      const conversion = unitConversion(from, to);
      if (!conversion) return null;
      if (Math.abs(conversion.factor - 1) < 1e-12 && Math.abs(conversion.offset) < 1e-12) {
        return null;
      }
      return conversion;
    };
    const tx = convertAxis(current.xUnit, next.xUnit);
    const ty = convertAxis(current.yUnit, next.yUnit);
    const tz = convertAxis(current.zUnit, next.zUnit);
    const numericChanged = Boolean(tx || ty || tz);
    if (numericChanged) {
      next = {
        ...next,
        points: current.points.map((point) => ({
          ...point,
          x: tx ? convertUnitValue(point.x, tx) : point.x,
          y: ty ? convertUnitValue(point.y, ty) : point.y,
          z: tz ? convertUnitValue(point.z, tz) : point.z,
        })),
      };
      if (current.matrix) {
        next = {
          ...next,
          matrix: {
            ...current.matrix,
            x: tx
              ? current.matrix.x.map((value) => convertUnitValue(value, tx))
              : [...current.matrix.x],
            y: ty
              ? current.matrix.y.map((value) => convertUnitValue(value, ty))
              : [...current.matrix.y],
            z: current.matrix.z.map((value) =>
              value === null ? null : tz ? convertUnitValue(value, tz) : value,
            ),
          },
        };
      }
      next.extent = extentFromPoints(next.points, current.extent);
      if (tz) {
        const span = Math.abs(next.extent.zmax - next.extent.zmin);
        autoMode = 'standard';
        autoCount = 10;
        levelExpression = '';
        labelDecimals = span >= 100 ? 0 : span >= 10 ? 1 : span >= 1 ? 2 : span >= 0.1 ? 3 : 4;
      }
    }

    datasets = datasets.map((item) => (item.id === next.id ? next : item));
    dataset = next;

    if (numericChanged) {
      wotCache.delete(next.id);
      operandCache.delete(next.id);
      removeDerivedViews(next.id);
      const sourceView = views.find(
        (view) => view.kind === 'source' && view.datasetId === next.id,
      );
      if (sourceView) {
        sourceView.grid = null;
        sourceView.displayGrid = null;
        sourceView.hull = [];
        sourceView.gridKey = undefined;
        activateView(sourceView.id);
      }
    } else {
      rebuildNonce += 1;
    }
  }

  async function handleBandColorChange(index: number, color: string) {
    if (!map) return;
    const colors = map.bands.map((band) => band.color);
    colors[index] = color;
    const stops: ColorStop[] = colors.map((value, i) => [
      colors.length === 1 ? 0 : i / (colors.length - 1),
      value,
    ]);
    const name = `custom-${dataset?.id ?? 'map'}`;
    try {
      await saveColormap(name, stops);
      if (!paletteNames.includes(name)) paletteNames = [...paletteNames, name];
      palette = name;
      rebuildNonce += 1;
    } catch (err) {
      mapError = errorMessage(err);
    }
  }

  function redistributeColors() {
    palette = 'viridis';
    rebuildNonce += 1;
  }

  function startDrag(event: PointerEvent) {
    dragging = true;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  function dragSplit(event: PointerEvent) {
    if (!dragging || !splitEl) return;
    const rect = splitEl.getBoundingClientRect();
    mapRatio = Math.max(50, Math.min(85, ((event.clientY - rect.top) / rect.height) * 100));
  }

  function endDrag(event: PointerEvent) {
    dragging = false;
    (event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
  }

  async function generateConst(expression: string, axis: 'x' | 'y') {
    if (!grid) return;
    try {
      sectionSeries = await constSection(grid, axis, expression);
      pageMode = 'section';
      sectionOpen = false;
    } catch (err) {
      mapError = errorMessage(err);
    }
  }

  async function generateCurve(path: Array<[number, number]>, mode: CurveMode) {
    if (!grid) return;
    try {
      const series = await curveSection(grid, path, 200, mode);
      sectionSeries = [series];
      pageMode = 'section';
      sectionOpen = false;
    } catch (err) {
      mapError = errorMessage(err);
    }
  }

  function startPath() {
    pathPoints = [];
    pathMode = true;
    pageMode = 'map';
    sectionOpen = false;
  }

  function endPath() {
    pathMode = false;
    void generateCurve(pathPoints, 'arc');
    pathPoints = [];
  }

  function handlePathClick(x: number, y: number) {
    pathPoints = [...pathPoints, [x, y]];
  }

  async function resolveOperand(id: string): Promise<MapOperand> {
    const cached = operandCache.get(id);
    if (cached) return cached;
    const derived = views.find((view) => view.id === id && view.kind === 'derived');
    if (derived?.grid) {
      const operand: MapOperand = {
        grid: derived.grid,
        displayGrid: derived.displayGrid ?? derived.grid,
        hull: derived.hull,
      };
      operandCache.set(id, operand);
      return operand;
    }
    const source = datasets.find((item) => item.id === id);
    if (!source) throw new Error('未找到用于运算的图件');
    const sourceView = views.find(
      (view) => view.kind === 'source' && view.datasetId === id,
    );
    if (sourceView?.grid) {
      const operand: MapOperand = {
        grid: sourceView.grid,
        displayGrid: sourceView.displayGrid ?? sourceView.grid,
        hull: sourceView.hull,
      };
      operandCache.set(id, operand);
      return operand;
    }
    if (dataset?.id === id && grid) {
      const operand: MapOperand = {
        grid,
        displayGrid: displayGrid ?? grid,
        hull,
      };
      operandCache.set(id, operand);
      return operand;
    }
    const options: InterpOptions = sourceView?.style.interpOptions ?? {
      nx: 300,
      ny: 180,
      alignToTicks: false,
      xTick: null,
      yTick: null,
      method: 'linear',
    };
    const result = source.matrix
      ? await matrixGrid(source.matrix)
      : await interpolateGrid(source.points, options);
    if (sourceView) {
      sourceView.grid = result.grid;
      sourceView.displayGrid = result.displayGrid;
      sourceView.hull = result.hull;
      sourceView.gridKey = source.matrix ? 'matrix' : interpKey(options);
    }
    const operand: MapOperand = {
      grid: result.grid,
      displayGrid: result.displayGrid,
      hull: result.hull,
    };
    operandCache.set(id, operand);
    return operand;
  }

  function contextDatasetForOperand(id: string): XyzDataset | null {
    const direct = datasets.find((item) => item.id === id);
    if (direct) return direct;
    const view = views.find((item) => item.id === id);
    if (view) return datasets.find((item) => item.id === view.datasetId) ?? null;
    return dataset;
  }

  function serializeOverlayPoints(points: OverlayPoint[]) {
    return points
      .map((point) => {
        const size = point.size !== null && Number.isFinite(point.size) ? String(point.size) : '';
        if (point.label) return `${point.x},${point.y},${size},${point.label}`;
        return size ? `${point.x},${point.y},${size}` : `${point.x},${point.y}`;
      })
      .join('\n');
  }

  function openOverlayEditor() {
    if (overlayPoints.length > 0) overlayText = serializeOverlayPoints(overlayPoints);
    overlayOpen = true;
  }

  function applyOverlayPoints(points: OverlayPoint[], append = false) {
    overlayPoints = append
      ? [...overlayPoints, ...points].slice(0, 5000)
      : points;
    showOverlay = true;
  }

  function toggleOverlayCurve(id: string) {
    overlayCurves = overlayCurves.map((curve) =>
      curve.id === id ? { ...curve, visible: curve.visible === false } : curve,
    );
  }

  function toggleOverlayCurveLabels(id: string) {
    overlayCurves = overlayCurves.map((curve) =>
      curve.id === id ? { ...curve, showLabels: !curve.showLabels } : curve,
    );
  }

  function setOverlayCurveColor(id: string, color: string) {
    overlayCurves = overlayCurves.map((curve) =>
      curve.id === id ? { ...curve, color } : curve,
    );
  }

  function removeOverlayCurve(id: string) {
    overlayCurves = overlayCurves.filter((curve) => curve.id !== id);
  }

  function clearOverlay() {
    overlayPoints = [];
    showOverlay = false;
    overlayLabels = false;
    overlayLegend = false;
    overlayName = '';
    overlayText = '';
  }

  function closeView(viewId: string) {
    const target = views.find((view) => view.id === viewId);
    if (!target) return;
    const contextDatasetId = target.datasetId;
    const removed = new Set<string>([viewId]);
    if (target.kind === 'source') {
      for (const view of views) {
        if (view.kind === 'source' && view.datasetId === target.datasetId) {
          removed.add(view.id);
        }
      }
    }
    let changed = true;
    while (changed) {
      changed = false;
      for (const view of views) {
        if (view.kind !== 'derived' || removed.has(view.id)) continue;
        const dependsOnRemoved =
          view.operandIds?.some(
            (id) =>
              removed.has(id) ||
              (target.kind === 'source' && id === target.datasetId),
          ) ||
          (target.kind === 'source' && view.datasetId === target.datasetId);
        if (dependsOnRemoved) {
          removed.add(view.id);
          changed = true;
        }
      }
    }
    const closingActive = Boolean(activeViewId) && removed.has(activeViewId);
    if (activeViewId && !closingActive) {
      const current = untrack(() => views.find((view) => view.id === activeViewId));
      if (current) current.style = captureStyle();
    }

    const removedDatasetIds = new Set<string>();
    for (const view of views) {
      if (removed.has(view.id) && view.kind === 'source') {
        removedDatasetIds.add(view.datasetId);
      }
    }
    if (target.kind === 'source') removedDatasetIds.add(target.datasetId);

    for (const id of removed) {
      operandCache.delete(id);
      mapCache.delete(id);
      surfaceCache.delete(id);
    }
    for (const id of removedDatasetIds) {
      operandCache.delete(id);
      wotCache.delete(id);
      mapCache.delete(`src:${id}`);
      surfaceCache.delete(`src:${id}`);
    }

    const nextViews = views.filter((view) => !removed.has(view.id));
    const nextDatasets = datasets.filter((item) => !removedDatasetIds.has(item.id));
    views = nextViews;
    datasets = nextDatasets;

    if (!closingActive) return;

    buildSeq += 1;
    interpSeq += 1;
    surfaceSeq += 1;
    const nextView =
      nextViews.find((view) => view.datasetId === contextDatasetId) ??
      nextViews.find((view) => view.kind === 'source') ??
      nextViews[0];
    if (nextView) {
      activeViewId = '';
      activateView(nextView.id);
      return;
    }

    activeViewId = '';
    dataset = null;
    grid = null;
    displayGrid = null;
    hull = [];
    map = null;
    surface = null;
    wot = null;
    resultLabel = '';
    mapError = '';
    mapBusy = false;
    interpBusy = false;
    interpError = '';
    sectionSeries = [];
    pageMode = 'map';
    pathMode = false;
    chartMode = 'contour';
    activeTab = 'levels';
    overlayCurves = [];
    showCurves = false;
    overlayPoints = [];
    showOverlay = false;
    overlayName = '';
    overlayText = '';
    showExtremes = false;
    showScatter = false;
    mapCache.clear();
    surfaceCache.clear();
    operandCache.clear();
    wotCache.clear();
  }

  function applyMapOp(result: MapOpResult, label: string, meta: MapOpMeta) {
    if (activeViewId) {
      const current = untrack(() => views.find((view) => view.id === activeViewId));
      if (current) current.style = captureStyle();
    }
    const baseStyle = captureStyle();
    const style: ViewStyle = {
      ...baseStyle,
      interpOptions: { ...baseStyle.interpOptions },
      surfaceStyle: { ...baseStyle.surfaceStyle },
      autoMode: 'standard',
      autoCount: 10,
      levelExpression: '',
      overlayCurves: [],
      showCurves: false,
      overlayPoints: [],
      showOverlay: false,
      overlayMode: 'scatter',
      overlayLabels: false,
      overlayLegend: false,
      overlayName: '',
      showScatter: false,
      showExtremes: false,
    };
    const context = contextDatasetForOperand(meta.operandIds[0]);
    const id = `derived:${++derivedSeq}`;
    const view: MapView = {
      id,
      kind: 'derived',
      datasetId: context?.id ?? dataset?.id ?? '',
      name: meta.shortName,
      resultLabel: label,
      grid: result.grid,
      displayGrid: result.displayGrid,
      hull: result.hull,
      style,
      op: meta.op,
      operandIds: meta.operandIds,
    };
    views = [...views, view];
    operandCache.set(id, {
      grid: result.grid,
      displayGrid: result.displayGrid,
      hull: result.hull,
    });
    mapCache.delete(id);
    surfaceCache.delete(id);
    activateView(id);
    activeTab = 'levels';
  }

  function datasetCsv(source: XyzDataset): string {
    const lines = ['x,y,z,wot'];
    for (const point of source.points) {
      lines.push(`${point.x},${point.y},${point.z},${point.wotMark ?? ''}`);
    }
    return `${lines.join('\n')}\n`;
  }

  function parseDatasetCsv(content: string, meta: SavedProject['datasets'][number]): XyzDataset {
    const marks: Record<string, WotMark> = {
      start: 'start',
      via: 'via',
      end: 'end',
      startQuiet: 'startQuiet',
      viaQuiet: 'viaQuiet',
      endQuiet: 'endQuiet',
    };
    const points = content
      .split(/\r?\n/)
      .slice(1)
      .map((line) => line.trim())
      .filter(Boolean)
      .map((line) => {
        const [xs, ys, zs, mark] = line.split(',');
        const x = Number(xs);
        const y = Number(ys);
        const z = Number(zs);
        if (![x, y, z].every(Number.isFinite)) return null;
        return {
          x,
          y,
          z,
          wotMark: marks[(mark ?? '').trim()] ?? null,
          label: null,
        };
      })
      .filter((point): point is NonNullable<typeof point> => point !== null);
    return {
      ...meta,
      points,
    };
  }

  function styleFromSaved(saved: SavedProject['maps'][number]): ViewStyle {
    const nx = Math.min(2000, Math.max(2, saved.interp.nx));
    const ny = Math.min(2000, Math.max(2, saved.interp.ny));
    return {
      interpOptions: {
        ...saved.interp,
        nx,
        ny,
        method: saved.interp.method ?? 'linear',
      },
      levelExpression: saved.levelExpression,
      autoMode: saved.autoMode,
      autoCount: saved.autoCount,
      palette: saved.palette,
      reverse: saved.reverse,
      fillEnabled: saved.fillEnabled,
      showColorLegend: saved.showColorLegend,
      labelDecimals: saved.labelDecimals,
      labelExponential: saved.labelExponential,
      labelShadow: saved.labelShadow,
      lineColor: saved.lineColor,
      lineWidth: saved.lineWidth,
      lineSmoothing: saved.lineSmoothing,
      lineDash: normalizeContourDash(saved.lineDash),
      showContourLabels: saved.showContourLabels !== false,
      contourLabelSize: clampContourLabelSize(saved.contourLabelSize),
      connection: saved.connection,
      surfaceStyle: { ...saved.surfaceStyle },
      viewMode: saved.viewMode,
      overlayCurves: cloneCurves(saved.overlayCurves ?? []),
      showCurves: Boolean(saved.showCurves) && (saved.overlayCurves?.length ?? 0) > 0,
      overlayPoints: cloneOverlayPoints(saved.overlayPoints ?? []),
      showOverlay: Boolean(saved.showOverlay) && (saved.overlayPoints?.length ?? 0) > 0,
      overlayMode: saved.overlayMode ?? 'scatter',
      overlayLabels: Boolean(saved.overlayLabels),
      overlayLegend: Boolean(saved.overlayLegend),
      overlayName: saved.overlayName ?? '',
      showScatter: Boolean(saved.showScatter),
      showExtremes: Boolean(saved.showExtremes),
    };
  }

  async function handleProjectSave(path: string) {
    if (!dataset || !grid) throw new Error('请先导入数据并生成网格');
    const active = untrack(() => views.find((view) => view.id === activeViewId));
    if (active) {
      active.style = captureStyle();
      active.grid = grid;
      active.displayGrid = displayGrid ?? grid;
      active.hull = hull;
      if (active.kind === 'derived') active.resultLabel = resultLabel;
    }
    const maps: SavedProject['maps'] = [];
    for (const view of views) {
      if (!view.grid) continue;
      const style = view.style;
      maps.push({
        datasetId: view.datasetId,
        viewId: view.id,
        viewName: view.name,
        viewKind: view.kind,
        operandIds: view.operandIds,
        op: view.op,
        grid: view.grid,
        displayGrid: view.displayGrid ?? view.grid,
        hull: view.hull,
        resultLabel: view.kind === 'derived' ? view.resultLabel || undefined : undefined,
        interp: style.interpOptions,
        levelExpression: style.levelExpression,
        autoMode: style.autoMode,
        autoCount: style.autoCount,
        palette: style.palette,
        reverse: style.reverse,
        fillEnabled: style.fillEnabled,
        showColorLegend: style.showColorLegend,
        labelDecimals: style.labelDecimals,
        labelExponential: style.labelExponential,
        labelShadow: style.labelShadow,
        lineColor: style.lineColor,
        lineWidth: style.lineWidth,
        lineSmoothing: style.lineSmoothing,
        lineDash: style.lineDash,
        showContourLabels: style.showContourLabels,
        contourLabelSize: style.contourLabelSize,
        connection: style.connection,
        surfaceStyle: style.surfaceStyle,
        viewMode: style.viewMode,
        overlayCurves: cloneCurves(style.overlayCurves ?? []),
        showCurves: Boolean(style.showCurves),
        overlayPoints: cloneOverlayPoints(style.overlayPoints ?? []),
        showOverlay: Boolean(style.showOverlay),
        overlayMode: style.overlayMode ?? 'scatter',
        overlayLabels: Boolean(style.overlayLabels),
        overlayLegend: Boolean(style.overlayLegend),
        overlayName: style.overlayName ?? '',
        showScatter: Boolean(style.showScatter),
        showExtremes: Boolean(style.showExtremes),
      });
    }
    const manifest: SavedProject = {
      version: 1,
      currentId: dataset.id,
      currentViewId: activeViewId,
      datasets: datasets.map((source) => ({
        id: source.id,
        sourceName: source.sourceName,
        xName: source.xName,
        xUnit: source.xUnit,
        yName: source.yName,
        yUnit: source.yUnit,
        zName: source.zName,
        zUnit: source.zUnit,
        extent: source.extent,
        ...(source.matrix ? { matrix: source.matrix } : {}),
      })),
      maps,
      pages: [{ kind: 'map', mapId: dataset.id }],
      sectionSeries,
    };
    const files: ProjectFile[] = datasets.map((source) => ({
      path: `data/${source.id}.csv`,
      content: datasetCsv(source),
    }));
    await saveProject(path, JSON.stringify(manifest), files);
  }

  async function handleProjectOpen(path: string) {
    const bundle = await loadProject(path);
    const manifest = JSON.parse(bundle.manifest) as SavedProject;
    if (manifest.version !== 1) throw new Error('工程版本不受支持');
    const loaded = manifest.datasets.map((meta) => {
      const file = bundle.files.find((item) => item.path === `data/${meta.id}.csv`);
      if (!file) throw new Error(`工程缺少 ${meta.id} 的数据文件`);
      return parseDatasetCsv(file.content, meta);
    });
    if (loaded.length === 0) throw new Error('工程没有数据集');
    interpSeq += 1;
    buildSeq += 1;
    surfaceSeq += 1;
    interpBusy = false;
    interpError = '';
    operandCache.clear();
    wotCache.clear();
    mapCache.clear();
    surfaceCache.clear();
    const baseStyle = captureStyle();
    const nextViews: MapView[] = [];
    for (const saved of manifest.maps ?? []) {
      const source = loaded.find((item) => item.id === saved.datasetId);
      if (!source || !saved.grid) continue;
      const kind: ViewKind = saved.viewKind ?? 'source';
      const id =
        saved.viewId ??
        (kind === 'source'
          ? `src:${saved.datasetId}`
          : `derived:${nextViews.filter((view) => view.kind === 'derived').length + 1}`);
      if (nextViews.some((view) => view.id === id)) continue;
      const style = styleFromSaved(saved);
      const gridData = saved.grid;
      const displayGridData = saved.displayGrid ?? gridData;
      const hullData = saved.hull ?? [];
      nextViews.push({
        id,
        kind,
        datasetId: saved.datasetId,
        name:
          saved.viewName ??
          (kind === 'derived' ? saved.resultLabel ?? '派生图' : source.sourceName),
        resultLabel: saved.resultLabel ?? '',
        grid: gridData,
        displayGrid: displayGridData,
        hull: hullData,
        ...(kind === 'source' ? { gridKey: interpKey(style.interpOptions) } : {}),
        style,
        op: saved.op,
        operandIds: saved.operandIds,
      });
      operandCache.set(kind === 'source' ? saved.datasetId : id, {
        grid: gridData,
        displayGrid: displayGridData,
        hull: hullData,
      });
    }
    for (const source of loaded) {
      if (
        !nextViews.some(
          (view) => view.kind === 'source' && view.datasetId === source.id,
        )
      ) {
        nextViews.push({
          id: `src:${source.id}`,
          kind: 'source',
          datasetId: source.id,
          name: source.sourceName,
          resultLabel: '',
          grid: null,
          displayGrid: null,
          hull: [],
          style: defaultStyleFor(source, baseStyle),
        });
      }
    }
    let maxDerived = 0;
    for (const view of nextViews) {
      const match = /^derived:(\d+)$/.exec(view.id);
      if (match) maxDerived = Math.max(maxDerived, Number(match[1]));
    }
    derivedSeq = maxDerived;
    datasets = loaded;
    views = nextViews;
    activeViewId = '';
    const current = loaded.find((item) => item.id === manifest.currentId) ?? loaded[0];
    dataset = current;
    const activeId =
      (manifest.currentViewId && nextViews.some((view) => view.id === manifest.currentViewId)
        ? manifest.currentViewId
        : null) ??
      nextViews.find(
        (view) => view.kind === 'source' && view.datasetId === current.id,
      )?.id ??
      nextViews[0]?.id ??
      '';
    const loadedSections = manifest.sectionSeries ?? [];
    activateView(activeId);
    sectionSeries = loadedSections;
  }

  async function handleExport(format: ExportFormat, path: string) {
    try {
      const plots = Array.from(document.querySelectorAll('.js-plotly-plot')).filter(
        (node) => (node as HTMLElement).offsetParent !== null,
      ) as any[];
      const node = pageMode === 'section' ? plots.at(-1) : plots[0];
      if (!node) throw new Error('当前页面没有可导出的图表');
      let dataUrl = await (Plotly as any).toImage(node, {
        format,
        width: node.clientWidth,
        height: node.clientHeight,
        scale: 2,
      });
      if (format === 'svg' && !dataUrl.includes(';base64,')) {
        const svg = decodeURIComponent(dataUrl.slice(dataUrl.indexOf(',') + 1));
        const bytes = new TextEncoder().encode(svg);
        let binary = '';
        for (const byte of bytes) binary += String.fromCharCode(byte);
        dataUrl = `data:image/svg+xml;base64,${btoa(binary)}`;
      }
      await writeExport(path, dataUrl);
    } catch (err) {
      mapError = errorMessage(err);
      throw err;
    }
  }

  function printPage() {
    window.print();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!event.ctrlKey) return;
    if (event.key === '2') {
      event.preventDefault();
      viewMode = '2d';
    } else if (event.key === '3') {
      event.preventDefault();
      viewMode = '3d';
    }
  }

  $effect(() => {
    const id = activeViewId;
    const style = captureStyle();
    if (!id) return;
    // 只在 untrack 内写回 view.style：避免读取刚要写入的 view.style 信号而自我触发。
    untrack(() => {
      const view = views.find((item) => item.id === id);
      if (view) view.style = style;
    });
  });

  $effect(() => {
    const source = dataset;
    const viewId = activeViewId;
    if (!source || !viewId) return;
    const view = untrack(() => views.find((item) => item.id === viewId));
    if (!view || view.kind !== 'source' || view.datasetId !== source.id) return;
    const options = { ...interpOptions };
    const matrix = source.matrix ?? null;
    const key = matrix ? 'matrix' : interpKey(options);
    if (view.grid && view.gridKey === key) return;

    const seq = ++interpSeq;
    interpBusy = true;
    interpError = '';
    (matrix ? matrixGrid(matrix) : interpolateGrid(source.points, options))
      .then((next) => {
        if (seq !== interpSeq) return;
        const target = views.find((item) => item.id === viewId);
        if (!target) return;
        target.grid = next.grid;
        target.displayGrid = next.displayGrid;
        target.hull = next.hull;
        target.gridKey = key;
        operandCache.set(source.id, {
          grid: next.grid,
          displayGrid: next.displayGrid,
          hull: next.hull,
        });
        if (activeViewId === viewId) {
          grid = next.grid;
          displayGrid = next.displayGrid;
          hull = next.hull;
          resultLabel = '';
        }
      })
      .catch((err) => {
        if (seq !== interpSeq) return;
        interpError = errorMessage(err);
        const target = views.find((item) => item.id === viewId);
        if (target) {
          target.grid = null;
          target.displayGrid = null;
          target.hull = [];
          target.gridKey = undefined;
        }
        operandCache.delete(source.id);
        if (activeViewId === viewId) {
          mapError = interpError;
          grid = null;
          displayGrid = null;
          hull = [];
          resultLabel = '';
          map = null;
        }
      })
      .finally(() => {
        if (seq === interpSeq) interpBusy = false;
      });
  });

  $effect(() => {
    const source = dataset;
    if (!source) return;
    const id = source.id;
    const cached = wotCache.get(id);
    if (cached) {
      wot = cached;
      return;
    }
    wot = null;
    buildWot(source)
      .then((series) => {
        wotCache.set(id, series);
        if (dataset?.id === id) wot = series;
      })
      .catch((err) => {
        mapError = errorMessage(err);
      });
  });

  $effect(() => {
    const requestSeq = ++surfaceSeq;
    if (!dataset || !map || viewMode !== '3d') return;
    const current = grid;
    if (!current) return;
    const viewId = activeViewId;
    const style = surfaceStyle;
    const colorscale = map.colorscale;
    const zmin = map.zmin;
    const zmax = map.zmax;
    const key = surfaceKey(style, colorscale, zmin, zmax, renderMaxDim);
    const cached = viewId ? surfaceCache.get(viewId) : undefined;
    if (cached && sameGrid(cached.grid, current) && cached.styleKey === key) {
      surface = cached.payload;
      return;
    }
    if (viewId) surfaceCache.delete(viewId);
    buildSurface({
      grid: current,
      style,
      colorscale,
      zmin,
      zmax,
      maxDim: renderMaxDim,
    })
      .then((next) => {
        if (requestSeq !== surfaceSeq) return;
        surface = next;
        if (viewId) {
          setBoundedCache(surfaceCache, viewId, {
            payload: next,
            grid: current,
            styleKey: key,
          });
        }
      })
      .catch((err) => {
        if (requestSeq !== surfaceSeq) return;
        mapError = errorMessage(err);
      });
  });

  $effect(() => {
    const requestSeq = ++buildSeq;
    if (!dataset || !grid) {
      mapBusy = false;
      return;
    }
    void activeViewId;
    void wot;
    void levelExpression;
    void autoMode;
    void autoCount;
    void palette;
    void reverse;
    void fillEnabled;
    void showColorLegend;
    void labelDecimals;
    void labelExponential;
    void labelShadow;
    void lineColor;
    void lineWidth;
    void lineSmoothing;
    void rebuildNonce;

    const current = displayGrid ?? grid;
    const currentHull = hull;
    const source = dataset;
    const wotSeries = wot;
    const viewId = activeViewId;
    const styleKey = mapStyleSignature(source);
    const hullKey = JSON.stringify(currentHull);
    const wotKey = wotSignature(wotSeries);
    const cached = viewId ? mapCache.get(viewId) : undefined;
    if (
      cached &&
      sameGrid(cached.grid, current) &&
      cached.hullKey === hullKey &&
      cached.wotKey === wotKey &&
      cached.styleKey === styleKey
    ) {
      map = cached.payload;
      mapBusy = false;
      mapError = '';
      return;
    }
    if (viewId) mapCache.delete(viewId);
    mapBusy = true;
    mapError = '';
    const timer = setTimeout(async () => {
      try {
        const result = await buildMap({
          grid: current,
          hull: currentHull,
          levelExpression,
          autoMode,
          autoCount,
          palette,
          reverse,
          fillEnabled,
          showColorLegend,
          labelDecimals,
          labelExponential,
          labelShadow,
          lineColor,
          lineWidth,
          lineSmoothing,
          xName: source.xName,
          xUnit: source.xUnit,
          yName: source.yName,
          yUnit: source.yUnit,
          zName: source.zName,
          zUnit: source.zUnit,
          wotLine: wotSeries
            ? wotSeries.x.map((x, i) => [x, wotSeries.y[i]] as [number, number])
            : [],
          wotLabels: wotSeries?.labels ?? [],
        });
        if (requestSeq !== buildSeq) return;
        map = result;
        if (viewId) {
          setBoundedCache(mapCache, viewId, {
            payload: result,
            grid: current,
            hullKey,
            wotKey,
            styleKey,
          });
        }
        paletteNames = [...new Set([...paletteNames, ...result.paletteNames])];
      } catch (err) {
        if (requestSeq !== buildSeq) return;
        mapError = errorMessage(err);
      } finally {
        if (requestSeq === buildSeq) mapBusy = false;
      }
    }, 120);
    return () => clearTimeout(timer);
  });
</script>

<svelte:head>
  <title>unique-plotter · 工程数据工作台</title>
</svelte:head>

<svelte:window onkeydown={handleKeydown} />

<div class="flex min-h-screen bg-canvas">
  <aside class="nav-rail sticky top-0 z-40 flex h-screen w-[72px] shrink-0 flex-col items-center border-r border-white/5 py-3.5">
    <div class="flex h-11 w-11 items-center justify-center rounded-2xl bg-gradient-to-br from-[#4f7cff] to-[#1d4ed8] text-white shadow-lg shadow-blue-950/40" title="unique-plotter">
      <svg viewBox="0 0 24 24" class="h-6 w-6" fill="none" aria-hidden="true">
        <path d="M4 18.5c3.4 0 5-4.6 7.6-8 2-2.8 4.5-4.1 8.4-4.3" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
        <path d="M4 21h16" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" opacity="0.45" />
        <circle cx="16.8" cy="6.1" r="1.5" fill="currentColor" />
      </svg>
    </div>

    <nav class="mt-5 flex flex-1 flex-col items-center gap-1.5" aria-label="产品模块">
      {#each railModules as item}
        {@const Icon = item.icon}
        {@const active = item.available && ((item.key === 'contour' && chartMode === 'contour') || (item.key === 'xy' && chartMode === 'xy'))}
        <button
          class="group relative flex w-[56px] flex-col items-center gap-1.5 rounded-xl px-1 py-2.5 transition-colors {active
            ? 'bg-white/10 text-white'
            : 'text-slate-400 hover:bg-white/[0.06] hover:text-slate-100'}"
          title={item.title}
          aria-label={item.ariaLabel}
          aria-pressed={item.available ? active : undefined}
          onclick={() => {
            if (item.key === 'xy') chartMode = 'xy';
            else if (item.key === 'contour') chartMode = 'contour';
            else roadmapOpen = true;
          }}
        >
          {#if active}
            <span class="absolute -left-2 top-1/2 h-5 w-1 -translate-y-1/2 rounded-r-full bg-[#7da2ff]"></span>
          {/if}
          <Icon size={19} strokeWidth={active ? 2 : 1.7} aria-hidden="true" />
          <span class="text-[10px] font-medium leading-none">{item.label}</span>
          {#if !item.available}
            <span class="absolute right-2 top-2 h-1.5 w-1.5 rounded-full bg-amber-400/90"></span>
          {/if}
        </button>
      {/each}
    </nav>

    <div class="flex flex-col items-center gap-2.5">
      <button
        class="flex w-[56px] flex-col items-center gap-1.5 rounded-xl px-1 py-2.5 text-slate-400 transition-colors hover:bg-white/[0.06] hover:text-slate-100"
        title="功能蓝图 · 产品路线"
        aria-label="打开功能蓝图"
        onclick={() => (roadmapOpen = true)}
      >
        <Sparkles size={18} strokeWidth={1.8} aria-hidden="true" />
        <span class="text-[10px] font-medium leading-none">蓝图</span>
      </button>
      <div class="h-px w-7 bg-white/10"></div>
      <span class="flex h-8 w-8 items-center justify-center rounded-full border border-emerald-400/20 bg-emerald-400/10" title="本地计算 · 数据不出本机">
        <span class="h-1.5 w-1.5 rounded-full bg-emerald-400"></span>
      </span>
      <span class="font-mono text-[9px] font-medium tracking-wide text-slate-500">v0.1</span>
    </div>
  </aside>

  <main class="workspace-canvas flex min-h-screen min-w-0 flex-1 flex-col">
    <header class="sticky top-0 z-30 border-b border-border/80 bg-background/88 backdrop-blur-md">
      <div class="mx-auto flex h-16 max-w-[1720px] items-center gap-3 px-4 sm:px-5">
        <div class="flex shrink-0 items-center gap-3">
          <div class="leading-none">
            <h1 class="text-[15px] font-semibold tracking-[-0.02em] text-foreground">unique-plotter</h1>
            <p class="mt-1.5 hidden text-[9px] font-semibold uppercase tracking-[0.18em] text-muted-foreground sm:block">Engineering Data Studio</p>
          </div>
          <span class="hidden h-7 w-px bg-border sm:block"></span>
          <span class="hidden rounded-md bg-muted px-2 py-1 text-[10px] font-medium text-muted-foreground sm:inline-flex">{chartMode === 'xy' ? 'XY 图表工作台' : '等值线工作台'}</span>
        </div>

        <div class="mx-1 hidden h-7 w-px bg-border lg:block"></div>

        <div class="hidden min-w-0 flex-1 items-center gap-2.5 lg:flex">
          <div class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-border bg-background text-muted-foreground shadow-sm">
            {#if activeView?.kind === 'derived'}
              <Calculator size={14} strokeWidth={1.8} aria-hidden="true" />
            {:else}
              <Database size={14} strokeWidth={1.8} aria-hidden="true" />
            {/if}
          </div>
          <div class="min-w-0 leading-tight">
            <p class="text-[9px] font-semibold uppercase tracking-[0.14em] text-muted-foreground">
              当前图件 · {activeView?.kind === 'derived' ? '派生图' : '原始图'}
            </p>
            <p class="truncate text-xs font-medium text-foreground/85">
              {activeView
                ? activeView.name
                : dataset
                  ? dataset.sourceName
                  : '尚未载入图件 · 支持 CSV / ASC / TXT'}
            </p>
          </div>
          {#if activeView?.kind === 'derived'}
            <span class="chip ml-1 shrink-0">
              <span class="h-1.5 w-1.5 rounded-full bg-amber-500"></span>
              派生结果
            </span>
          {:else if dataset}
            <span class="chip ml-1 shrink-0 font-mono">
              <span class="h-1.5 w-1.5 rounded-full bg-emerald-500"></span>
              {dataset.points.length.toLocaleString()} pts
            </span>
          {/if}
        </div>

        <div class="ml-auto flex shrink-0 items-center gap-1.5">
          {#if pageMode === 'section'}
            <button class="btn-secondary" onclick={() => (pageMode = 'map')}>返回主图</button>
          {/if}
          <button class="btn-secondary" onclick={() => (projectOpen = true)} title="工程保存 / 打开">
            <FolderOpen size={14} strokeWidth={1.8} aria-hidden="true" />
            工程
          </button>
          <button class="btn-secondary" disabled={!grid} onclick={() => (sectionOpen = true)} title="从网格提取截面">
            <Scissors size={14} strokeWidth={1.8} aria-hidden="true" />
            截面
          </button>
          <button class="btn-secondary" disabled={operandChoices.length < 2} onclick={() => (opOpen = true)} title="两幅地图代数运算与效率折算组合">
            <Calculator size={14} strokeWidth={1.8} aria-hidden="true" />
            数据运算
          </button>
          <button class="btn-secondary" disabled={!map} onclick={() => (exportOpen = true)} title="导出当前图表">
            <Download size={14} strokeWidth={1.8} aria-hidden="true" />
            导出
          </button>
          <button
            class="btn-secondary border-amber-500/30 bg-amber-500/5 text-amber-800 hover:border-amber-500/45 hover:bg-amber-500/10 dark:text-amber-300"
            onclick={() => (roadmapOpen = true)}
            title="查看完整产品功能蓝图"
          >
            <Sparkles size={14} strokeWidth={1.8} aria-hidden="true" />
            功能蓝图
          </button>
          <button class="btn-primary ml-1" onclick={() => (importOpen = true)}>
            <Upload size={14} strokeWidth={2} aria-hidden="true" />
            导入数据
          </button>
        </div>
      </div>

      <div class="border-t border-border/70 bg-background/65">
        <div class="mx-auto flex h-11 max-w-[1720px] items-center gap-2 px-4 sm:px-5">
          <span class="eyebrow hidden shrink-0 md:inline">项目图件</span>
          <div
            class="flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto py-1.5"
            role="tablist"
            aria-label="项目图件"
          >
            {#each views as view}
              {@const isActive = view.id === activeViewId}
              <div
                class="inline-flex h-8 max-w-[258px] shrink-0 items-center rounded-lg border text-[11px] font-medium transition-all {isActive
                  ? 'border-primary/40 bg-primary/10 text-primary shadow-[0_1px_2px_rgba(15,23,42,0.06)]'
                  : 'border-border bg-background text-muted-foreground hover:border-input hover:text-foreground'}"
              >
                <button
                  class="inline-flex h-full min-w-0 items-center gap-1.5 rounded-l-lg pl-2.5 pr-1.5"
                  role="tab"
                  aria-selected={isActive}
                  aria-label={`切换到图件 ${view.name}`}
                  title={view.kind === 'derived'
                    ? `${view.resultLabel} · 派生图 · 点击切换`
                    : `${view.name} · 原始图 · 点击切换`}
                  onclick={() => activateView(view.id)}
                >
                  {#if view.kind === 'derived'}
                    <Calculator size={13} strokeWidth={1.9} aria-hidden="true" />
                  {:else}
                    <MapIcon size={13} strokeWidth={1.9} aria-hidden="true" />
                  {/if}
                  <span class="truncate">{view.name}</span>
                  <span class="shrink-0 rounded px-1 py-px text-[9px] font-semibold {isActive
                    ? 'bg-primary/15 text-primary'
                    : view.kind === 'derived'
                      ? 'bg-amber-500/12 text-amber-700 dark:text-amber-300'
                      : 'bg-muted text-muted-foreground'}">
                    {view.kind === 'derived' ? '派生' : '原始'}
                  </span>
                </button>
                <button
                  class="flex h-full items-center rounded-r-lg px-1.5 opacity-60 transition-colors hover:bg-destructive/10 hover:text-destructive hover:opacity-100"
                  aria-label={`关闭图件 ${view.name}`}
                  title={view.kind === 'derived' ? '关闭派生图' : '关闭原始图及其派生图'}
                  onclick={(event) => {
                    event.stopPropagation();
                    closeView(view.id);
                  }}
                >
                  <X size={12} strokeWidth={2} aria-hidden="true" />
                </button>
              </div>
            {/each}
            {#if views.length === 0}
              <span class="text-[11px] text-muted-foreground">尚未导入图件</span>
            {/if}
          </div>
          <span class="hidden shrink-0 text-[10px] text-muted-foreground xl:inline">
            {views.length} 个图件 · 点击切换
          </span>
          <button
            class="btn-secondary h-8 shrink-0 px-2.5 py-1"
            disabled={!dataset}
            onclick={() => (browserOpen = true)}
            title="查看原始点表、范围筛选、排序与分页"
          >
            <Database size={13} strokeWidth={1.9} aria-hidden="true" />
            数据浏览
          </button>
          <button
            class="btn-secondary h-8 shrink-0 px-2.5 py-1"
            disabled={!dataset || activeView?.kind !== 'source'}
            onclick={() => (metaOpen = true)}
            title={activeView?.kind === 'derived'
              ? '派生图件的量纲由运算结果决定，请先切回原始图件'
              : '编辑当前原始图件的坐标名称、量纲与单位'}
          >
            <Ruler size={13} strokeWidth={1.9} aria-hidden="true" />
            量纲单位
          </button>
          <button
            class="btn-secondary h-8 shrink-0 px-2.5 py-1"
            onclick={() => (importOpen = true)}
            title="导入新的原始图件，自动加入项目图件"
          >
            <Upload size={13} strokeWidth={1.9} aria-hidden="true" />
            导入新图
          </button>
        </div>
      </div>
    </header>

    <div class="mx-auto grid w-full max-w-[1720px] flex-1 content-start gap-4 px-4 py-4 sm:px-5 xl:grid-cols-[336px_minmax(0,1fr)]">
      <div class={chartMode === 'contour' ? 'contents' : 'hidden'}>
      <aside class="ui-card order-2 flex min-h-0 flex-col overflow-hidden xl:order-1" style="height: calc(100vh - 140px); min-height: 660px;">
        <div class="shrink-0 border-b border-border px-4 py-4">
          <div class="flex items-start justify-between gap-3">
            <div>
              <p class="eyebrow">Style Pipeline</p>
              <h2 class="mt-1 text-sm font-semibold tracking-tight">图表样式流水线</h2>
            </div>
            <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-muted/50 px-2 py-1 text-[10px] font-medium text-muted-foreground">
              <span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
              草稿 → 重绘
            </span>
          </div>
          <div class="mt-3.5 grid grid-cols-2 gap-2">
            {#each tabs as tab}
              {@const Icon = tab.icon}
              <button
                class="group flex items-center gap-2.5 rounded-xl border px-2.5 py-2.5 text-left transition-all {activeTab === tab.id
                  ? 'border-primary/45 bg-primary/[0.06] shadow-[0_1px_0_rgba(255,255,255,0.8)_inset]'
                  : 'border-border bg-background hover:border-input hover:bg-muted/35'}"
                aria-label={tab.label}
                aria-pressed={activeTab === tab.id}
                onclick={() => (activeTab = tab.id)}
              >
                <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg transition-colors {activeTab === tab.id
                  ? 'bg-primary text-primary-foreground shadow-sm'
                  : 'bg-muted text-muted-foreground group-hover:text-foreground'}">
                  <Icon size={14} strokeWidth={1.9} aria-hidden="true" />
                </span>
                <span class="min-w-0">
                  <span class="block font-mono text-[9px] font-medium leading-none {activeTab === tab.id ? 'text-primary' : 'text-muted-foreground/70'}">{tab.code}</span>
                  <span class="mt-1 block text-xs font-semibold leading-none {activeTab === tab.id ? 'text-foreground' : 'text-foreground/75'}">{tab.label}</span>
                </span>
              </button>
            {/each}
          </div>
        </div>

        <div class="min-h-0 flex-1 overflow-y-auto p-5">
          {#if activeTab === 'levels'}
            <LevelEditor
              bind:expression={levelExpression}
              bind:autoMode
              bind:autoCount
              bind:labelDecimals
              bind:labelExponential
              bind:labelShadow
              bind:lineColor
              bind:lineWidth
            bind:lineSmoothing
            bind:lineDash
            bind:showContourLabels
            bind:contourLabelSize
            bind:connection
            bind:showScatter
            bind:showExtremes
            bind:showOverlay
            bind:overlayMode
            bind:overlayLabels
            bind:overlayLegend
            overlayCount={overlayPoints.length}
            {overlayName}
            onOpenOverlay={openOverlayEditor}
            onClearOverlay={clearOverlay}
            bind:showCurves
            curveCount={overlayCurves.length}
            curves={overlayCurves}
            onOpenCurves={() => (curvesOpen = true)}
            onToggleCurve={toggleOverlayCurve}
            onToggleCurveLabels={toggleOverlayCurveLabels}
            onCurveColor={setOverlayCurveColor}
            onRemoveCurve={removeOverlayCurve}
            hasScatterPoints={activeView?.kind === 'source' && (dataset?.points.length ?? 0) > 0}
            hasExtremePoints={Boolean(grid && grid.z.some((value) => Number.isFinite(value)))}
            levels={map?.levels ?? []}
            busy={mapBusy}
          />
          {:else if activeTab === 'colors'}
            <ColorScaleEditor
              bind:palette
              bind:reverse
              bind:fillEnabled
              bind:showColorLegend
              paletteNames={paletteNames.length > 0 ? paletteNames : ['viridis', 'turbo', 'plasma', 'thermal', 'rainbow', 'gray', 'coolwarm']}
              bands={map?.bands ?? []}
              onBandColorChange={handleBandColorChange}
              onRedistribute={redistributeColors}
            />
          {:else if activeTab === 'surface'}
            <SurfacePanel bind:style={surfaceStyle} />
          {:else if activeView?.kind === 'derived'}
            <section class="space-y-5">
              <header class="panel-heading">
                <div>
                  <p class="eyebrow">Derived Grid · 派生网格</p>
                  <h2 class="panel-title mt-1">当前为派生图件</h2>
                  <p class="panel-desc">网格来自两幅图数据域交集与重采样，不在此处重新插值；切换回原始图可调整网格。</p>
                </div>
                <span class="chip-accent">派生</span>
              </header>
              <div class="rounded-xl border border-border bg-muted/25 p-3.5">
                <div class="text-xs font-semibold text-foreground">{activeView.name}</div>
                <p class="mt-1 text-[11px] leading-5 text-muted-foreground">{activeView.resultLabel}</p>
                <div class="mt-3 grid grid-cols-2 gap-2 text-[11px]">
                  <div class="rounded-lg bg-background/80 px-2.5 py-2">
                    <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">运算对象</div>
                    <div class="mt-1 space-y-0.5 font-medium text-foreground/85">
                      {#each activeView.operandIds ?? [] as operandId, i}
                        <div class="truncate" title={operandName(operandId)}>{i === 0 ? 'M1' : 'M2'} · {operandName(operandId)}</div>
                      {/each}
                    </div>
                  </div>
                  <div class="rounded-lg bg-background/80 px-2.5 py-2">
                    <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">结果网格</div>
                    <div class="mt-1 font-mono text-foreground/85">{grid ? `${grid.nx} × ${grid.ny}` : '—'}</div>
                    <div class="mt-0.5 text-[10px] text-muted-foreground">数据域取 M1 / M2 交集</div>
                  </div>
                </div>
              </div>
              <p class="text-[11px] leading-5 text-muted-foreground">
                可继续在“等值线”“颜色”“曲面”页签调整该派生结果的显示；也可以再次打开“数据运算”，把当前派生结果继续与另一幅图运算。
              </p>
            </section>
          {:else if dataset?.matrix}
            <section class="space-y-5">
              <header class="panel-heading">
                <div>
                  <p class="eyebrow">Matrix Grid · 矩阵直接成图</p>
                  <h2 class="panel-title mt-1">矩阵数据无需插值</h2>
                  <p class="panel-desc">当前图件来自规则矩阵表格，原始 X/Y 坐标与 Z 网格直接用于等值线、3D 曲面和截面。</p>
                </div>
                <span class="chip-accent">矩阵</span>
              </header>
              <div class="rounded-xl border border-border bg-muted/25 p-3.5">
                <div class="grid grid-cols-2 gap-2 text-[11px]">
                  <div class="rounded-lg bg-background/80 px-2.5 py-2">
                    <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">矩阵尺寸</div>
                    <div class="mt-1 font-mono text-foreground/85">{dataset.matrix.nx} × {dataset.matrix.ny}</div>
                  </div>
                  <div class="rounded-lg bg-background/80 px-2.5 py-2">
                    <div class="text-[10px] uppercase tracking-[0.1em] text-muted-foreground">Z 缺失单元</div>
                    <div class="mt-1 font-mono text-foreground/85">{dataset.matrix.z.filter((value) => value === null).length}</div>
                  </div>
                </div>
                <p class="mt-2.5 text-[11px] leading-5 text-muted-foreground">
                  需要修改网格密度或插值设置时，请改用“散点插值”模式重新导入；此处可直接在“等值线”“颜色”“曲面”页签调整显示样式。
                </p>
              </div>
            </section>
          {:else}
            <InterpPanel
              options={interpOptions}
              onApply={(next) => (interpOptions = next)}
              {grid}
              busy={interpBusy}
              error={interpError}
            />
          {/if}
        </div>

        <button
          class="group flex shrink-0 items-center gap-3 border-t border-border bg-muted/25 px-4 py-3 text-left hover:bg-muted/55"
          onclick={() => (roadmapOpen = true)}
        >
          <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-amber-500/20 bg-amber-500/10 text-amber-700 dark:text-amber-300">
            <Sparkles size={15} strokeWidth={1.8} aria-hidden="true" />
          </span>
          <span class="min-w-0 flex-1">
            <span class="block text-xs font-semibold text-foreground">功能蓝图</span>
            <span class="block truncate text-[11px] text-muted-foreground">公式派生 · 等值线面积 · 页面排版 · 自动化报告</span>
          </span>
          <ChevronRight size={15} strokeWidth={1.8} class="shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-foreground" aria-hidden="true" />
        </button>
      </aside>

      <section class="order-1 min-w-0 space-y-3 xl:order-2">
        <div
          bind:this={splitEl}
          class="ui-card flex min-h-0 flex-col overflow-hidden"
          style="height: calc(100vh - 140px); min-height: 660px;"
        >
          <div class="flex shrink-0 items-center justify-between gap-3 border-b border-border px-4 py-3.5">
            <div class="flex min-w-0 items-center gap-3">
              <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-primary/15 to-primary/5 text-primary ring-1 ring-inset ring-primary/15">
                {#if pageMode === 'section'}
                  <Scissors size={18} strokeWidth={1.8} aria-hidden="true" />
                {:else if activeView?.kind === 'derived'}
                  <Calculator size={18} strokeWidth={1.8} aria-hidden="true" />
                {:else}
                  <MapIcon size={18} strokeWidth={1.8} aria-hidden="true" />
                {/if}
              </div>
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <p class="eyebrow">{pageMode === 'section' ? 'Section Dock' : activeView?.kind === 'derived' ? 'Derived Map · 派生结果' : 'Contour Canvas · 2D / 3D'}</p>
                  {#if grid}
                    <span class="rounded-full border border-border bg-muted/50 px-1.5 py-px font-mono text-[9px] text-muted-foreground">{grid.nx} × {grid.ny}</span>
                  {/if}
                </div>
                <h2 class="mt-0.5 truncate text-sm font-semibold tracking-tight text-foreground">
                  {pageMode === 'section' ? '截面曲线与提取结果' : mapTitle}
                </h2>
              </div>
            </div>
            <div class="flex shrink-0 items-center gap-2">
              <label
                class="flex items-center gap-1.5 text-[11px] text-muted-foreground"
                title="2D 等值线与 3D 曲面的显示采样上限；原始网格不做降采样"
              >
                <span class="hidden xl:inline">显示网格</span>
                <select
                  id="render-max-dim"
                  class="field-input h-7 w-auto px-2 py-0 text-[11px]"
                  aria-label="显示网格精度"
                  bind:value={renderMaxDim}
                >
                  <option value={180}>180 · 流畅</option>
                  <option value={360}>360 · 高清</option>
                  <option value={600}>600 · 超清</option>
                  <option value={0}>原始网格</option>
                </select>
              </label>
              {#if mapBusy || interpBusy}
                <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-muted/60 px-2.5 py-1 text-[10px] font-medium text-muted-foreground">
                  <span class="h-3 w-3 animate-spin rounded-full border-[1.5px] border-primary/30 border-t-primary"></span>
                  {interpBusy ? '计算网格' : '重绘中'}
                </span>
              {/if}
              <div class="flex items-center rounded-lg border border-border bg-muted/50 p-0.5" role="group" aria-label="视图模式">
                <button
                  class="rounded-md px-2.5 py-1 text-[11px] font-semibold transition-all {viewMode === '2d'
                    ? 'bg-background text-foreground shadow-sm'
                    : 'text-muted-foreground hover:text-foreground'}"
                  title="2D 等值线视图 · Ctrl+2"
                  onclick={() => (viewMode = '2d')}
                >2D</button>
                <button
                  class="rounded-md px-2.5 py-1 text-[11px] font-semibold transition-all {viewMode === '3d'
                    ? 'bg-background text-foreground shadow-sm'
                    : 'text-muted-foreground hover:text-foreground'}"
                  title="3D 曲面视图 · Ctrl+3"
                  onclick={() => (viewMode = '3d')}
                >3D</button>
              </div>
            </div>
          </div>

          <div
            class="grid min-h-0 flex-1"
            style="grid-template-rows: {showAux ? `${mapRatio}% 10px minmax(0, 1fr)` : 'minmax(0, 1fr)'};"
          >
            <div class="min-h-0 px-1.5 pb-1 pt-0.5">
              <div class="h-full rounded-xl bg-background">
                <MapPlot
                  payload={map}
                  contourDash={lineDash}
                  contourShowLabels={showContourLabels}
                  contourLabelSize={contourLabelSize}
                  {renderMaxDim}
                  {surface}
                  {viewMode}
                  {pathMode}
                  loading={mapBusy && !map}
                  active={chartMode === 'contour'}
                  scatterPoints={activeView?.kind === 'source' ? (dataset?.points ?? []) : []}
                  {showScatter}
                  {showExtremes}
                  {overlayPoints}
                  {showOverlay}
                  {overlayMode}
                  {overlayLabels}
                  {overlayLegend}
                  {overlayCurves}
                  {showCurves}
                  onPathClick={handlePathClick}
                  onPathEnd={endPath}
                />
              </div>
            </div>

            {#if showAux}
              <div
                class="group relative cursor-row-resize touch-none"
                onpointerdown={startDrag}
                onpointermove={dragSplit}
                onpointerup={endDrag}
                onpointercancel={endDrag}
                role="separator"
                aria-orientation="horizontal"
                aria-label="调整主图与辅助图高度"
              >
                <div class="absolute inset-x-4 top-1/2 h-px -translate-y-1/2 bg-border transition-colors group-hover:bg-primary/50"></div>
                <div class="absolute left-1/2 top-1/2 flex h-4 w-9 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full border border-border bg-background shadow-sm transition-colors group-hover:border-primary/40">
                  <span class="flex gap-0.5">
                    <span class="h-0.5 w-1 rounded-full bg-muted-foreground/45"></span>
                    <span class="h-0.5 w-1 rounded-full bg-muted-foreground/45"></span>
                    <span class="h-0.5 w-1 rounded-full bg-muted-foreground/45"></span>
                  </span>
                </div>
              </div>

              <div class="min-h-0 border-t border-border/70 bg-muted/20 p-2">
                {#if pageMode === 'section'}
                  <SectionPlot series={sectionSeries} />
                {:else}
                  <WotPlot
                    series={wot}
                    xName={dataset?.xName ?? 'X'}
                    xUnit={dataset?.xUnit ?? ''}
                    yName={dataset?.yName ?? 'Y'}
                    yUnit={dataset?.yUnit ?? ''}
                  />
                {/if}
              </div>
            {/if}
          </div>
        </div>

        {#if mapError}
          <div class="flex items-start gap-2 rounded-xl border border-destructive/20 bg-destructive/5 px-3.5 py-2.5 text-xs text-destructive">
            <span class="mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-destructive/15 text-[10px] font-bold">!</span>
            <span class="leading-5">{mapError}</span>
          </div>
        {/if}
      </section>
      </div>
      <div class={chartMode === 'xy' ? 'contents' : 'hidden'}>
        <XYWorkspace
          {dataset}
          {wot}
          {sectionSeries}
          active={chartMode === 'xy'}
          onOpenRoadmap={() => (roadmapOpen = true)}
        />
      </div>
    </div>
  </main>
</div>

<ImportDialog bind:open={importOpen} onImported={handleImported} />
<SectionDialog
  bind:open={sectionOpen}
  onConst={generateConst}
  onCurve={generateCurve}
  onStartPath={startPath}
  onEndPath={endPath}
  {pathMode}
  pathPointCount={pathPoints.length}
/>
<MapOpDialog
  bind:open={opOpen}
  operands={operandChoices}
  currentId={activeOperandId}
  {resolveOperand}
  onApply={applyMapOp}
/>
<ProjectDialog
  bind:open={projectOpen}
  onSave={handleProjectSave}
  onOpen={handleProjectOpen}
/>
<ExportDialog
  bind:open={exportOpen}
  onExport={handleExport}
  onPrint={printPage}
/>
<RoadmapDialog bind:open={roadmapOpen} />
<DataBrowserDialog bind:open={browserOpen} {dataset} />
<OverlayLayerDialog
  bind:open={overlayOpen}
  bind:text={overlayText}
  bind:name={overlayName}
  pointCount={overlayPoints.length}
  onApply={applyOverlayPoints}
  onClear={clearOverlay}
/>
<CurveOverlayDialog
  bind:open={curvesOpen}
  bind:curves={overlayCurves}
  domain={curveDomain}
  {grid}
/>
<MetadataDialog bind:open={metaOpen} {dataset} onApply={applyDatasetMetadata} />
