use crate::analysis::colorscale::{list_user_colormaps, save_user_colormap};
use crate::analysis::efficiency::{
    EfficiencyCombineRequest, combine_efficiency as do_combine_efficiency,
};
use crate::analysis::formula::{FormulaCombineRequest, combine_by_formula as do_combine_by_formula};
use crate::analysis::grid::{InterpOptions, InterpResult, interpolate_result, matrix_grid as do_matrix_grid};
use crate::analysis::hull::validate_wot_marks;
use crate::analysis::limits::{
    LimitDirection, LimitReport, analyze_limit as do_analyze_limit,
};
use crate::analysis::map_ops::{MapOp, MapOpResult, MapOperand, OpType, map_op as do_map_op};
use crate::analysis::map_view::build_map_view;
use crate::analysis::optimal::{
    OptimalCurveRequest, OptimalCurveResult, extract_optimal_curve as do_extract_optimal_curve,
};
use crate::analysis::section::{
    CurveMode, SectionAxis, const_section as do_const_section, curve_section as do_curve_section,
};
use crate::analysis::smooth::{SmoothMethod, smooth_series as do_smooth_series};
use crate::analysis::surface::build_surface_payload;
use crate::analysis::wot::from_wot;
use crate::core::error::{AppError, AppResult};
use crate::core::levels::{LevelMode, expand_levels, parse_manual_input};
use crate::core::map_payload::{MapBuildRequest, MapPlotPayload, SurfacePayload, SurfaceRequest};
use crate::core::model::{AutoMode, Grid, Series, XyzDataset, XyzMatrix, XyzPoint};
use crate::io::map_import::{
    ImportOptions, MatrixImportOptions, import_map as do_import_map,
    import_matrix as do_import_matrix, preview_file as do_preview_file, read_text,
};
use crate::io::project_io::{
    ProjectBundle, ProjectFile, load_project as do_load_project, save_project as do_save_project,
    write_export as do_write_export,
};
use std::collections::BTreeMap;
use std::path::Path;

#[tauri::command]
pub fn read_text_file(path: String) -> AppResult<String> {
    if path.trim().is_empty() {
        return Err(AppError::new("文件路径不能为空"));
    }
    read_text(Path::new(&path))
}

#[tauri::command]
pub fn preview_file(path: String, limit: Option<usize>) -> AppResult<Vec<String>> {
    if path.trim().is_empty() {
        return Err(AppError::new("文件路径不能为空"));
    }
    do_preview_file(Path::new(&path), limit.unwrap_or(5))
}

#[tauri::command]
pub fn import_map(path: String, options: ImportOptions) -> AppResult<XyzDataset> {
    if path.trim().is_empty() {
        return Err(AppError::new("文件路径不能为空"));
    }
    do_import_map(Path::new(&path), options)
}

#[tauri::command]
pub fn import_matrix(path: String, options: MatrixImportOptions) -> AppResult<XyzDataset> {
    if path.trim().is_empty() {
        return Err(AppError::new("文件路径不能为空"));
    }
    do_import_matrix(Path::new(&path), &options)
}

#[tauri::command]
pub fn matrix_grid(matrix: XyzMatrix) -> AppResult<InterpResult> {
    do_matrix_grid(&matrix)
}

#[tauri::command]
pub fn interpolate_grid(
    points: Vec<XyzPoint>,
    options: InterpOptions,
) -> AppResult<InterpResult> {
    interpolate_result(&points, &options)
}

#[tauri::command]
pub fn resolve_levels(
    expression: String,
    auto_mode: AutoMode,
    auto_count: usize,
    zmin: f64,
    zmax: f64,
) -> AppResult<Vec<f64>> {
    let mode = match auto_mode {
        AutoMode::Manual => LevelMode::Manual(parse_manual_input(&expression)?),
        AutoMode::Standard => LevelMode::Standard(auto_count),
        AutoMode::Steps125 => LevelMode::Steps125(auto_count),
        AutoMode::Linear => LevelMode::Linear(auto_count),
    };
    expand_levels(&mode, zmin, zmax)
}

#[tauri::command]
pub fn build_map(request: MapBuildRequest) -> AppResult<MapPlotPayload> {
    build_map_view(request)
}

#[tauri::command]
pub fn analyze_limit(
    series: Series,
    threshold: f64,
    direction: LimitDirection,
) -> AppResult<LimitReport> {
    do_analyze_limit(&series, threshold, direction)
}

#[tauri::command]
pub fn smooth_series(
    series: Series,
    method: SmoothMethod,
    window: usize,
    polyorder: usize,
) -> AppResult<Series> {
    do_smooth_series(&series, method, window, polyorder)
}

#[tauri::command]
pub fn combine_efficiency_maps(request: EfficiencyCombineRequest) -> AppResult<MapOpResult> {
    do_combine_efficiency(&request)
}

#[tauri::command]
pub fn combine_by_formula(request: FormulaCombineRequest) -> AppResult<MapOpResult> {
    do_combine_by_formula(&request)
}

#[tauri::command]
pub fn extract_optimal_curve(request: OptimalCurveRequest) -> AppResult<OptimalCurveResult> {
    do_extract_optimal_curve(&request)
}

#[tauri::command]
pub fn list_colormaps() -> AppResult<BTreeMap<String, Vec<(f64, String)>>> {
    list_user_colormaps()
}

#[tauri::command]
pub fn save_colormap(name: String, stops: Vec<(f64, String)>) -> AppResult<()> {
    save_user_colormap(&name, stops)
}

#[tauri::command]
pub fn build_wot(dataset: XyzDataset) -> AppResult<Series> {
    validate_wot_marks(&dataset.points)?;
    Ok(from_wot(&dataset.points))
}

#[tauri::command]
pub fn build_surface(request: SurfaceRequest) -> SurfacePayload {
    build_surface_payload(request)
}

#[tauri::command]
pub fn const_section(grid: Grid, axis: SectionAxis, expression: String) -> AppResult<Vec<Series>> {
    let values = crate::analysis::section::parse_values(&expression)?;
    do_const_section(&grid, axis, &values)
}

#[tauri::command]
pub fn curve_section(
    grid: Grid,
    path: Vec<(f64, f64)>,
    samples: Option<usize>,
    mode: CurveMode,
) -> AppResult<Series> {
    do_curve_section(&grid, &path, samples.unwrap_or(200), mode)
}

#[tauri::command]
pub fn map_operation(
    m1: MapOperand,
    m2: MapOperand,
    op: MapOp,
    op_type: OpType,
) -> AppResult<MapOpResult> {
    do_map_op(&m1, &m2, op, op_type)
}

#[tauri::command]
pub fn save_project(path: String, manifest: String, files: Vec<ProjectFile>) -> AppResult<()> {
    if path.trim().is_empty() {
        return Err(AppError::new("工程路径不能为空"));
    }
    do_save_project(Path::new(&path), &manifest, &files)
}

#[tauri::command]
pub fn load_project(path: String) -> AppResult<ProjectBundle> {
    if path.trim().is_empty() {
        return Err(AppError::new("工程路径不能为空"));
    }
    do_load_project(Path::new(&path))
}

#[tauri::command]
pub fn write_export(path: String, data_url: String) -> AppResult<()> {
    do_write_export(Path::new(&path), &data_url)
}
