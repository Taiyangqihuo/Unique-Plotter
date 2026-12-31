use crate::analysis::section::{grid_interpolator, query_grid};
use crate::core::error::{AppError, AppResult};
use crate::core::model::Grid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum OptimalObjective {
    /// 取 z 最小的工况点（例如比油耗 / 综合油耗最低）。
    #[default]
    Min,
    /// 取 z 最大的工况点（例如效率最高）。
    Max,
}

fn default_samples() -> usize {
    256
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimalCurveRequest {
    pub grid: Grid,
    pub powers: Vec<f64>,
    #[serde(default)]
    pub objective: OptimalObjective,
    #[serde(default = "default_samples")]
    pub samples_per_power: usize,
    /// 可选的 Z 值下限（含）：只考虑 z >= z_min 的候选点，例如效率下限。
    #[serde(default)]
    pub z_min: Option<f64>,
    /// 可选的 Z 值上限（含）：只考虑 z <= z_max 的候选点，例如油耗上限。
    #[serde(default)]
    pub z_max: Option<f64>,
    /// 可选转速下限（X 方向，含），与图件转速范围取交集。
    #[serde(default)]
    pub x_min: Option<f64>,
    /// 可选转速上限（X 方向，含），与图件转速范围取交集。
    #[serde(default)]
    pub x_max: Option<f64>,
    /// 可选扭矩下限（Y 方向，含），与图件扭矩范围取交集。
    #[serde(default)]
    pub y_min: Option<f64>,
    /// 可选扭矩上限（Y 方向，含），与图件扭矩范围取交集。
    #[serde(default)]
    pub y_max: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimalCurvePoint {
    pub power: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimalCurveResult {
    pub points: Vec<OptimalCurvePoint>,
    pub skipped_powers: Vec<f64>,
}

/// 沿每个等功率线 P = T·n / 9550（n: rpm，T: N·m，P: kW）在网格上采样 z，
/// 按目标（最小或最大）选出该功率下的最优点；无效功率列入 skipped_powers。
/// 可选的 z_min / z_max 只保留落在 Z 值区间内的候选点。
pub fn extract_optimal_curve(request: &OptimalCurveRequest) -> AppResult<OptimalCurveResult> {
    if request.powers.is_empty() {
        return Err(AppError::new("请至少输入一个功率值"));
    }
    if request
        .powers
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
    {
        return Err(AppError::new("功率必须为大于 0 的有限数值"));
    }
    if !(8..=4096).contains(&request.samples_per_power) {
        return Err(AppError::new("每个功率的采样点数必须在 8 到 4096 之间"));
    }
    if let Some(z_min) = request.z_min {
        if !z_min.is_finite() {
            return Err(AppError::new("Z 下限必须为有限数值"));
        }
    }
    if let Some(z_max) = request.z_max {
        if !z_max.is_finite() {
            return Err(AppError::new("Z 上限必须为有限数值"));
        }
    }
    if let (Some(z_min), Some(z_max)) = (request.z_min, request.z_max) {
        if z_min > z_max {
            return Err(AppError::new("Z 下限不能大于 Z 上限"));
        }
    }
    for bound in [request.x_min, request.x_max, request.y_min, request.y_max]
        .into_iter()
        .flatten()
    {
        if !bound.is_finite() {
            return Err(AppError::new("转速 / 扭矩区间边界必须为有限数值"));
        }
    }
    if let (Some(x_min), Some(x_max)) = (request.x_min, request.x_max) {
        if x_min > x_max {
            return Err(AppError::new("转速下限不能大于转速上限"));
        }
    }
    if let (Some(y_min), Some(y_max)) = (request.y_min, request.y_max) {
        if y_min > y_max {
            return Err(AppError::new("扭矩下限不能大于扭矩上限"));
        }
    }
    let grid = &request.grid;
    if grid.nx < 2 || grid.ny < 2 {
        return Err(AppError::new("最优曲线需要至少 2×2 的网格"));
    }
    let Some(xmin) = grid
        .x
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .reduce(f64::min)
    else {
        return Err(AppError::new("网格 X 坐标没有有效值"));
    };
    let Some(xmax) = grid
        .x
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .reduce(f64::max)
    else {
        return Err(AppError::new("网格 X 坐标没有有效值"));
    };
    let Some(ymin) = grid
        .y
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .reduce(f64::min)
    else {
        return Err(AppError::new("网格 Y 坐标没有有效值"));
    };
    let Some(ymax) = grid
        .y
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .reduce(f64::max)
    else {
        return Err(AppError::new("网格 Y 坐标没有有效值"));
    };
    if xmin <= 0.0 || xmax <= xmin || ymin <= 0.0 || ymax <= ymin {
        return Err(AppError::new(
            "最优曲线需要正值的 X（转速）与 Y（扭矩）范围，例如 rpm / N·m",
        ));
    }

    let eff_xmin = request.x_min.map_or(xmin, |v| v.max(xmin));
    let eff_xmax = request.x_max.map_or(xmax, |v| v.min(xmax));
    let eff_ymin = request.y_min.map_or(ymin, |v| v.max(ymin));
    let eff_ymax = request.y_max.map_or(ymax, |v| v.min(ymax));
    if !(eff_xmax > eff_xmin && eff_ymax > eff_ymin) {
        return Err(AppError::new("转速 / 扭矩约束区间与当前图件范围没有有效交集"));
    }

    let interpolator = grid_interpolator(grid)?;
    let mut points = Vec::new();
    let mut skipped_powers = Vec::new();
    let samples = request.samples_per_power;

    let mut all_queries: Vec<(f64, f64)> = Vec::new();
    let mut spans: Vec<(f64, usize, usize)> = Vec::with_capacity(request.powers.len());
    for &power in &request.powers {
        let n_low = (9550.0 * power / eff_ymax).max(eff_xmin);
        let n_high = (9550.0 * power / eff_ymin).min(eff_xmax);
        if !(n_high > n_low + 1e-9) {
            skipped_powers.push(power);
            continue;
        }
        let start = all_queries.len();
        for i in 0..samples {
            let n = n_low + (n_high - n_low) * i as f64 / (samples - 1) as f64;
            if n <= 0.0 {
                continue;
            }
            all_queries.push((n, 9550.0 * power / n));
        }
        spans.push((power, start, all_queries.len()));
    }

    const QUERY_BATCH: usize = 262_144;
    let mut all_z = Vec::with_capacity(all_queries.len());
    for chunk in all_queries.chunks(QUERY_BATCH) {
        all_z.extend(query_grid(&interpolator, chunk)?);
    }

    for (power, start, end) in spans {
        let mut best: Option<(f64, f64, f64)> = None;
        for (&(x, y), &z) in all_queries[start..end].iter().zip(&all_z[start..end]) {
            if !z.is_finite() {
                continue;
            }
            if request.z_min.is_some_and(|z_min| z < z_min)
                || request.z_max.is_some_and(|z_max| z > z_max)
            {
                continue;
            }
            let better = match best {
                None => true,
                Some((_, _, current)) => match request.objective {
                    OptimalObjective::Min => z < current,
                    OptimalObjective::Max => z > current,
                },
            };
            if better {
                best = Some((x, y, z));
            }
        }
        match best {
            Some((x, y, z)) => points.push(OptimalCurvePoint { power, x, y, z }),
            None => skipped_powers.push(power),
        }
    }

    points.sort_by(|a, b| a.power.total_cmp(&b.power));
    skipped_powers.sort_by(|a, b| a.total_cmp(b));
    Ok(OptimalCurveResult {
        points,
        skipped_powers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(z_fn: impl Fn(f64, f64) -> f64) -> Grid {
        let xs = vec![1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 6000.0];
        let ys = (20..=120)
            .step_by(10)
            .map(|v| v as f64)
            .collect::<Vec<_>>();
        let nx = xs.len();
        let ny = ys.len();
        let mut z = Vec::with_capacity(nx * ny);
        for &y in &ys {
            for &x in &xs {
                z.push(z_fn(x, y));
            }
        }
        Grid { x: xs, y: ys, z, nx, ny }
    }

    #[test]
    fn min_and_max_pick_expected_power_curve_ends() {
        // z = x + y 在功率线上单调：60 kW 时 n 范围 4775..6000。
        let request_base = |objective| OptimalCurveRequest {
            grid: grid(|x, y| x + y),
            powers: vec![60.0],
            objective,
            samples_per_power: 512,
            z_min: None,
            z_max: None,
            x_min: None,
            x_max: None,
            y_min: None,
            y_max: None,
        };
        let min = extract_optimal_curve(&request_base(OptimalObjective::Min)).unwrap();
        let max = extract_optimal_curve(&request_base(OptimalObjective::Max)).unwrap();
        assert_eq!(min.points.len(), 1);
        assert_eq!(max.points.len(), 1);
        assert!((min.points[0].x - 4775.0).abs() < 2.0);
        assert!((min.points[0].y - 120.0).abs() < 0.1);
        assert!((max.points[0].x - 6000.0).abs() < 2.0);
        assert!((max.points[0].y - 95.5).abs() < 0.1);
        assert!(min.points[0].z < max.points[0].z);
    }

    #[test]
    fn min_finds_interior_bowl_and_skips_out_of_range_power() {
        // z = (T - 50)^2，20 kW 的扭矩范围包含 50 N·m。
        let request = OptimalCurveRequest {
            grid: grid(|_, y| (y - 50.0).powi(2)),
            powers: vec![200.0, 20.0, 10.0],
            objective: OptimalObjective::Min,
            samples_per_power: 512,
            z_min: None,
            z_max: None,
            x_min: None,
            x_max: None,
            y_min: None,
            y_max: None,
        };
        let result = extract_optimal_curve(&request).unwrap();
        assert_eq!(result.points.len(), 2);
        assert_eq!(result.skipped_powers, vec![200.0]);
        assert_eq!(result.points[0].power, 10.0);
        assert_eq!(result.points[1].power, 20.0);
        let p20 = &result.points[1];
        assert!((p20.y - 50.0).abs() < 1.5, "y = {}", p20.y);
        assert!((p20.x - 9550.0 * 20.0 / 50.0).abs() < 120.0, "x = {}", p20.x);
        assert!(p20.z < 5.0);
    }

    #[test]
    fn rejects_invalid_inputs() {
        let base = |powers, samples| OptimalCurveRequest {
            grid: grid(|x, y| x + y),
            powers,
            objective: OptimalObjective::Min,
            samples_per_power: samples,
            z_min: None,
            z_max: None,
            x_min: None,
            x_max: None,
            y_min: None,
            y_max: None,
        };
        assert!(extract_optimal_curve(&base(vec![], 256)).is_err());
        assert!(extract_optimal_curve(&base(vec![0.0, 10.0], 256)).is_err());
        assert!(extract_optimal_curve(&base(vec![10.0], 2)).is_err());
        let mut bad_grid = grid(|x, y| x + y);
        bad_grid.x = vec![-1000.0, 0.0, 1000.0, 2000.0, 3000.0, 4000.0];
        let req = OptimalCurveRequest {
            grid: bad_grid,
            powers: vec![10.0],
            objective: OptimalObjective::Min,
            samples_per_power: 64,
            z_min: None,
            z_max: None,
            x_min: None,
            x_max: None,
            y_min: None,
            y_max: None,
        };
        assert!(extract_optimal_curve(&req).is_err());
        let mut bad_filter = base(vec![10.0], 64);
        bad_filter.z_min = Some(f64::NAN);
        assert!(extract_optimal_curve(&bad_filter).is_err());
        let mut bad_filter = base(vec![10.0], 64);
        bad_filter.z_max = Some(f64::INFINITY);
        assert!(extract_optimal_curve(&bad_filter).is_err());
        let mut bad_filter = base(vec![10.0], 64);
        bad_filter.z_min = Some(300.0);
        bad_filter.z_max = Some(200.0);
        assert!(extract_optimal_curve(&bad_filter).is_err());
    }

    #[test]
    fn handles_hundreds_of_powers_in_batches() {
        let powers: Vec<f64> = (0..600).map(|i| 2.0 + i as f64 * 0.125).collect();
        let request = OptimalCurveRequest {
            grid: grid(|x, y| x + y),
            powers,
            objective: OptimalObjective::Max,
            samples_per_power: 128,
            z_min: None,
            z_max: None,
            x_min: None,
            x_max: None,
            y_min: None,
            y_max: None,
        };
        let result = extract_optimal_curve(&request).unwrap();
        assert_eq!(
            result.points.len() + result.skipped_powers.len(),
            request.powers.len()
        );
        assert!(result.points.len() > 100);
        assert!(result.points.windows(2).all(|pair| pair[0].power <= pair[1].power));
        for point in &result.points {
            assert!(point.z >= point.x + point.y - 25.0);
        }
    }

    #[test]
    fn speed_and_torque_bounds_restrict_optimal_region() {
        // z = (T - 50)^2，无区间约束时 20 kW 最优扭矩约 50 N·m。
        let base = OptimalCurveRequest {
            grid: grid(|_, y| (y - 50.0).powi(2)),
            powers: vec![20.0],
            objective: OptimalObjective::Min,
            samples_per_power: 1024,
            z_min: None,
            z_max: None,
            x_min: None,
            x_max: None,
            y_min: Some(80.0),
            y_max: None,
        };
        let result = extract_optimal_curve(&base).unwrap();
        assert_eq!(result.points.len(), 1);
        let point = &result.points[0];
        assert!((point.y - 80.0).abs() < 1.5, "y = {}", point.y);
        assert!((9550.0 * 20.0 / point.x - point.y).abs() < 1.5);

        // 转速上限压到 2000 rpm：功率线上只能取转速 <= 2000 的点。
        let mut rpm_capped = base.clone();
        rpm_capped.y_min = None;
        rpm_capped.x_max = Some(2000.0);
        rpm_capped.powers = vec![60.0]; // 60 kW 时 n >= 4775，超出上限，被跳过
        let capped = extract_optimal_curve(&rpm_capped).unwrap();
        assert!(capped.points.is_empty());
        assert_eq!(capped.skipped_powers, vec![60.0]);

        rpm_capped.powers = vec![20.0]; // 20 kW 转速范围 1591.7..2387.5，被 x_max=2000 截断到 1591.7..2000
        let low_n = extract_optimal_curve(&rpm_capped).unwrap();
        assert_eq!(low_n.points.len(), 1);
        assert!(low_n.points[0].x <= 2000.0 + 1.0 && low_n.points[0].x >= 1591.0);
        assert!((low_n.points[0].x - 2000.0).abs() < 3.0, "x = {}", low_n.points[0].x);
        assert!((low_n.points[0].y - 95.5).abs() < 0.5, "y = {}", low_n.points[0].y);

        // 区间与图件无交集或上下限颠倒：报错。
        let mut bad = base.clone();
        bad.x_min = Some(9000.0);
        bad.x_max = Some(10000.0);
        assert!(extract_optimal_curve(&bad).is_err());
        let mut inverted = base;
        inverted.x_min = Some(4000.0);
        inverted.x_max = Some(2000.0);
        assert!(extract_optimal_curve(&inverted).is_err());
    }

    #[test]
    fn z_range_filters_candidates_and_skips_infeasible_powers() {
        // z = x + y；60 kW 等功率线上 z 从约 4895（y=120）到约 6095（x=6000）。
        let make = |z_min: Option<f64>, z_max: Option<f64>| OptimalCurveRequest {
            grid: grid(|x, y| x + y),
            powers: vec![60.0],
            objective: OptimalObjective::Min,
            samples_per_power: 1024,
            z_min,
            z_max,
            x_min: None,
            x_max: None,
            y_min: None,
            y_max: None,
        };
        // 下限 5500、目标 min：最优点不再是等功率线端点，而是刚好满足 z >= 5500 的位置。
        let bounded = extract_optimal_curve(&make(Some(5500.0), None)).unwrap();
        assert_eq!(bounded.points.len(), 1);
        let point = &bounded.points[0];
        assert!((point.z - 5500.0).abs() < 2.0, "z = {}", point.z);
        assert!((point.x + point.y - point.z).abs() < 20.0, "x = {}, y = {}, z = {}", point.x, point.y, point.z);
        assert!(point.x > 4775.0 && point.x < 6000.0, "x = {}", point.x);
        assert!((point.power * 9550.0 / point.x - point.y).abs() < 2.0);

        // 上限低于该功率下所有候选点：该功率被跳过。
        let infeasible = extract_optimal_curve(&make(None, Some(4000.0))).unwrap();
        assert!(infeasible.points.is_empty());
        assert_eq!(infeasible.skipped_powers, vec![60.0]);

        // 上限位于该功率 z 范围内：可行且取最小 z（受下限/上限约束的点）。
        let capped = extract_optimal_curve(&make(None, Some(5000.0))).unwrap();
        assert_eq!(capped.points.len(), 1);
        assert!(capped.points[0].z <= 5000.0);
        assert!(capped.points[0].z > 4890.0);
    }
}
