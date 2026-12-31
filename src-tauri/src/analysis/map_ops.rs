use crate::analysis::hull::convex_hull;
use crate::analysis::section::{grid_interpolator, query_grid};
use crate::core::error::{AppError, AppResult};
use crate::core::model::Grid;
use scirs2_core::ndarray::Array2;
use scirs2_interpolate::interpnd::RegularGridInterpolator;
use scirs2_spatial::boolean_ops::polygon_intersection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MapOp {
    Diff,
    Sum,
    Mean,
    RelToM1,
    RelToM2,
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OpType {
    ByM1Coords,
    ByM2Coords,
    ByMatrix,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapOperand {
    pub grid: Grid,
    #[serde(default)]
    pub display_grid: Option<Grid>,
    #[serde(default)]
    pub hull: Vec<(f64, f64)>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapOpResult {
    pub grid: Grid,
    pub display_grid: Grid,
    pub hull: Vec<(f64, f64)>,
}

pub(crate) fn overlap(g1: &Grid, g2: &Grid) -> AppResult<(f64, f64, f64, f64)> {
    let xmin = g1.x[0].max(g2.x[0]);
    let xmax = g1.x[g1.nx - 1].min(g2.x[g2.nx - 1]);
    let ymin = g1.y[0].max(g2.y[0]);
    let ymax = g1.y[g1.ny - 1].min(g2.y[g2.ny - 1]);
    if xmax <= xmin || ymax <= ymin {
        return Err(AppError::new("两幅图没有重叠区域"));
    }
    Ok((xmin, xmax, ymin, ymax))
}

pub(crate) fn filter_coords(coords: &[f64], lo: f64, hi: f64) -> Vec<f64> {
    coords
        .iter()
        .copied()
        .filter(|v| *v >= lo && *v <= hi)
        .collect()
}

pub(crate) fn linspace(lo: f64, hi: f64, count: usize) -> Vec<f64> {
    (0..count)
        .map(|i| lo + i as f64 * (hi - lo) / (count - 1) as f64)
        .collect()
}

fn resample(
    interpolator: &RegularGridInterpolator<f64>,
    xs: &[f64],
    ys: &[f64],
) -> AppResult<Vec<f64>> {
    let points: Vec<(f64, f64)> = ys
        .iter()
        .flat_map(|&y| xs.iter().map(move |&x| (x, y)))
        .collect();
    query_grid(interpolator, &points)
}

fn calculate(op: MapOp, a: f64, b: f64) -> f64 {
    match op {
        MapOp::Diff => a - b,
        MapOp::Sum => a + b,
        MapOp::Mean => (a + b) / 2.0,
        MapOp::RelToM1 => {
            if a == 0.0 {
                f64::NAN
            } else {
                (a - b) / a * 100.0
            }
        }
        MapOp::RelToM2 => {
            if b == 0.0 {
                f64::NAN
            } else {
                (a - b) / b * 100.0
            }
        }
        MapOp::Mul => a * b,
        MapOp::Div => {
            if b == 0.0 {
                f64::NAN
            } else {
                a / b
            }
        }
    }
}

fn open_polygon(points: &[(f64, f64)]) -> &[(f64, f64)] {
    if points.len() >= 2 && points.first() == points.last() {
        &points[..points.len() - 1]
    } else {
        points
    }
}

fn normalize_polygon(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    convex_hull(open_polygon(points))
}

fn polygon_array(points: &[(f64, f64)]) -> AppResult<Array2<f64>> {
    Array2::from_shape_vec(
        (points.len(), 2),
        points.iter().flat_map(|p| [p.0, p.1]).collect(),
    )
    .map_err(|e| AppError::new(format!("多边形构造失败: {e}")))
}

pub(crate) fn intersect_hulls(h1: &[(f64, f64)], h2: &[(f64, f64)]) -> Option<Vec<(f64, f64)>> {
    let p1 = normalize_polygon(h1);
    let p2 = normalize_polygon(h2);
    if p1.len() < 4 || p2.len() < 4 {
        return None;
    }
    let a = polygon_array(open_polygon(&p1)).ok()?;
    let b = polygon_array(open_polygon(&p2)).ok()?;
    let inter = polygon_intersection(&a.view(), &b.view()).ok()?;
    let points: Vec<(f64, f64)> = inter.rows().into_iter().map(|r| (r[0], r[1])).collect();
    let hull = convex_hull(&points);
    (hull.len() >= 4).then_some(hull)
}

pub(crate) fn hull_of_finite(grid: &Grid) -> Vec<(f64, f64)> {
    let mut points = Vec::new();
    for (row, &y) in grid.y.iter().enumerate() {
        for (col, &x) in grid.x.iter().enumerate() {
            if grid.z[row * grid.nx + col].is_finite() {
                points.push((x, y));
            }
        }
    }
    convex_hull(&points)
}

fn result_values(
    a: &[f64],
    b: &[f64],
    op: MapOp,
) -> Vec<f64> {
    a.iter()
        .zip(b)
        .map(|(&va, &vb)| {
            if !va.is_finite() || !vb.is_finite() {
                f64::NAN
            } else {
                calculate(op, va, vb)
            }
        })
        .collect()
}

pub fn map_op(
    m1: &MapOperand,
    m2: &MapOperand,
    op: MapOp,
    type_: OpType,
) -> AppResult<MapOpResult> {
    let bounds = overlap(&m1.grid, &m2.grid)?;
    let (xmin, xmax, ymin, ymax) = bounds;
    let nx = m1.grid.nx.max(m2.grid.nx);
    let ny = m1.grid.ny.max(m2.grid.ny);
    let (xs, ys) = match type_ {
        OpType::ByM1Coords => (
            filter_coords(&m1.grid.x, xmin, xmax),
            filter_coords(&m1.grid.y, ymin, ymax),
        ),
        OpType::ByM2Coords => (
            filter_coords(&m2.grid.x, xmin, xmax),
            filter_coords(&m2.grid.y, ymin, ymax),
        ),
        OpType::ByMatrix => (linspace(xmin, xmax, nx), linspace(ymin, ymax, ny)),
    };
    if xs.len() < 2 || ys.len() < 2 {
        return Err(AppError::new("运算坐标在重叠区内不足两个点"));
    }
    let a = resample(&grid_interpolator(&m1.grid)?, &xs, &ys)?;
    let b = resample(&grid_interpolator(&m2.grid)?, &xs, &ys)?;
    let z = result_values(&a, &b, op);

    let display_a = match &m1.display_grid {
        Some(grid) => resample(&grid_interpolator(grid)?, &xs, &ys)?,
        None => a,
    };
    let display_b = match &m2.display_grid {
        Some(grid) => resample(&grid_interpolator(grid)?, &xs, &ys)?,
        None => b,
    };
    let display_z = result_values(&display_a, &display_b, op);

    let cols = xs.len();
    let rows = ys.len();
    let grid = Grid {
        x: xs.clone(),
        y: ys.clone(),
        z,
        nx: cols,
        ny: rows,
    };
    let display_grid = Grid {
        x: xs,
        y: ys,
        z: display_z,
        nx: cols,
        ny: rows,
    };
    let hull = intersect_hulls(&m1.hull, &m2.hull)
        .unwrap_or_else(|| hull_of_finite(&grid));

    Ok(MapOpResult {
        grid,
        display_grid,
        hull,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operand(offset: f64) -> MapOperand {
        let nx = 4;
        let ny = 4;
        let x = (0..nx).map(|i| i as f64).collect::<Vec<_>>();
        let y = x.clone();
        let z = (0..nx * ny).map(|i| i as f64 + offset).collect::<Vec<_>>();
        MapOperand {
            grid: Grid { x, y, z, nx, ny },
            display_grid: None,
            hull: Vec::new(),
        }
    }

    fn load_fixture_operand(name: &str) -> MapOperand {
        use crate::analysis::grid::{InterpOptions, interpolate_result};
        use crate::io::map_import::{ImportOptions, import_map};
        use std::path::PathBuf;

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join(name);
        let dataset = import_map(&path, ImportOptions::default()).unwrap();
        let result = interpolate_result(&dataset.points, &InterpOptions::default()).unwrap();
        MapOperand {
            grid: result.grid,
            display_grid: Some(result.display_grid),
            hull: result.hull,
        }
    }

    #[test]
    fn diff_of_identical_maps_is_zero() {
        let result = map_op(&operand(0.0), &operand(0.0), MapOp::Diff, OpType::ByMatrix).unwrap();
        assert!(result.grid.z.iter().all(|v| v.abs() < 1e-9));
    }

    #[test]
    fn division_by_zero_is_nan() {
        let mut second = operand(0.0);
        second.grid.z = vec![0.0; 16];
        let result = map_op(&operand(1.0), &second, MapOp::Div, OpType::ByMatrix).unwrap();
        assert!(result.grid.z.iter().all(|v| v.is_nan()));
    }

    #[test]
    fn relative_to_m1_with_zero_is_nan() {
        let mut first = operand(0.0);
        first.grid.z = vec![0.0; 16];
        let result = map_op(&first, &operand(1.0), MapOp::RelToM1, OpType::ByMatrix).unwrap();
        assert!(result.grid.z.iter().all(|v| v.is_nan()));
    }

    #[test]
    fn diff_real_masked_maps_keeps_finite_overlap() {
        let result = map_op(
            &load_fixture_operand("map2.asc"),
            &load_fixture_operand("map_b.asc"),
            MapOp::Diff,
            OpType::ByMatrix,
        )
        .unwrap();
        let finite: Vec<f64> = result
            .grid
            .z
            .iter()
            .copied()
            .filter(|v| v.is_finite())
            .collect();
        assert!(finite.len() > 500, "有限差值格点过少: {}", finite.len());
        assert!(finite.iter().any(|v| v.abs() > 1e-6));
        assert_eq!(result.grid.z.len(), result.grid.nx * result.grid.ny);
        assert!(result.display_grid.z.iter().all(|v| v.is_finite()));
        assert!(result.hull.len() >= 4);
        assert_eq!(result.hull.first(), result.hull.last());
    }

    #[test]
    fn diff_synthetic_maps_have_visible_range() {
        let result = map_op(
            &load_fixture_operand("synthetic_map_A.asc"),
            &load_fixture_operand("synthetic_map_B.asc"),
            MapOp::Diff,
            OpType::ByMatrix,
        )
        .unwrap();
        let finite: Vec<f64> = result
            .grid
            .z
            .iter()
            .copied()
            .filter(|v| v.is_finite())
            .collect();
        assert!(finite.len() > 1000, "有限差值格点过少: {}", finite.len());
        let lo = finite.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(hi - lo > 20.0, "差值范围过小: {} – {}", lo, hi);
        assert!(result.display_grid.z.iter().all(|v| v.is_finite()));
        assert!(result.hull.len() >= 4);
        assert_eq!(result.hull.first(), result.hull.last());
    }
}
