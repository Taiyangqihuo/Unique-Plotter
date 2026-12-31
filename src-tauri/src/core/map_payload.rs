use crate::core::model::{AutoMode, ColorBand, Grid, StrokeStyle, SurfaceStyle};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBuildRequest {
    pub grid: Grid,
    pub level_expression: String,
    pub auto_mode: AutoMode,
    pub auto_count: usize,
    pub palette: String,
    pub reverse: bool,
    pub fill_enabled: bool,
    pub show_color_legend: bool,
    pub label_decimals: usize,
    pub label_exponential: bool,
    pub label_shadow: bool,
    pub line_color: String,
    pub line_width: f64,
    pub line_smoothing: f64,
    pub x_name: String,
    pub x_unit: String,
    pub y_name: String,
    pub y_unit: String,
    pub z_name: String,
    pub z_unit: String,
    pub hull: Vec<(f64, f64)>,
    pub wot_line: Vec<(f64, f64)>,
    pub wot_labels: Vec<Option<String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPlotPayload {
    pub grid: Grid,
    pub hull: Vec<(f64, f64)>,
    pub levels: Vec<f64>,
    pub bands: Vec<ColorBand>,
    pub colorscale: Vec<(f64, String)>,
    pub palette_names: Vec<String>,
    pub fill_enabled: bool,
    pub show_color_legend: bool,
    pub reverse: bool,
    pub label_shadow: bool,
    pub label_format: String,
    pub line: StrokeStyle,
    pub wot_line: Vec<(f64, f64)>,
    pub wot_labels: Vec<Option<String>>,
    pub zmin: f64,
    pub zmax: f64,
    pub x_name: String,
    pub x_unit: String,
    pub y_name: String,
    pub y_unit: String,
    pub z_name: String,
    pub z_unit: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceRequest {
    pub grid: Grid,
    pub style: SurfaceStyle,
    pub colorscale: Vec<(f64, String)>,
    pub zmin: f64,
    pub zmax: f64,
    /// 曲面显示采样上限；None 使用默认 180，Some(0) 表示不降采样。
    #[serde(default)]
    pub max_dim: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfacePayload {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<Vec<Option<f64>>>,
    pub colorscale: Vec<(f64, String)>,
    pub kind: crate::core::model::SurfaceKind,
    pub color: String,
    pub bar_width_pct: f64,
    pub show_spikes: bool,
    pub reverse: bool,
    pub zmin: f64,
    pub zmax: f64,
}
