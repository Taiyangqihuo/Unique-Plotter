use crate::core::error::{AppError, AppResult};
use crate::core::model::Series;
use scirs2_core::ndarray::Array1;
use scirs2_signal::median::{MedianConfig, median_filter_1d};
use scirs2_signal::parallel_filtering_v2::parallel_moving_average;
use scirs2_signal::savgol_filter;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SmoothMethod {
    MovingAverage,
    Median,
    SavitzkyGolay,
}

fn mapped_error(context: &str, err: impl std::fmt::Display) -> AppError {
    AppError::new(format!("{context}: {err}"))
}

/// 对主系列按 X 升序后的 Y 序列执行平滑，返回与有效点一一对应的 Series。
pub fn smooth_series(
    series: &Series,
    method: SmoothMethod,
    window: usize,
    polyorder: usize,
) -> AppResult<Series> {
    let mut pairs: Vec<(f64, f64)> = series
        .x
        .iter()
        .zip(series.y.iter())
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| (*x, *y))
        .collect();
    if pairs.len() < 3 {
        return Err(AppError::new("平滑至少需要 3 个有限数据点"));
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let x_values: Vec<f64> = pairs.iter().map(|(x, _)| *x).collect();
    let values: Vec<f64> = pairs.iter().map(|(_, y)| *y).collect();
    let len = values.len();

    let filtered = match method {
        SmoothMethod::MovingAverage => {
            if window < 2 || window > len {
                return Err(AppError::new(format!(
                    "移动平均窗口必须在 2 到 {len} 之间"
                )));
            }
            let input = Array1::from_vec(values);
            let output = parallel_moving_average(&input, window)
                .map_err(|err| mapped_error("移动平均计算失败", err))?;
            output.to_vec()
        }
        SmoothMethod::Median => {
            if window < 3 || window % 2 == 0 || window > len {
                return Err(AppError::new(format!(
                    "中值滤波窗口必须是 3 到 {len} 之间的奇数"
                )));
            }
            let input = Array1::from_vec(values);
            let output = median_filter_1d(&input, window, &MedianConfig::default())
                .map_err(|err| mapped_error("中值滤波计算失败", err))?;
            output.to_vec()
        }
        SmoothMethod::SavitzkyGolay => {
            if window < 3 || window % 2 == 0 || window > len {
                return Err(AppError::new(format!(
                    "Savitzky-Golay 窗口必须是 3 到 {len} 之间的奇数"
                )));
            }
            if polyorder >= window || window < polyorder + 2 {
                return Err(AppError::new(format!(
                    "Savitzky-Golay 多项式阶数必须小于窗口且窗口至少为阶数 + 2（当前窗口 {window}，阶数 {polyorder}）"
                )));
            }
            savgol_filter(&values, window, polyorder, None, None, Some("interp"), None)
                .map_err(|err| mapped_error("Savitzky-Golay 平滑失败", err))?
        }
    };

    if filtered.len() != x_values.len() {
        return Err(AppError::new("平滑结果长度与输入序列不一致"));
    }
    if filtered.iter().any(|value| !value.is_finite()) {
        return Err(AppError::new("平滑结果包含非有限值，请检查窗口与输入数据"));
    }

    Ok(Series {
        name: format!("{} · 平滑", series.name),
        x: x_values,
        y: filtered,
        labels: vec![None; len],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(x: &[f64], y: &[f64]) -> Series {
        Series {
            name: "test".to_string(),
            x: x.to_vec(),
            y: y.to_vec(),
            labels: vec![None; x.len()],
        }
    }

    #[test]
    fn savitzky_golay_preserves_quadratic_series() {
        let x: Vec<f64> = (0..21).map(|i| i as f64).collect();
        let y: Vec<f64> = x.iter().map(|value| value * value).collect();
        let result =
            smooth_series(&series(&x, &y), SmoothMethod::SavitzkyGolay, 5, 2).unwrap();
        assert_eq!(result.x, x);
        for (got, expected) in result.y.iter().zip(y.iter()) {
            assert!((got - expected).abs() < 1e-5, "{got} vs {expected}");
        }
    }

    #[test]
    fn moving_average_and_median_smooth_outliers() {
        let x: Vec<f64> = (0..7).map(|i| i as f64).collect();
        let y = vec![1.0, 1.0, 1.0, 9.0, 1.0, 1.0, 1.0];
        let averaged = smooth_series(&series(&x, &y), SmoothMethod::MovingAverage, 3, 0).unwrap();
        assert!((averaged.y[3] - (11.0 / 3.0)).abs() < 1e-9);

        let median = smooth_series(&series(&x, &y), SmoothMethod::Median, 3, 0).unwrap();
        assert!((median.y[3] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sorts_unsorted_points_before_smoothing() {
        let result = smooth_series(
            &series(&[2.0, 0.0, 1.0], &[3.0, 1.0, 2.0]),
            SmoothMethod::MovingAverage,
            3,
            0,
        )
        .unwrap();
        assert_eq!(result.x, vec![0.0, 1.0, 2.0]);
        assert_eq!(result.labels.len(), 3);
        assert!(result.y.iter().all(|value| value.is_finite()));
    }

    #[test]
    fn rejects_invalid_parameters() {
        let s = series(&[0.0, 1.0, 2.0, 3.0, 4.0], &[0.0; 5]);
        assert!(smooth_series(&s, SmoothMethod::Median, 2, 0).is_err());
        assert!(smooth_series(&s, SmoothMethod::Median, 7, 0).is_err());
        assert!(smooth_series(&s, SmoothMethod::SavitzkyGolay, 5, 4).is_err());
        assert!(smooth_series(&s, SmoothMethod::MovingAverage, 1, 0).is_err());
        assert!(smooth_series(&series(&[0.0, 1.0], &[1.0, 2.0]), SmoothMethod::Median, 3, 0).is_err());
    }
}
