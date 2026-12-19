use crate::core::error::{AppError, AppResult};
use crate::core::model::{Grid, Series};
use scirs2_core::ndarray::{Array1, Array2};
use scirs2_interpolate::interpnd::{ExtrapolateMode, InterpolationMethod, RegularGridInterpolator};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionAxis {
    X,
    Y,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CurveMode {
    X,
    Y,
    Arc,
}

pub fn grid_interpolator(grid: &Grid) -> AppResult<RegularGridInterpolator<f64>> {
    let values = Array2::from_shape_vec((grid.ny, grid.nx), grid.z.clone())
        .map_err(|e| AppError::new(format!("网格值构造失败: {e}")))?;
    RegularGridInterpolator::new(
        vec![Array1::from_vec(grid.y.clone()), Array1::from_vec(grid.x.clone())],
        values.into_dyn(),
        InterpolationMethod::Linear,
        ExtrapolateMode::Nan,
    )
    .map_err(|e| AppError::new(format!("网格插值器创建失败: {e}")))
}

pub fn query_grid(
    interpolator: &RegularGridInterpolator<f64>,
    points: &[(f64, f64)],
) -> AppResult<Vec<f64>> {
    let queries = Array2::from_shape_vec(
        (points.len(), 2),
        points.iter().flat_map(|&(x, y)| [y, x]).collect(),
    )
    .map_err(|e| AppError::new(format!("查询坐标构造失败: {e}")))?;
    interpolator
        .__call__(&queries.view())
        .map(|values| values.to_vec())
        .map_err(|e| AppError::new(format!("网格查询失败: {e}")))
}

pub fn parse_values(input: &str) -> AppResult<Vec<f64>> {
    if input.trim().is_empty()
        || input.trim_start().starts_with(';')
        || input.trim_end().ends_with(';')
    {
        return Err(AppError::new("截面数值格式应为 20;60;100，首尾不能有分号"));
    }
    input
        .split(';')
        .map(|part| {
            part.trim()
                .parse::<f64>()
                .map_err(|_| AppError::new(format!("无法解析截面数值 \"{part}\"")))
        })
        .collect()
}

pub fn const_section(grid: &Grid, axis: SectionAxis, values: &[f64]) -> AppResult<Vec<Series>> {
    let interpolator = grid_interpolator(grid)?;
    values
        .iter()
        .map(|&value| {
            let (xs, points, name) = match axis {
                SectionAxis::Y => (
                    grid.x.clone(),
                    grid.x.iter().map(|&x| (x, value)).collect::<Vec<_>>(),
                    format!("y={value}"),
                ),
                SectionAxis::X => (
                    grid.y.clone(),
                    grid.y.iter().map(|&y| (value, y)).collect::<Vec<_>>(),
                    format!("x={value}"),
                ),
            };
            let ys = query_grid(&interpolator, &points)?;
            let label_count = xs.len();
            Ok(Series {
                name,
                x: xs,
                y: ys,
                labels: vec![None; label_count],
            })
        })
        .collect()
}

fn path_point(path: &[(f64, f64)], distances: &[f64], target: f64) -> (f64, f64) {
    if target <= 0.0 {
        return path[0];
    }
    let total = distances[distances.len() - 1];
    if target >= total {
        return path[path.len() - 1];
    }
    let idx = distances
        .partition_point(|d| *d <= target)
        .min(path.len() - 1);
    let lo = idx.saturating_sub(1);
    let span = distances[idx] - distances[lo];
    let t = if span.abs() < f64::EPSILON {
        0.0
    } else {
        (target - distances[lo]) / span
    };
    (
        path[lo].0 + t * (path[idx].0 - path[lo].0),
        path[lo].1 + t * (path[idx].1 - path[lo].1),
    )
}

pub fn curve_section(
    grid: &Grid,
    path: &[(f64, f64)],
    samples: usize,
    mode: CurveMode,
) -> AppResult<Series> {
    if path.len() < 2 {
        return Err(AppError::new("曲线截面至少需要两个路径点"));
    }
    if samples < 2 {
        return Err(AppError::new("曲线截面采样数至少为 2"));
    }
    let interpolator = grid_interpolator(grid)?;
    let mut distances = vec![0.0_f64];
    for pair in path.windows(2) {
        let d = ((pair[1].0 - pair[0].0).powi(2) + (pair[1].1 - pair[0].1).powi(2)).sqrt();
        distances.push(distances[distances.len() - 1] + d);
    }
    let total = distances[distances.len() - 1];
    let mut points = Vec::with_capacity(samples);
    let mut x = Vec::with_capacity(samples);
    for i in 0..samples {
        let arc = total * i as f64 / (samples - 1) as f64;
        let (px, py) = path_point(path, &distances, arc);
        points.push((px, py));
        x.push(match mode {
            CurveMode::X => px,
            CurveMode::Y => py,
            CurveMode::Arc => arc,
        });
    }
    let y = query_grid(&interpolator, &points)?;
    Ok(Series {
        name: match mode {
            CurveMode::X => "curve: x–z".to_string(),
            CurveMode::Y => "curve: y–z".to_string(),
            CurveMode::Arc => "curve: arc–z".to_string(),
        },
        x,
        y,
        labels: vec![None; samples],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        let nx = 5;
        let ny = 5;
        let x = (0..nx).map(|i| i as f64 * 10.0).collect::<Vec<_>>();
        let y = x.clone();
        let z = (0..nx * ny).map(|i| i as f64).collect::<Vec<_>>();
        Grid { x, y, z, nx, ny }
    }

    #[test]
    fn regular_grid_interpolator_matches_bilinear_center() {
        let g = grid();
        let interp = grid_interpolator(&g).unwrap();
        let values = query_grid(&interp, &[(15.0, 15.0), (-1.0, 15.0)]).unwrap();
        assert!((values[0] - 9.0).abs() < 1e-9);
        assert!(values[1].is_nan());
    }

    #[test]
    fn const_section_parses_semicolons() {
        let values = parse_values("20;60;100").unwrap();
        assert_eq!(values, vec![20.0, 60.0, 100.0]);
        assert!(parse_values("20;;100").is_err());
        let series = const_section(&grid(), SectionAxis::Y, &values).unwrap();
        assert_eq!(series.len(), 3);
        assert_eq!(series[0].x.len(), 5);
    }

    #[test]
    fn curve_section_samples_200_points_and_breaks_outside() {
        let mut g = grid();
        g.z[0] = f64::NAN;
        let path = vec![(0.0, 0.0), (40.0, 40.0)];
        let series = curve_section(&g, &path, 200, CurveMode::Arc).unwrap();
        assert_eq!(series.x.len(), 200);
        assert!(series.y[0].is_nan());
        assert!(series.y[199].is_finite());
    }
}
