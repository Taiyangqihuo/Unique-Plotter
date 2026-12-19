use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WotMark {
    Start,
    Via,
    End,
    StartQuiet,
    ViaQuiet,
    EndQuiet,
}

impl WotMark {
    pub fn is_quiet(self) -> bool {
        matches!(
            self,
            WotMark::StartQuiet | WotMark::ViaQuiet | WotMark::EndQuiet
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XyzPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub wot_mark: Option<WotMark>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Extent {
    pub xmin: f64,
    pub xmax: f64,
    pub ymin: f64,
    pub ymax: f64,
    pub zmin: f64,
    pub zmax: f64,
}

impl Default for Extent {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
            zmin: 0.0,
            zmax: 0.0,
        }
    }
}

impl Extent {
    pub fn from_points(points: &[XyzPoint]) -> Self {
        let mut extent = Self::default();
        let Some(first) = points.first() else {
            return extent;
        };
        extent.xmin = first.x;
        extent.xmax = first.x;
        extent.ymin = first.y;
        extent.ymax = first.y;
        extent.zmin = first.z;
        extent.zmax = first.z;
        for p in &points[1..] {
            extent.xmin = extent.xmin.min(p.x);
            extent.xmax = extent.xmax.max(p.x);
            extent.ymin = extent.ymin.min(p.y);
            extent.ymax = extent.ymax.max(p.y);
            extent.zmin = extent.zmin.min(p.z);
            extent.zmax = extent.zmax.max(p.z);
        }
        extent
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XyzMatrix {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    #[serde(serialize_with = "serialize_z", deserialize_with = "deserialize_z")]
    pub z: Vec<f64>,
    pub nx: usize,
    pub ny: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XyzDataset {
    pub id: String,
    pub source_name: String,
    pub points: Vec<XyzPoint>,
    pub x_name: String,
    pub x_unit: String,
    pub y_name: String,
    pub y_unit: String,
    pub z_name: String,
    pub z_unit: String,
    pub extent: Extent,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matrix: Option<XyzMatrix>,
}

fn serialize_z<S>(values: &[f64], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_seq(
        values
            .iter()
            .map(|v| if v.is_nan() { None } else { Some(*v) }),
    )
}

fn deserialize_z<'de, D>(deserializer: D) -> Result<Vec<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let values = Vec::<Option<f64>>::deserialize(deserializer)?;
    Ok(values.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect())
}

/// z[row * nx + col]，row 对应 y，col 对应 x。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    #[serde(serialize_with = "serialize_z", deserialize_with = "deserialize_z")]
    pub z: Vec<f64>,
    pub nx: usize,
    pub ny: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorBand {
    pub lo: f64,
    pub hi: f64,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum AutoMode {
    #[default]
    Manual,
    Standard,
    Steps125,
    Linear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Connection {
    #[default]
    Polygon,
    Spline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrokeStyle {
    pub color: String,
    pub width: f64,
    pub smoothing: f64,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self {
            color: "#2b2b2b".to_string(),
            width: 1.0,
            smoothing: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IsolineStyle {
    pub levels: Vec<f64>,
    pub auto_mode: AutoMode,
    pub auto_count: usize,
    pub fill_enabled: bool,
    pub bands: Vec<ColorBand>,
    pub line_style: StrokeStyle,
    pub label_decimals: usize,
    pub label_exponential: bool,
    pub label_in_line_color: bool,
    pub connection: Connection,
}

impl Default for IsolineStyle {
    fn default() -> Self {
        Self {
            levels: Vec::new(),
            auto_mode: AutoMode::Manual,
            auto_count: 10,
            fill_enabled: true,
            bands: Vec::new(),
            line_style: StrokeStyle::default(),
            label_decimals: 1,
            label_exponential: false,
            label_in_line_color: false,
            connection: Connection::Polygon,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceKind {
    GridNoHiddenLineRemoval,
    SolidColor,
    #[default]
    ColorGradient,
    Spikes,
    BargraphSolid,
    BargraphColor,
    GridAndIsolines,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceStyle {
    pub kind: SurfaceKind,
    pub color: String,
    pub bar_width_pct: f64,
    pub show_spikes: bool,
    pub reverse: bool,
}

impl Default for SurfaceStyle {
    fn default() -> Self {
        Self {
            kind: SurfaceKind::ColorGradient,
            color: "#3b82f6".to_string(),
            bar_width_pct: 0.8,
            show_spikes: false,
            reverse: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Series {
    pub name: String,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub labels: Vec<Option<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nan_grid_serializes_to_null() {
        let grid = Grid {
            x: vec![0.0, 1.0],
            y: vec![0.0],
            z: vec![1.0, f64::NAN],
            nx: 2,
            ny: 1,
        };
        let json = serde_json::to_string(&grid).unwrap();
        assert!(json.contains("[1.0,null]") || json.contains("[1,null]"));
        let back: Grid = serde_json::from_str(&json).unwrap();
        assert!(back.z[1].is_nan());
    }
}
