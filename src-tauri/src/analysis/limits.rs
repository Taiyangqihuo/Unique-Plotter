use crate::core::error::{AppError, AppResult};
use crate::core::model::Series;
use serde::{Deserialize, Serialize};

const MAX_INTERVALS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LimitDirection {
    Above,
    Below,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitInterval {
    pub start_x: f64,
    pub end_x: f64,
    pub duration: f64,
    pub peak_x: f64,
    pub peak_y: f64,
    pub max_excess: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitReport {
    pub direction: LimitDirection,
    pub threshold: f64,
    pub series_name: String,
    pub count: usize,
    pub intervals: Vec<LimitInterval>,
    pub intervals_truncated: bool,
    pub total_span: f64,
    pub x_span: f64,
    pub coverage: f64,
    pub max_excess: f64,
    pub min_y: f64,
    pub max_y: f64,
    pub over_points: usize,
}

struct ActiveInterval {
    start_x: f64,
    peak_x: f64,
    peak_y: f64,
}

fn is_over(value: f64, threshold: f64, direction: LimitDirection) -> bool {
    match direction {
        LimitDirection::Above => value > threshold,
        LimitDirection::Below => value < threshold,
    }
}

fn update_peak(active: &mut ActiveInterval, x: f64, y: f64, direction: LimitDirection) {
    let more_extreme = match direction {
        LimitDirection::Above => y > active.peak_y,
        LimitDirection::Below => y < active.peak_y,
    };
    if more_extreme {
        active.peak_x = x;
        active.peak_y = y;
    }
}

fn crossing_x(x0: f64, y0: f64, x1: f64, y1: f64, threshold: f64) -> f64 {
    if (y1 - y0).abs() <= f64::EPSILON {
        return x1;
    }
    let t = ((threshold - y0) / (y1 - y0)).clamp(0.0, 1.0);
    x0 + (x1 - x0) * t
}

fn choose_peak(
    candidate: (f64, f64),
    current: (f64, f64),
    direction: LimitDirection,
) -> (f64, f64) {
    let better = match direction {
        LimitDirection::Above => candidate.1 > current.1,
        LimitDirection::Below => candidate.1 < current.1,
    };
    if better {
        candidate
    } else {
        current
    }
}

/// 计算序列相对阈值的越限区间与汇总统计。
///
/// 点按 x 升序参与分析；阈值线穿越位置在相邻采样点之间线性插值。
/// 阈值恰好相等不计为越限，起点/终点已越限的区间按数据边界闭合。
pub fn analyze_limit(
    series: &Series,
    threshold: f64,
    direction: LimitDirection,
) -> AppResult<LimitReport> {
    if !threshold.is_finite() {
        return Err(AppError::new("阈值必须是有限数值"));
    }
    let mut pts: Vec<(f64, f64)> = series
        .x
        .iter()
        .zip(series.y.iter())
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| (*x, *y))
        .collect();
    if pts.len() < 2 {
        return Err(AppError::new("越限分析至少需要 2 个有限数据点"));
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));

    let first_x = pts[0].0;
    let last_x = pts[pts.len() - 1].0;
    let x_span = (last_x - first_x).abs();
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut over_points = 0usize;
    for &(_, y) in &pts {
        min_y = min_y.min(y);
        max_y = max_y.max(y);
        if is_over(y, threshold, direction) {
            over_points += 1;
        }
    }

    let mut intervals = Vec::new();
    let mut truncated = false;
    let mut count = 0usize;
    let mut total_span = 0.0f64;
    let mut max_excess = 0.0f64;

    let mut push_interval = |active: ActiveInterval, end_x: f64| {
        let duration = (end_x - active.start_x).max(0.0);
        let excess = match direction {
            LimitDirection::Above => (active.peak_y - threshold).max(0.0),
            LimitDirection::Below => (threshold - active.peak_y).max(0.0),
        };
        count += 1;
        total_span += duration;
        max_excess = max_excess.max(excess);
        if intervals.len() < MAX_INTERVALS {
            intervals.push(LimitInterval {
                start_x: active.start_x,
                end_x,
                duration,
                peak_x: active.peak_x,
                peak_y: active.peak_y,
                max_excess: excess,
            });
        } else {
            truncated = true;
        }
    };

    let mut active: Option<ActiveInterval> = None;
    let mut prev = pts[0];
    if is_over(prev.1, threshold, direction) {
        active = Some(ActiveInterval {
            start_x: prev.0,
            peak_x: prev.0,
            peak_y: prev.1,
        });
    }

    for &(x, y) in &pts[1..] {
        let prev_over = is_over(prev.1, threshold, direction);
        let cur_over = is_over(y, threshold, direction);
        match (prev_over, cur_over) {
            (false, true) => {
                active = Some(ActiveInterval {
                    start_x: crossing_x(prev.0, prev.1, x, y, threshold),
                    peak_x: x,
                    peak_y: y,
                });
            }
            (true, false) => {
                if let Some(open) = active.take() {
                    let end_x = crossing_x(prev.0, prev.1, x, y, threshold);
                    push_interval(open, end_x);
                }
            }
            (true, true) => {
                if let Some(open) = active.as_mut() {
                    update_peak(open, x, y, direction);
                }
            }
            (false, false) => {}
        }
        prev = (x, y);
    }
    if let Some(open) = active.take() {
        let end_x = prev.0;
        let peak = choose_peak((prev.0, prev.1), (open.peak_x, open.peak_y), direction);
        push_interval(
            ActiveInterval {
                start_x: open.start_x,
                peak_x: peak.0,
                peak_y: peak.1,
            },
            end_x,
        );
    }

    let coverage = if x_span > 1e-12 {
        (total_span / x_span).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Ok(LimitReport {
        direction,
        threshold,
        series_name: series.name.clone(),
        count,
        intervals,
        intervals_truncated: truncated,
        total_span,
        x_span,
        coverage,
        max_excess,
        min_y,
        max_y,
        over_points,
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
    fn above_threshold_finds_two_intervals_and_peaks() {
        let s = series(&[0., 1., 2., 3., 4., 5.], &[0., 2., 4., 1., 3., 0.]);
        let r = analyze_limit(&s, 2.5, LimitDirection::Above).unwrap();
        assert_eq!(r.count, 2);
        assert_eq!(r.intervals.len(), 2);
        assert_eq!(r.over_points, 2);
        assert!((r.intervals[0].start_x - 1.25).abs() < 1e-9);
        assert!((r.intervals[0].end_x - 2.5).abs() < 1e-9);
        assert!((r.intervals[0].peak_y - 4.0).abs() < 1e-9);
        assert!((r.intervals[0].max_excess - 1.5).abs() < 1e-9);
        assert!((r.intervals[1].start_x - 3.75).abs() < 1e-9);
        assert!((r.intervals[1].end_x - (4.0 + 1.0 / 6.0)).abs() < 1e-9);
        assert!((r.max_excess - 1.5).abs() < 1e-9);
        assert!((r.total_span - (1.25 + 5.0 / 12.0)).abs() < 1e-9);
        assert!((r.coverage - r.total_span / 5.0).abs() < 1e-9);
        assert!((r.min_y - 0.0).abs() < 1e-9);
        assert!((r.max_y - 4.0).abs() < 1e-9);
        assert!(!r.intervals_truncated);
    }

    #[test]
    fn below_threshold_with_open_end_is_handled() {
        let s = series(&[0., 1., 2., 3.], &[5., 1., 4., -1.]);
        let r = analyze_limit(&s, 2.0, LimitDirection::Below).unwrap();
        assert_eq!(r.count, 2);
        assert!((r.intervals[0].start_x - 0.75).abs() < 1e-9);
        assert!((r.intervals[0].end_x - (4.0 / 3.0)).abs() < 1e-9);
        assert!((r.intervals[0].peak_y - 1.0).abs() < 1e-9);
        assert!((r.intervals[0].max_excess - 1.0).abs() < 1e-9);
        assert!((r.intervals[1].start_x - 2.4).abs() < 1e-9);
        assert!((r.intervals[1].end_x - 3.0).abs() < 1e-9);
        assert!((r.intervals[1].peak_y - (-1.0)).abs() < 1e-9);
        assert!((r.max_excess - 3.0).abs() < 1e-9);
        assert_eq!(r.over_points, 2);

        let open_start = series(&[0., 1., 2.], &[1.5, 4., -1.]);
        let r2 = analyze_limit(&open_start, 2.0, LimitDirection::Below).unwrap();
        assert_eq!(r2.count, 2);
        assert!((r2.intervals[0].start_x - 0.0).abs() < 1e-9);
        assert!((r2.intervals[0].end_x - 0.2).abs() < 1e-9);
    }

    #[test]
    fn spike_and_unsorted_x_are_handled() {
        let s = series(&[0., 1., 2.], &[0., 5., 0.]);
        let r = analyze_limit(&s, 2.0, LimitDirection::Above).unwrap();
        assert_eq!(r.count, 1);
        assert!((r.intervals[0].start_x - 0.4).abs() < 1e-9);
        assert!((r.intervals[0].end_x - 1.6).abs() < 1e-9);
        assert!((r.intervals[0].max_excess - 3.0).abs() < 1e-9);

        let unsorted = series(&[2., 0., 1.], &[4., 0., 2.]);
        let r2 = analyze_limit(&unsorted, 2.5, LimitDirection::Above).unwrap();
        assert_eq!(r2.count, 1);
        assert!((r2.intervals[0].start_x - 1.25).abs() < 1e-9);
        assert!((r2.intervals[0].end_x - 2.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_invalid_inputs() {
        let s = series(&[0., 1.], &[1., 2.]);
        assert!(analyze_limit(&s, f64::NAN, LimitDirection::Above).is_err());
        assert!(analyze_limit(&s, 1.0, LimitDirection::Above).is_ok());

        let short = series(&[0.], &[1.]);
        assert!(analyze_limit(&short, 1.0, LimitDirection::Below).is_err());

        let nan = series(&[0., 1., 2.], &[1., f64::NAN, f64::INFINITY]);
        assert!(analyze_limit(&nan, 1.0, LimitDirection::Above).is_err());
    }
}
