use crate::analysis::hull::convex_hull;
use crate::analysis::map_ops::{MapOpResult, MapOperand};
use crate::analysis::section::{grid_interpolator, query_grid};
use crate::core::error::{AppError, AppResult};
use crate::core::model::Grid;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum EfficiencyUnit {
    #[default]
    Auto,
    Fraction,
    Percent,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EfficiencyCombineRequest {
    pub base: MapOperand,
    pub aux: MapOperand,
    /// 辅助图（如电机/发电机）转速与基础图（如发动机）转速之比。
    pub speed_ratio: f64,
    /// 机械传动效率，范围 (0, 1]。
    pub mechanical_efficiency: f64,
    #[serde(default)]
    pub efficiency_unit: EfficiencyUnit,
}

fn efficiency_divisor(unit: EfficiencyUnit, values: &[f64]) -> f64 {
    match unit {
        EfficiencyUnit::Percent => 100.0,
        EfficiencyUnit::Fraction => 1.0,
        EfficiencyUnit::Auto => {
            let max = values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(f64::NEG_INFINITY, f64::max);
            if max.is_finite() && max > 1.0 { 100.0 } else { 1.0 }
        }
    }
}

fn hull_of_finite(grid: &Grid) -> Vec<(f64, f64)> {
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

/// 将辅助效率图按传动比与机械效率折算到基础图网格。
///
/// 对基础图 (x, y)：
/// - 辅助图查询坐标：`x_aux = speed_ratio * x`，
///   `y_aux = y * mechanical_efficiency / speed_ratio`；
/// - 结果：`z_out = z_base / (mechanical_efficiency * eta_aux)`。
///
/// 该公式适用于发动机 BSFC 图与电机/发电机效率图的耦合折算，
/// 也适用于其他“基础指标 × 辅助效率损失”的通用效率叠加场景。
fn combine_values(
    base: &Grid,
    aux: &Grid,
    unit: EfficiencyUnit,
    speed_ratio: f64,
    mechanical_efficiency: f64,
) -> AppResult<Vec<f64>> {
    let interpolator = grid_interpolator(aux)?;
    let divisor = efficiency_divisor(unit, &aux.z);
    let count = base.nx.saturating_mul(base.ny);
    let mut queries = Vec::with_capacity(count);
    for &y in &base.y {
        for &x in &base.x {
            queries.push((
                speed_ratio * x,
                y * mechanical_efficiency / speed_ratio,
            ));
        }
    }
    let aux_values = query_grid(&interpolator, &queries)?;
    let mut output = Vec::with_capacity(count);
    for (index, &base_value) in base.z.iter().enumerate() {
        let eta_raw = aux_values.get(index).copied().unwrap_or(f64::NAN);
        if !base_value.is_finite() || !eta_raw.is_finite() {
            output.push(f64::NAN);
            continue;
        }
        let eta = eta_raw / divisor;
        if eta <= 0.0 || eta > 1.0 + 1e-6 {
            output.push(f64::NAN);
            continue;
        }
        let eta = eta.min(1.0);
        let value = base_value / (mechanical_efficiency * eta);
        output.push(if value.is_finite() { value } else { f64::NAN });
    }
    Ok(output)
}

pub fn combine_efficiency(request: &EfficiencyCombineRequest) -> AppResult<MapOpResult> {
    if !request.speed_ratio.is_finite() || request.speed_ratio <= 0.0 {
        return Err(AppError::new("传动比必须是大于 0 的有限数值"));
    }
    if !request.mechanical_efficiency.is_finite()
        || request.mechanical_efficiency <= 0.0
        || request.mechanical_efficiency > 1.0
    {
        return Err(AppError::new("机械传动效率必须在 (0, 1] 范围内，例如 0.92"));
    }
    let base = &request.base.grid;
    let aux = &request.aux.grid;
    if base.nx < 2 || base.ny < 2 {
        return Err(AppError::new("基础图网格行列数至少为 2"));
    }
    if aux.nx < 2 || aux.ny < 2 {
        return Err(AppError::new("辅助效率图网格行列数至少为 2"));
    }
    let z = combine_values(
        base,
        aux,
        request.efficiency_unit,
        request.speed_ratio,
        request.mechanical_efficiency,
    )?;
    if z.iter().all(|value| !value.is_finite()) {
        return Err(AppError::new(
            "组合结果没有有效网格点，请检查传动比、机械效率与辅助效率图范围",
        ));
    }
    let grid = Grid {
        x: base.x.clone(),
        y: base.y.clone(),
        z,
        nx: base.nx,
        ny: base.ny,
    };
    let display_z = match &request.base.display_grid {
        Some(display_base)
            if display_base.x == grid.x && display_base.y == grid.y =>
        {
            combine_values(
                display_base,
                request
                    .aux
                    .display_grid
                    .as_ref()
                    .unwrap_or(&request.aux.grid),
                request.efficiency_unit,
                request.speed_ratio,
                request.mechanical_efficiency,
            )?
        }
        _ => grid.z.clone(),
    };
    let display_grid = Grid {
        x: grid.x.clone(),
        y: grid.y.clone(),
        z: display_z,
        nx: grid.nx,
        ny: grid.ny,
    };
    let computed_hull = hull_of_finite(&grid);
    let hull = if computed_hull.len() >= 4 {
        computed_hull
    } else {
        request.base.hull.clone()
    };
    Ok(MapOpResult {
        grid,
        display_grid,
        hull,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Grid;

    fn grid(xs: &[f64], ys: &[f64], f: impl Fn(f64, f64) -> f64) -> Grid {
        let nx = xs.len();
        let ny = ys.len();
        let mut z = Vec::with_capacity(nx * ny);
        for &y in ys {
            for &x in xs {
                z.push(f(x, y));
            }
        }
        Grid {
            x: xs.to_vec(),
            y: ys.to_vec(),
            z,
            nx,
            ny,
        }
    }

    fn operand(grid: Grid) -> MapOperand {
        MapOperand {
            grid,
            display_grid: None,
            hull: Vec::new(),
        }
    }

    #[test]
    fn combines_constant_efficiency_in_percent_and_fraction() {
        let base = operand(grid(&[100.0, 200.0, 300.0], &[10.0, 20.0, 30.0], |_, _| 250.0));
        let aux = operand(grid(&[1000.0, 2000.0, 3000.0], &[0.0, 1.0, 2.0, 3.0], |_, _| 0.8));
        let request = EfficiencyCombineRequest {
            base,
            aux,
            speed_ratio: 10.0,
            mechanical_efficiency: 0.9,
            efficiency_unit: EfficiencyUnit::Auto,
        };
        let result = combine_efficiency(&request).unwrap();
        let expected = 250.0 / (0.9 * 0.8);
        assert_eq!(result.grid.z.len(), 9);
        for value in &result.grid.z {
            assert!((value - expected).abs() < 1e-9, "{value} vs {expected}");
        }
        assert!(result.display_grid.z.iter().all(|v| v.is_finite()));
        assert!(result.hull.len() >= 4);
        assert_eq!(result.hull.first(), result.hull.last());

        let mut percent = request.clone();
        percent.aux = operand(grid(&[1000.0, 2000.0, 3000.0], &[0.0, 1.0, 2.0, 3.0], |_, _| 80.0));
        percent.efficiency_unit = EfficiencyUnit::Percent;
        let result_percent = combine_efficiency(&percent).unwrap();
        for value in &result_percent.grid.z {
            assert!((value - expected).abs() < 1e-9);
        }
    }

    #[test]
    fn maps_base_coordinates_through_ratio_and_mechanical_efficiency() {
        let base = operand(grid(&[1.0, 2.0], &[2.0, 3.0], |_, _| 200.0));
        let aux = operand(grid(&[0.0, 10.0], &[0.0, 10.0], |x, y| {
            0.5 + 0.02 * x + 0.01 * y
        }));
        let request = EfficiencyCombineRequest {
            base,
            aux,
            speed_ratio: 2.0,
            mechanical_efficiency: 0.8,
            efficiency_unit: EfficiencyUnit::Fraction,
        };
        let result = combine_efficiency(&request).unwrap();
        // 第一个格点：x_aux=2, y_aux=2*0.8/2=0.8 => eta=0.5+0.04+0.008=0.548
        let eta = 0.5 + 0.02 * 2.0 + 0.01 * 0.8;
        let expected = 200.0 / (0.8 * eta);
        assert!((result.grid.z[0] - expected).abs() < 1e-9, "{} vs {expected}", result.grid.z[0]);
    }

    #[test]
    fn out_of_aux_range_becomes_nan_and_all_invalid_errors() {
        let base = operand(grid(&[0.0, 10.0], &[0.0, 30.0], |_, _| 250.0));
        let aux = operand(grid(&[0.0, 10.0], &[0.0, 10.0], |_, _| 0.8));
        let request = EfficiencyCombineRequest {
            base: base.clone(),
            aux,
            speed_ratio: 1.0,
            mechanical_efficiency: 0.5,
            efficiency_unit: EfficiencyUnit::Fraction,
        };
        let result = combine_efficiency(&request).unwrap();
        // y=0 行有限（y_aux=0），y=30 行超出辅助图范围（y_aux=15）
        assert!(result.grid.z[0].is_finite());
        assert!(result.grid.z[1].is_finite());
        assert!(result.grid.z[2].is_nan());
        assert!(result.grid.z[3].is_nan());

        // 全部超出辅助图范围时返回错误
        let all_invalid = EfficiencyCombineRequest {
            base: operand(grid(&[0.0, 10.0], &[30.0, 40.0], |_, _| 250.0)),
            aux: operand(grid(&[0.0, 10.0], &[0.0, 10.0], |_, _| 0.8)),
            speed_ratio: 1.0,
            mechanical_efficiency: 0.5,
            efficiency_unit: EfficiencyUnit::Fraction,
        };
        assert!(combine_efficiency(&all_invalid).is_err());
    }

    #[test]
    fn rejects_invalid_parameters() {
        let base = operand(grid(&[100.0, 200.0], &[10.0, 20.0], |_, _| 250.0));
        let aux = operand(grid(&[1000.0, 2000.0], &[0.0, 1.0], |_, _| 0.8));
        for (ratio, mech) in [(0.0, 0.9), (f64::NAN, 0.9), (10.0, 0.0), (10.0, 1.2)] {
            let request = EfficiencyCombineRequest {
                base: base.clone(),
                aux: aux.clone(),
                speed_ratio: ratio,
                mechanical_efficiency: mech,
                efficiency_unit: EfficiencyUnit::Fraction,
            };
            assert!(combine_efficiency(&request).is_err());
        }
    }
}
