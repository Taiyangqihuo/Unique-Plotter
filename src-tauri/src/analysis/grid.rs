use crate::analysis::hull::{convex_hull, convex_hull_of_points, point_in_polygon};
use crate::core::error::{AppError, AppResult};
use crate::core::model::{Extent, Grid, XyzMatrix, XyzPoint};
use scirs2_core::ndarray::{Array1, Array2};
use scirs2_interpolate::scattered_nd::make_nearest_neighbor_interpolator;
use scirs2_interpolate::griddata::{GriddataMethod, griddata};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum InterpMethod {
    #[default]
    Linear,
    Nearest,
    Cubic,
    Rbf,
    RbfCubic,
    RbfThinPlate,
}

impl InterpMethod {
    fn griddata_method(self) -> GriddataMethod {
        match self {
            InterpMethod::Linear => GriddataMethod::Linear,
            InterpMethod::Nearest => GriddataMethod::Nearest,
            InterpMethod::Cubic => GriddataMethod::Cubic,
            InterpMethod::Rbf => GriddataMethod::Rbf,
            InterpMethod::RbfCubic => GriddataMethod::RbfCubic,
            InterpMethod::RbfThinPlate => GriddataMethod::RbfThinPlate,
        }
    }

    fn label(self) -> &'static str {
        match self {
            InterpMethod::Linear => "Linear",
            InterpMethod::Nearest => "Nearest",
            InterpMethod::Cubic => "Cubic",
            InterpMethod::Rbf => "RBF",
            InterpMethod::RbfCubic => "RBF Cubic",
            InterpMethod::RbfThinPlate => "RBF Thin Plate",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InterpOptions {
    pub nx: usize,
    pub ny: usize,
    pub align_to_ticks: bool,
    pub x_tick: Option<f64>,
    pub y_tick: Option<f64>,
    #[serde(default)]
    pub method: InterpMethod,
}

impl Default for InterpOptions {
    fn default() -> Self {
        Self {
            nx: 300,
            ny: 180,
            align_to_ticks: false,
            x_tick: None,
            y_tick: None,
            method: InterpMethod::Linear,
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InterpResult {
    pub grid: Grid,
    pub display_grid: Grid,
    pub hull: Vec<(f64, f64)>,
}

fn clamp_density(value: usize) -> AppResult<usize> {
    if !(2..=2000).contains(&value) {
        return Err(AppError::new("网格行列数必须在 2 到 2000 之间"));
    }
    Ok(value)
}

fn grid_bounds(
    extent: &Extent,
    o: &InterpOptions,
) -> AppResult<(f64, f64, f64, f64, usize, usize)> {
    let nx = clamp_density(o.nx)?;
    let ny = clamp_density(o.ny)?;
    let xspan = extent.xmax - extent.xmin;
    let yspan = extent.ymax - extent.ymin;
    let default_dx = if xspan > 0.0 {
        xspan / (nx - 1) as f64
    } else {
        1.0
    };
    let default_dy = if yspan > 0.0 {
        yspan / (ny - 1) as f64
    } else {
        1.0
    };

    if o.align_to_ticks {
        let xt = o.x_tick.filter(|v| *v > 0.0).unwrap_or(default_dx);
        let yt = o.y_tick.filter(|v| *v > 0.0).unwrap_or(default_dy);
        let mut xmin = (extent.xmin / xt).floor() * xt;
        let mut ymin = (extent.ymin / yt).floor() * yt;
        let mut xcount = ((extent.xmax - xmin) / xt).ceil() as usize + 1;
        let mut ycount = ((extent.ymax - ymin) / yt).ceil() as usize + 1;
        xcount = xcount.clamp(2, 2000);
        ycount = ycount.clamp(2, 2000);
        if xcount != ((extent.xmax - xmin) / xt).ceil() as usize + 1 {
            xmin = extent.xmin;
        }
        if ycount != ((extent.ymax - ymin) / yt).ceil() as usize + 1 {
            ymin = extent.ymin;
        }
        Ok((
            xmin,
            xmin + (xcount - 1) as f64 * xt,
            ymin,
            ymin + (ycount - 1) as f64 * yt,
            xcount,
            ycount,
        ))
    } else {
        let dx = if xspan > 0.0 {
            xspan / (nx - 1) as f64
        } else {
            1.0
        };
        let dy = if yspan > 0.0 {
            yspan / (ny - 1) as f64
        } else {
            1.0
        };
        Ok((
            extent.xmin - dx,
            extent.xmax + dx,
            extent.ymin - dy,
            extent.ymax + dy,
            nx,
            ny,
        ))
    }
}

fn unique_points(points: &[XyzPoint]) -> Vec<XyzPoint> {
    use std::collections::HashMap;
    let mut map: HashMap<(u64, u64), (usize, f64)> = HashMap::new();
    let mut order = Vec::new();
    for p in points {
        let key = (p.x.to_bits(), p.y.to_bits());
        if let Some((count, sum)) = map.get_mut(&key) {
            *count += 1;
            *sum += p.z;
        } else {
            map.insert(key, (1, p.z));
            order.push(key);
        }
    }
    order
        .into_iter()
        .map(|key| {
            let (count, sum) = map[&key];
            XyzPoint {
                x: f64::from_bits(key.0),
                y: f64::from_bits(key.1),
                z: sum / count as f64,
                wot_mark: None,
                label: None,
            }
        })
        .collect()
}

fn grid_queries(xs: &[f64], ys: &[f64]) -> AppResult<Array2<f64>> {
    Array2::from_shape_vec(
        (xs.len() * ys.len(), 2),
        ys.iter()
            .flat_map(|&y| xs.iter().map(move |&x| [x, y]))
            .flatten()
            .collect(),
    )
    .map_err(|e| AppError::new(format!("查询网格构造失败: {e}")))
}

fn interpolate_grid_values(
    points: &[XyzPoint],
    xs: &[f64],
    ys: &[f64],
    method: InterpMethod,
) -> AppResult<Vec<f64>> {
    let points = unique_points(points);
    let coords = Array2::from_shape_vec(
        (points.len(), 2),
        points.iter().flat_map(|p| [p.x, p.y]).collect(),
    )
    .map_err(|e| AppError::new(format!("散点坐标构造失败: {e}")))?;
    let values = Array1::from_iter(points.iter().map(|p| p.z));
    let queries = grid_queries(xs, ys)?;
    let result = griddata(
        &coords.view(),
        &values.view(),
        &queries.view(),
        method.griddata_method(),
        None,
        None,
    )
    .map_err(|e| AppError::new(format!("{} 插值失败: {e}", method.label())))?;
    Ok(result.to_vec())
}

fn apply_mask(z: &mut [f64], xs: &[f64], ys: &[f64], hull: &[(f64, f64)]) {
    if hull.len() < 3 {
        return;
    }
    for (row, &y) in ys.iter().enumerate() {
        for (col, &x) in xs.iter().enumerate() {
            if !point_in_polygon(x, y, hull) {
                z[row * xs.len() + col] = f64::NAN;
            }
        }
    }
}

fn nearest_fill_exterior(grid: &mut Grid, points: &[XyzPoint]) -> AppResult<()> {
    let missing: Vec<usize> = grid
        .z
        .iter()
        .enumerate()
        .filter_map(|(i, v)| (!v.is_finite()).then_some(i))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let points: Vec<XyzPoint> = unique_points(points)
        .into_iter()
        .filter(|p| p.z.is_finite())
        .collect();
    let coords = Array2::from_shape_vec(
        (points.len(), 2),
        points.iter().flat_map(|p| [p.x, p.y]).collect(),
    )
    .map_err(|e| AppError::new(format!("最近邻坐标构造失败: {e}")))?;
    let values = Array1::from_iter(points.iter().map(|p| p.z));
    let interpolator = make_nearest_neighbor_interpolator(coords, values)
        .map_err(|e| AppError::new(format!("最近邻插值器创建失败: {e}")))?;
    let queries = Array2::from_shape_vec(
        (missing.len(), 2),
        missing
            .iter()
            .flat_map(|&idx| {
                let row = idx / grid.nx;
                let col = idx % grid.nx;
                [grid.x[col], grid.y[row]]
            })
            .collect(),
    )
    .map_err(|e| AppError::new(format!("最近邻查询构造失败: {e}")))?;
    let filled = interpolator
        .evaluate(&queries.view())
        .map_err(|e| AppError::new(format!("最近邻补齐失败: {e}")))?;
    for (slot, &idx) in missing.iter().enumerate() {
        grid.z[idx] = filled[slot];
    }
    Ok(())
}

fn build_masked_grid(
    points: &[XyzPoint],
    o: &InterpOptions,
) -> AppResult<(Grid, Vec<(f64, f64)>)> {
    if points.len() < 3 {
        return Err(AppError::new("插值至少需要 3 个有效数据点"));
    }
    let extent = Extent::from_points(points);
    let (xmin, xmax, ymin, ymax, nx, ny) = grid_bounds(&extent, o)?;
    let xs: Vec<f64> = (0..nx)
        .map(|i| xmin + i as f64 * (xmax - xmin) / (nx - 1) as f64)
        .collect();
    let ys: Vec<f64> = (0..ny)
        .map(|j| ymin + j as f64 * (ymax - ymin) / (ny - 1) as f64)
        .collect();

    let mut values = interpolate_grid_values(points, &xs, &ys, o.method)?;
    let hull = convex_hull_of_points(points);
    apply_mask(&mut values, &xs, &ys, &hull);
    Ok((
        Grid {
            x: xs,
            y: ys,
            z: values,
            nx,
            ny,
        },
        hull,
    ))
}

#[cfg(test)]
pub fn interpolate(points: &[XyzPoint], o: &InterpOptions) -> AppResult<Grid> {
    Ok(build_masked_grid(points, o)?.0)
}

/// 矩阵数据直接成图：不重新插值，保留原矩阵的 X/Y 坐标与 Z 网格。
pub fn matrix_grid(matrix: &XyzMatrix) -> AppResult<InterpResult> {
    if matrix.nx < 2 || matrix.ny < 2 || matrix.z.len() != matrix.nx * matrix.ny {
        return Err(AppError::new("矩阵维度不合法，至少需要 2×2 网格"));
    }
    let mut points = Vec::new();
    for (row, &y) in matrix.y.iter().enumerate() {
        for (col, &x) in matrix.x.iter().enumerate() {
            if matrix.z[row * matrix.nx + col].is_finite() {
                points.push((x, y));
            }
        }
    }
    let hull = convex_hull(&points);
    if hull.len() < 4 {
        return Err(AppError::new("矩阵中有效 Z 区域不足，无法形成二维地图"));
    }
    let grid = Grid {
        x: matrix.x.clone(),
        y: matrix.y.clone(),
        z: matrix.z.clone(),
        nx: matrix.nx,
        ny: matrix.ny,
    };
    Ok(InterpResult {
        grid: grid.clone(),
        display_grid: grid,
        hull,
    })
}

pub fn interpolate_result(points: &[XyzPoint], o: &InterpOptions) -> AppResult<InterpResult> {
    let (grid, hull) = build_masked_grid(points, o)?;
    let mut display_grid = grid.clone();
    nearest_fill_exterior(&mut display_grid, points)?;
    Ok(InterpResult {
        grid,
        display_grid,
        hull,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_points() -> Vec<XyzPoint> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("map2.asc");
        crate::io::map_import::import_map(&path, crate::io::map_import::ImportOptions::default())
            .unwrap()
            .points
    }

    fn engine_csv_points() -> Vec<XyzPoint> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("发动机万有特性.csv");
        crate::io::map_import::import_map(&path, crate::io::map_import::ImportOptions::default())
            .unwrap()
            .points
    }

    #[test]
    fn builds_default_grid_with_reasonable_nan_ratio() {
        let points = fixture_points();
        let grid = interpolate(&points, &InterpOptions::default()).unwrap();
        assert_eq!((grid.nx, grid.ny), (300, 180));
        assert_eq!(grid.z.len(), 54_000);
        let nan = grid.z.iter().filter(|v| v.is_nan()).count();
        let ratio = nan as f64 / grid.z.len() as f64;
        let finite: Vec<f64> = grid.z.iter().copied().filter(|v| v.is_finite()).collect();
        assert!((0.1..=0.8).contains(&ratio), "NaN ratio = {ratio}");
        assert!(!finite.is_empty());
    }

    #[test]
    fn interpolate_result_extends_display_grid_and_returns_hull() {
        let points = engine_csv_points();
        let result = interpolate_result(&points, &InterpOptions::default()).unwrap();
        assert!(result.grid.z.iter().any(|v| v.is_nan()));
        assert!(result.display_grid.z.iter().all(|v| v.is_finite()));
        assert!(result.hull.len() >= 4);
        assert!(result.hull.first() == result.hull.last());
    }

    #[test]
    fn rejects_density_out_of_range() {
        let points = fixture_points();
        let opts = InterpOptions {
            nx: 1,
            ..Default::default()
        };
        assert!(interpolate(&points, &opts).is_err());
        let opts = InterpOptions {
            nx: 2001,
            ..Default::default()
        };
        assert!(interpolate(&points, &opts).is_err());
    }

    #[test]
    fn custom_density_changes_cell_count() {
        let points = fixture_points();
        let opts = InterpOptions {
            nx: 120,
            ny: 150,
            ..Default::default()
        };
        let grid = interpolate(&points, &opts).unwrap();
        assert_eq!(grid.z.len(), 18_000);

        let coarse = InterpOptions {
            nx: 40,
            ny: 60,
            ..Default::default()
        };
        let coarse_grid = interpolate(&points, &coarse).unwrap();
        assert_eq!((coarse_grid.nx, coarse_grid.ny), (40, 60));
    }

    #[test]
    fn engine_csv_produces_drawable_grid() {
        let points = engine_csv_points();
        let grid = interpolate(&points, &InterpOptions::default()).unwrap();
        let finite = grid.z.iter().filter(|v| v.is_finite()).count();
        assert!(finite > 2_000, "有效格点过少: {finite}");
    }

    #[test]
    fn gbk_percent_efficiency_map_produces_drawable_grid() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("DHT21 系统效率map 20220426.csv");
        let dataset =
            crate::io::map_import::import_map(&path, crate::io::map_import::ImportOptions::default())
                .unwrap();
        assert_eq!(dataset.points.len(), 262);
        let result = interpolate_result(&dataset.points, &InterpOptions::default()).unwrap();
        let finite = result.grid.z.iter().filter(|v| v.is_finite()).count();
        assert!(finite > 2_000, "有效格点过少: {finite}");
        assert!(result.display_grid.z.iter().all(|v| v.is_finite()));
        assert!(result.hull.len() >= 4);
    }

    #[test]
    fn scirs2_interpolation_methods_produce_finite_maps() {
        let points = fixture_points();
        for method in [
            InterpMethod::Nearest,
            InterpMethod::Linear,
            InterpMethod::Cubic,
            InterpMethod::Rbf,
            InterpMethod::RbfCubic,
            InterpMethod::RbfThinPlate,
        ] {
            let opts = InterpOptions {
                nx: 100,
                ny: 120,
                method,
                ..Default::default()
            };
            let grid = interpolate(&points, &opts).unwrap_or_else(|e| panic!("{method:?}: {e}"));
            let finite = grid.z.iter().filter(|v| v.is_finite()).count();
            assert!(finite > 100, "{method:?} finite cells = {finite}");
        }
    }

    #[test]
    fn matrix_grid_preserves_original_matrix() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("motor_efficiency_matrix.csv");
        let ds = crate::io::map_import::import_matrix(
            &path,
            &crate::io::map_import::MatrixImportOptions::default(),
        )
        .unwrap();
        let matrix = ds.matrix.as_ref().unwrap();
        let result = matrix_grid(matrix).unwrap();
        assert_eq!((result.grid.nx, result.grid.ny), (11, 11));
        assert_eq!(result.grid.z, matrix.z);
        assert_eq!(result.display_grid.z, matrix.z);
        assert_eq!(result.hull.first(), result.hull.last());
        assert!(result.hull.len() >= 4);
    }
}
