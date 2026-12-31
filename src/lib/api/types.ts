export type WotMark =
  | 'start'
  | 'via'
  | 'end'
  | 'startQuiet'
  | 'viaQuiet'
  | 'endQuiet';

export interface XyzPoint {
  x: number;
  y: number;
  z: number;
  wotMark: WotMark | null;
  label: string | null;
}

export interface Extent {
  xmin: number;
  xmax: number;
  ymin: number;
  ymax: number;
  zmin: number;
  zmax: number;
}

export interface XyzMatrix {
  x: number[];
  y: number[];
  z: Array<number | null>;
  nx: number;
  ny: number;
}

export interface XyzDataset {
  id: string;
  sourceName: string;
  points: XyzPoint[];
  xName: string;
  xUnit: string;
  yName: string;
  yUnit: string;
  zName: string;
  zUnit: string;
  extent: Extent;
  matrix?: XyzMatrix;
}

export interface Grid {
  x: number[];
  y: number[];
  /** JSON 中的 null 对应 Rust 的 f64::NAN。 */
  z: Array<number | null>;
  nx: number;
  ny: number;
}

export type Sep = 'auto' | 'semicolon' | 'tab' | 'comma' | 'whitespace';
export type Dec = 'auto' | 'dot' | 'comma';

export interface ImportOptions {
  separator: Sep;
  decimal: Dec;
  headerRows: number;
  colX: number;
  colY: number;
  colZ: number;
  colWot: number | null;
}

export interface MatrixImportOptions {
  separator: Sep;
  decimal: Dec;
  xName: string;
  xUnit: string;
  yName: string;
  yUnit: string;
  zName: string;
  zUnit: string;
}

export type InterpMethod =
  | 'linear'
  | 'nearest'
  | 'cubic'
  | 'rbf'
  | 'rbfCubic'
  | 'rbfThinPlate';

export interface InterpOptions {
  nx: number;
  ny: number;
  alignToTicks: boolean;
  xTick: number | null;
  yTick: number | null;
  method: InterpMethod;
}

export interface InterpResult {
  grid: Grid;
  displayGrid: Grid;
  hull: Array<[number, number]>;
}

export type SectionAxis = 'x' | 'y';
export type CurveMode = 'x' | 'y' | 'arc';

export type SurfaceKind =
  | 'gridNoHiddenLineRemoval'
  | 'solidColor'
  | 'colorGradient'
  | 'spikes'
  | 'bargraphSolid'
  | 'bargraphColor'
  | 'gridAndIsolines';

export interface SurfaceStyle {
  kind: SurfaceKind;
  color: string;
  barWidthPct: number;
  showSpikes: boolean;
  reverse: boolean;
}

export interface SurfaceRequest {
  grid: Grid;
  style: SurfaceStyle;
  colorscale: ColorStop[];
  zmin: number;
  zmax: number;
  /** 曲面显示采样上限；0 表示不降采样，缺省为 180。 */
  maxDim?: number | null;
}

export interface SurfacePayload {
  x: number[];
  y: number[];
  z: Array<Array<number | null>>;
  colorscale: ColorStop[];
  kind: SurfaceKind;
  color: string;
  barWidthPct: number;
  showSpikes: boolean;
  reverse: boolean;
  zmin: number;
  zmax: number;
}

export type MapOp = 'diff' | 'sum' | 'mean' | 'relToM1' | 'relToM2' | 'mul' | 'div';
export type OpType = 'byM1Coords' | 'byM2Coords' | 'byMatrix';

export interface MapOperand {
  grid: Grid;
  displayGrid?: Grid | null;
  hull?: Array<[number, number]>;
}

export interface MapOpResult {
  grid: Grid;
  displayGrid: Grid;
  hull: Array<[number, number]>;
}

export interface FormulaCombineRequest {
  m1: MapOperand;
  m2: MapOperand;
  formula: string;
  m2XScale: number;
  m2YScale: number;
  opType: OpType;
}

export type EfficiencyUnit = 'auto' | 'fraction' | 'percent';

export interface EfficiencyCombineRequest {
  base: MapOperand;
  aux: MapOperand;
  speedRatio: number;
  mechanicalEfficiency: number;
  efficiencyUnit: EfficiencyUnit;
}

export interface OverlayPoint {
  x: number;
  y: number;
  size: number | null;
  label: string | null;
}

export type OverlayCurveDash = 'solid' | 'dash' | 'dot' | 'dashdot';

export interface OverlayCurvePoint {
  x: number;
  y: number;
  label: string | null;
}

export interface OverlayCurve {
  id: string;
  name: string;
  points: OverlayCurvePoint[];
  color: string;
  width: number;
  dash: OverlayCurveDash;
  showMarkers: boolean;
  visible?: boolean;
  showLabels?: boolean;
}

export interface MapDomain {
  xmin: number;
  xmax: number;
  ymin: number;
  ymax: number;
}

export type OptimalObjective = 'min' | 'max';

export interface OptimalCurveConstraints {
  zMin?: number | null;
  zMax?: number | null;
  xMin?: number | null;
  xMax?: number | null;
  yMin?: number | null;
  yMax?: number | null;
}

export interface OptimalCurvePoint {
  power: number;
  x: number;
  y: number;
  z: number;
}

export interface OptimalCurveResult {
  points: OptimalCurvePoint[];
  skippedPowers: number[];
}

export interface Series {
  name: string;
  x: number[];
  y: number[];
  labels: Array<string | null>;
}

export type LimitDirection = 'above' | 'below';

export type SmoothMethod = 'movingAverage' | 'median' | 'savitzkyGolay';

export interface LimitInterval {
  startX: number;
  endX: number;
  duration: number;
  peakX: number;
  peakY: number;
  maxExcess: number;
}

export interface LimitReport {
  direction: LimitDirection;
  threshold: number;
  seriesName: string;
  count: number;
  intervals: LimitInterval[];
  intervalsTruncated: boolean;
  totalSpan: number;
  xSpan: number;
  coverage: number;
  maxExcess: number;
  minY: number;
  maxY: number;
  overPoints: number;
}

export interface XySeriesSpec {
  key: string;
  name: string;
  x: number[];
  y: number[];
  axis: 'y' | 'y2';
  color: string;
  dash?: string;
}

export type ExportFormat = 'png' | 'svg' | 'pdf';

export interface ProjectFile {
  path: string;
  content: string;
}

export interface ProjectBundle {
  manifest: string;
  files: ProjectFile[];
}

export interface SavedDatasetMeta {
  id: string;
  sourceName: string;
  xName: string;
  xUnit: string;
  yName: string;
  yUnit: string;
  zName: string;
  zUnit: string;
  extent: Extent;
  matrix?: XyzMatrix;
}

export interface SavedMapState {
  datasetId: string;
  viewId?: string;
  viewName?: string;
  viewKind?: 'source' | 'derived';
  operandIds?: [string, string];
  op?: MapOp;
  grid: Grid;
  displayGrid?: Grid;
  hull?: Array<[number, number]>;
  resultLabel?: string;
  interp: InterpOptions;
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
  lineDash?: ContourLineDash;
  showContourLabels?: boolean;
  contourLabelSize?: number;
  connection: Connection;
  surfaceStyle: SurfaceStyle;
  viewMode: '2d' | '3d';
  overlayCurves?: OverlayCurve[];
  showCurves?: boolean;
  overlayPoints?: OverlayPoint[];
  showOverlay?: boolean;
  overlayMode?: 'scatter' | 'bubble';
  overlayLabels?: boolean;
  overlayLegend?: boolean;
  overlayName?: string;
  showScatter?: boolean;
  showExtremes?: boolean;
}

export interface SavedProject {
  version: 1;
  currentId: string;
  currentViewId?: string;
  datasets: SavedDatasetMeta[];
  maps: SavedMapState[];
  pages: Array<{ kind: 'map'; mapId: string }>;
  sectionSeries: Series[];
}

export type AutoMode = 'manual' | 'standard' | 'steps125' | 'linear';
export type Connection = 'polygon' | 'spline';
export type ContourLineDash = 'solid' | 'dash' | 'dot' | 'dashdot' | 'longdash';

export interface ColorBand {
  lo: number;
  hi: number;
  color: string;
}

export type ColorStop = [number, string];

export interface StrokeStyle {
  color: string;
  width: number;
  smoothing: number;
}

export interface MapBuildRequest {
  grid: Grid;
  hull: Array<[number, number]>;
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
  xName: string;
  xUnit: string;
  yName: string;
  yUnit: string;
  zName: string;
  zUnit: string;
  wotLine: Array<[number, number]>;
  wotLabels: Array<string | null>;
}

export interface MapPlotPayload {
  grid: Grid;
  hull: Array<[number, number]>;
  levels: number[];
  bands: ColorBand[];
  colorscale: ColorStop[];
  paletteNames: string[];
  fillEnabled: boolean;
  showColorLegend: boolean;
  reverse: boolean;
  labelShadow: boolean;
  labelFormat: string;
  line: StrokeStyle;
  wotLine: Array<[number, number]>;
  wotLabels: Array<string | null>;
  zmin: number;
  zmax: number;
  xName: string;
  xUnit: string;
  yName: string;
  yUnit: string;
  zName: string;
  zUnit: string;
}
