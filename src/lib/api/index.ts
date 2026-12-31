import { invoke } from '@tauri-apps/api/core';
import type {
  ColorStop,
  CurveMode,
  EfficiencyCombineRequest,
  FormulaCombineRequest,
  Grid,
  ImportOptions,
  InterpOptions,
  InterpResult,
  LimitDirection,
  LimitReport,
  MapBuildRequest,
  MapOp,
  MapOpResult,
  MapOperand,
  MapPlotPayload,
  MatrixImportOptions,
  OpType,
  OptimalCurveConstraints,
  OptimalCurveResult,
  OptimalObjective,
  ProjectBundle,
  ProjectFile,
  SectionAxis,
  Series,
  SmoothMethod,
  SurfacePayload,
  SurfaceRequest,
  XyzDataset,
} from './types';

export function previewFile(path: string, limit = 5): Promise<string[]> {
  return invoke<string[]>('preview_file', { path, limit });
}

export function readTextFile(path: string): Promise<string> {
  return invoke<string>('read_text_file', { path });
}

export function importMap(path: string, options: ImportOptions): Promise<XyzDataset> {
  return invoke<XyzDataset>('import_map', { path, options });
}

export function importMatrix(path: string, options: MatrixImportOptions): Promise<XyzDataset> {
  return invoke<XyzDataset>('import_matrix', { path, options });
}

export function matrixGrid(matrix: NonNullable<XyzDataset['matrix']>): Promise<InterpResult> {
  return invoke<InterpResult>('matrix_grid', { matrix });
}

export function interpolateGrid(
  points: XyzDataset['points'],
  options: InterpOptions,
): Promise<InterpResult> {
  return invoke<InterpResult>('interpolate_grid', { points, options });
}

export function buildMap(request: MapBuildRequest): Promise<MapPlotPayload> {
  return invoke<MapPlotPayload>('build_map', { request });
}

export function listColormaps(): Promise<Record<string, ColorStop[]>> {
  return invoke<Record<string, ColorStop[]>>('list_colormaps');
}

export function saveColormap(name: string, stops: ColorStop[]): Promise<void> {
  return invoke<void>('save_colormap', { name, stops });
}

export function buildWot(dataset: XyzDataset): Promise<Series> {
  return invoke<Series>('build_wot', { dataset });
}

export function buildSurface(request: SurfaceRequest): Promise<SurfacePayload> {
  return invoke<SurfacePayload>('build_surface', { request });
}

export function constSection(
  grid: Grid,
  axis: SectionAxis,
  expression: string,
): Promise<Series[]> {
  return invoke<Series[]>('const_section', { grid, axis, expression });
}

export function curveSection(
  grid: Grid,
  path: Array<[number, number]>,
  samples: number | null,
  mode: CurveMode,
): Promise<Series> {
  return invoke<Series>('curve_section', { grid, path, samples, mode });
}

export function mapOperation(
  m1: MapOperand,
  m2: MapOperand,
  op: MapOp,
  opType: OpType,
): Promise<MapOpResult> {
  return invoke<MapOpResult>('map_operation', { m1, m2, op, opType });
}

export function combineEfficiencyMaps(
  request: EfficiencyCombineRequest,
): Promise<MapOpResult> {
  return invoke<MapOpResult>('combine_efficiency_maps', { request });
}

export function combineByFormula(request: FormulaCombineRequest): Promise<MapOpResult> {
  return invoke<MapOpResult>('combine_by_formula', { request });
}

export function extractOptimalCurve(
  grid: Grid,
  powers: number[],
  objective: OptimalObjective,
  samplesPerPower = 256,
  constraints: OptimalCurveConstraints = {},
): Promise<OptimalCurveResult> {
  return invoke<OptimalCurveResult>('extract_optimal_curve', {
    request: {
      grid,
      powers,
      objective,
      samplesPerPower,
      zMin: constraints.zMin ?? null,
      zMax: constraints.zMax ?? null,
      xMin: constraints.xMin ?? null,
      xMax: constraints.xMax ?? null,
      yMin: constraints.yMin ?? null,
      yMax: constraints.yMax ?? null,
    },
  });
}

export function saveProject(
  path: string,
  manifest: string,
  files: ProjectFile[],
): Promise<void> {
  return invoke<void>('save_project', { path, manifest, files });
}

export function loadProject(path: string): Promise<ProjectBundle> {
  return invoke<ProjectBundle>('load_project', { path });
}

export function writeExport(path: string, dataUrl: string): Promise<void> {
  return invoke<void>('write_export', { path, dataUrl });
}

export function analyzeLimit(
  series: Series,
  threshold: number,
  direction: LimitDirection,
): Promise<LimitReport> {
  return invoke<LimitReport>('analyze_limit', { series, threshold, direction });
}

export function smoothSeries(
  series: Series,
  method: SmoothMethod,
  window: number,
  polyorder: number,
): Promise<Series> {
  return invoke<Series>('smooth_series', { series, method, window, polyorder });
}
