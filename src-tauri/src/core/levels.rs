use crate::core::error::{AppError, AppResult};

pub const MAX_LEVELS: usize = 500;

#[derive(Debug, Clone, PartialEq)]
pub enum LevelMode {
    Manual(Vec<f64>),
    Standard(usize),
    Steps125(usize),
    Linear(usize),
}

fn round(value: f64, digits: i32) -> f64 {
    let factor = 10_f64.powi(digits);
    (value * factor).round() / factor
}

fn check_count(values: &[f64]) -> AppResult<()> {
    if values.len() > MAX_LEVELS {
        return Err(AppError::new(format!(
            "等值线数值最多 {MAX_LEVELS} 个，当前 {} 个",
            values.len()
        )));
    }
    Ok(())
}

fn arithmetic(min: f64, delta: f64, max: f64) -> AppResult<Vec<f64>> {
    if !min.is_finite() || !delta.is_finite() || !max.is_finite() {
        return Err(AppError::new("等值线数值必须是有限数字"));
    }
    if delta <= 0.0 {
        return Err(AppError::new("等值线 Delta 必须大于 0"));
    }
    if max < min {
        return Err(AppError::new("等值线 Maximum 不能小于 Minimum"));
    }
    let mut out = Vec::new();
    let mut value = min;
    let epsilon = delta * 1e-9;
    while value <= max + epsilon && out.len() <= MAX_LEVELS {
        out.push(round(value, 10));
        value += delta;
    }
    check_count(&out)?;
    Ok(out)
}

fn unique_sorted(values: &[f64]) -> AppResult<Vec<f64>> {
    if values.iter().any(|v| !v.is_finite()) {
        return Err(AppError::new("等值线数值必须是有限数字"));
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    sorted.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    check_count(&sorted)?;
    Ok(sorted)
}

fn from_delta(min: f64, max: f64, delta: f64) -> AppResult<Vec<f64>> {
    if !min.is_finite() || !max.is_finite() || !delta.is_finite() || delta <= 0.0 {
        return Err(AppError::new("数据范围或间隔无效，无法生成等值线"));
    }
    if max < min {
        return Err(AppError::new("数据最大值不能小于最小值"));
    }
    let mut out = Vec::new();
    let start = (min / delta).ceil() * delta;
    let epsilon = delta * 1e-9;
    let mut value = start;
    while value <= max + epsilon && out.len() <= MAX_LEVELS {
        out.push(round(value, 10));
        value += delta;
    }
    check_count(&out)?;
    Ok(out)
}

fn step125_delta(target: f64) -> AppResult<f64> {
    if !target.is_finite() || target <= 0.0 {
        return Err(AppError::new("数据范围无效，无法生成 1/2/5 等值线"));
    }
    let base = 10_f64.powf(target.log10().floor());
    let candidates = [base, 2.0 * base, 5.0 * base, 10.0 * base];
    candidates
        .into_iter()
        .min_by(|a, b| (a / target).ln().abs().total_cmp(&(b / target).ln().abs()))
        .ok_or_else(|| AppError::new("无法计算 1/2/5 间隔"))
}

fn one_significant_digit(value: f64) -> AppResult<f64> {
    if !value.is_finite() || value <= 0.0 {
        return Err(AppError::new("数据范围无效，无法生成线性等值线"));
    }
    let exponent = value.log10().floor();
    let scale = 10_f64.powf(exponent);
    let mantissa = (value / scale).round();
    Ok(if (mantissa - 10.0).abs() < f64::EPSILON {
        10.0 * scale
    } else {
        mantissa * scale
    })
}

/// 将 `100,10,130` 形式的输入解析为原始数值列表。
pub fn parse_manual_input(input: &str) -> AppResult<Vec<f64>> {
    let parts: Vec<&str> = input
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return Err(AppError::new("请输入等值线数值"));
    }
    let values: Vec<f64> = parts
        .iter()
        .map(|part| {
            part.parse::<f64>()
                .map_err(|_| AppError::new(format!("无法解析等值线数值 \"{part}\"")))
        })
        .collect::<AppResult<_>>()?;
    check_count(&values)?;
    Ok(values)
}

pub fn expand_levels(mode: &LevelMode, zmin: f64, zmax: f64) -> AppResult<Vec<f64>> {
    match mode {
        LevelMode::Manual(values) => {
            if values.len() == 3 && values[1] <= values[2] {
                arithmetic(values[0], values[1], values[2])
            } else {
                unique_sorted(values)
            }
        }
        LevelMode::Standard(n) => {
            if *n == 0 || *n > MAX_LEVELS {
                return Err(AppError::new(format!(
                    "自动分级数量必须在 1 到 {MAX_LEVELS} 之间"
                )));
            }
            if !zmin.is_finite() || !zmax.is_finite() || zmax < zmin {
                return Err(AppError::new("数据范围无效，无法生成等值线"));
            }
            if *n == 1 {
                return Ok(vec![zmin]);
            }
            let step = (zmax - zmin) / (*n - 1) as f64;
            Ok((0..*n).map(|i| round(zmin + i as f64 * step, 10)).collect())
        }
        LevelMode::Steps125(n) => {
            if *n == 0 || *n > MAX_LEVELS {
                return Err(AppError::new(format!(
                    "自动分级数量必须在 1 到 {MAX_LEVELS} 之间"
                )));
            }
            let delta = step125_delta((zmax - zmin) / *n as f64)?;
            from_delta(zmin, zmax, delta)
        }
        LevelMode::Linear(n) => {
            if *n == 0 || *n > MAX_LEVELS {
                return Err(AppError::new(format!(
                    "自动分级数量必须在 1 到 {MAX_LEVELS} 之间"
                )));
            }
            let delta = one_significant_digit((zmax - zmin) / *n as f64)?;
            from_delta(zmin, zmax, delta)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &[f64], b: &[f64]) {
        assert_eq!(a.len(), b.len(), "{a:?} != {b:?}");
        for (x, y) in a.iter().zip(b) {
            assert!((x - y).abs() < 1e-9, "{a:?} != {b:?}");
        }
    }

    #[test]
    fn parses_min_delta_max() {
        let raw = parse_manual_input("100,10,130").unwrap();
        close(
            &expand_levels(&LevelMode::Manual(raw), 90.0, 140.0).unwrap(),
            &[100.0, 110.0, 120.0, 130.0],
        );
    }

    #[test]
    fn parses_decimal_sequence() {
        let raw = parse_manual_input("0.5, 0.2, 1.5").unwrap();
        close(
            &expand_levels(&LevelMode::Manual(raw), 0.0, 2.0).unwrap(),
            &[0.5, 0.7, 0.9, 1.1, 1.3, 1.5],
        );
    }

    #[test]
    fn parses_arbitrary_values_and_deduplicates() {
        let raw = parse_manual_input("1.1,0.5,1.1,0.7").unwrap();
        close(
            &expand_levels(&LevelMode::Manual(raw), 0.0, 2.0).unwrap(),
            &[0.5, 0.7, 1.1],
        );
    }

    #[test]
    fn allows_up_to_500_levels_and_rejects_above() {
        let ok: Vec<f64> = (0..500).map(|i| i as f64).collect();
        assert_eq!(
            expand_levels(&LevelMode::Manual(ok), 0.0, 500.0).unwrap().len(),
            500
        );
        let too_many: Vec<f64> = (0..501).map(|i| i as f64).collect();
        assert!(expand_levels(&LevelMode::Manual(too_many), 0.0, 501.0).is_err());
        assert!(expand_levels(&LevelMode::Standard(500), 0.0, 100.0).is_ok());
        assert!(expand_levels(&LevelMode::Standard(501), 0.0, 100.0).is_err());
    }

    #[test]
    fn standard_and_auto_modes() {
        close(
            &expand_levels(&LevelMode::Standard(4), 0.0, 30.0).unwrap(),
            &[0.0, 10.0, 20.0, 30.0],
        );
        let steps = expand_levels(&LevelMode::Steps125(5), 0.0, 100.0).unwrap();
        assert!(steps.len() >= 5 && steps.len() <= 6);
        assert!(steps.windows(2).all(|p| (p[1] - p[0] - 20.0).abs() < 1e-9));
        let linear = expand_levels(&LevelMode::Linear(5), 0.0, 100.0).unwrap();
        assert!(linear.windows(2).all(|p| (p[1] - p[0] - 20.0).abs() < 1e-9));
    }

}
