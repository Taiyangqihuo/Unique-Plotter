use crate::core::error::{AppError, AppResult};
use crate::core::model::{WotMark, XyzPoint};
use scirs2_core::ndarray::Array2;
use scirs2_spatial::convex_hull::convex_hull as scirs_convex_hull;
pub use scirs2_spatial::geo::point_in_polygon;

/// scirs2 凸包包装：去重、统一逆时针并闭合。点数不足或退化时返回空。
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    if points.len() < 3 {
        return Vec::new();
    }
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    sorted.dedup();
    let Ok(coords) = Array2::from_shape_vec(
        (sorted.len(), 2),
        sorted.iter().flat_map(|p| [p.0, p.1]).collect(),
    ) else {
        return Vec::new();
    };
    let Ok(vertices) = scirs_convex_hull(&coords.view()) else {
        return Vec::new();
    };
    let mut hull: Vec<(f64, f64)> = vertices.rows().into_iter().map(|r| (r[0], r[1])).collect();
    if hull.len() < 3 {
        return Vec::new();
    }
    let area: f64 = (0..hull.len())
        .map(|i| {
            let a = hull[i];
            let b = hull[(i + 1) % hull.len()];
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    if area < 0.0 {
        hull.reverse();
    }
    hull.push(hull[0]);
    hull
}

pub fn convex_hull_of_points(points: &[XyzPoint]) -> Vec<(f64, f64)> {
    convex_hull(&points.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>())
}

fn open_points(hull: &[(f64, f64)]) -> &[(f64, f64)] {
    if hull.len() >= 2 && hull.first() == hull.last() {
        &hull[..hull.len() - 1]
    } else {
        hull
    }
}

/// 返回 (上凸链, 下凸链)，均按 x 从左到右。
pub fn upper_lower_chains(hull: &[(f64, f64)]) -> (Vec<(f64, f64)>, Vec<(f64, f64)>) {
    let pts = open_points(hull);
    if pts.len() < 2 {
        return (pts.to_vec(), pts.to_vec());
    }
    let min_i = pts
        .iter()
        .enumerate()
        .fold((0usize, f64::INFINITY), |best, (i, p)| {
            if p.0 < best.1 { (i, p.0) } else { best }
        })
        .0;
    let max_i = pts
        .iter()
        .enumerate()
        .fold((0usize, f64::NEG_INFINITY), |best, (i, p)| {
            if p.0 > best.1 { (i, p.0) } else { best }
        })
        .0;

    let mut upper = Vec::new();
    let mut i = max_i;
    loop {
        upper.push(pts[i]);
        if i == min_i {
            break;
        }
        i = (i + 1) % pts.len();
    }
    upper.reverse();

    let mut lower = Vec::new();
    let mut i = min_i;
    loop {
        lower.push(pts[i]);
        if i == max_i {
            break;
        }
        i = (i + 1) % pts.len();
    }
    (upper, lower)
}

fn chain_y_at_x(chain: &[(f64, f64)], x: f64) -> Option<f64> {
    for pair in chain.windows(2) {
        let (x1, y1) = pair[0];
        let (x2, y2) = pair[1];
        if (x >= x1 && x <= x2) || (x >= x2 && x <= x1) {
            if (x2 - x1).abs() < f64::EPSILON {
                return Some((y1 + y2) / 2.0);
            }
            return Some(y1 + (x - x1) * (y2 - y1) / (x2 - x1));
        }
    }
    None
}

/// 点是否位于凸包北侧（上、下凸链中线的上方）。
pub fn is_north_side(x: f64, y: f64, hull: &[(f64, f64)], tolerance: f64) -> bool {
    let (upper, lower) = upper_lower_chains(hull);
    match (chain_y_at_x(&upper, x), chain_y_at_x(&lower, x)) {
        (Some(uy), Some(ly)) => y + tolerance >= (uy + ly) / 2.0,
        _ => false,
    }
}

/// 有 A/V/E 标记时按 x 升序取标记点；否则取凸包上凸链。
pub fn north_line(
    hull: &[(f64, f64)],
    marks: &[(usize, WotMark)],
    points: &[XyzPoint],
) -> Vec<(f64, f64)> {
    if hull.is_empty() {
        return Vec::new();
    }
    let (upper, _) = upper_lower_chains(hull);
    if marks.is_empty() {
        return upper;
    }
    let mut selected: Vec<(f64, f64)> = marks
        .iter()
        .filter_map(|(index, _)| points.get(*index))
        .filter(|p| is_north_side(p.x, p.y, hull, 1e-6))
        .map(|p| (p.x, p.y))
        .collect();
    selected.sort_by(|a, b| a.0.total_cmp(&b.0));
    selected.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    if selected.is_empty() { upper } else { selected }
}

/// 检查 A/E 标记顺序与北侧位置。
pub fn validate_wot_marks(points: &[XyzPoint]) -> AppResult<()> {
    let marked: Vec<&XyzPoint> = points.iter().filter(|p| p.wot_mark.is_some()).collect();
    if marked.is_empty() {
        return Ok(());
    }
    let start = marked
        .iter()
        .find(|p| matches!(p.wot_mark, Some(WotMark::Start | WotMark::StartQuiet)));
    let end = marked
        .iter()
        .find(|p| matches!(p.wot_mark, Some(WotMark::End | WotMark::EndQuiet)));
    if let (Some(start), Some(end)) = (start, end) {
        if start.x >= end.x {
            return Err(AppError::new("WOT 起点 A 的转速必须小于终点 E"));
        }
        let hull = convex_hull_of_points(points);
        if !is_north_side(start.x, start.y, &hull, 1e-6)
            || !is_north_side(end.x, end.y, &hull, 1e-6)
        {
            return Err(AppError::new("WOT 起点 A 与终点 E 必须位于数据凸包北侧"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64, mark: Option<WotMark>) -> XyzPoint {
        XyzPoint {
            x,
            y,
            z: 1.0,
            wot_mark: mark,
            label: None,
        }
    }

    #[test]
    fn convex_hull_is_closed_and_ccw() {
        let pts = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.5, 0.5)];
        let hull = convex_hull(&pts);
        assert_eq!(hull.first(), hull.last());
        assert_eq!(hull.len(), 5);
        let area: f64 = (0..hull.len() - 1)
            .map(|i| hull[i].0 * hull[i + 1].1 - hull[i + 1].0 * hull[i].1)
            .sum();
        assert!(area > 0.0);
    }

    #[test]
    fn point_in_polygon_handles_boundary_less_case() {
        let poly = vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)];
        assert!(point_in_polygon(1.0, 1.0, &poly));
        assert!(!point_in_polygon(3.0, 1.0, &poly));
    }

    #[test]
    fn north_line_uses_marked_points_in_x_order() {
        let points = vec![
            point(0.0, 0.0, None),
            point(0.0, 2.0, Some(WotMark::Start)),
            point(1.0, 3.0, Some(WotMark::Via)),
            point(2.0, 2.0, Some(WotMark::End)),
            point(2.0, 0.0, None),
        ];
        let hull = convex_hull_of_points(&points);
        let marks = vec![(1, WotMark::Start), (2, WotMark::Via), (3, WotMark::End)];
        let line = north_line(&hull, &marks, &points);
        assert_eq!(line.len(), 3);
        assert!(line.windows(2).all(|p| p[0].0 < p[1].0));
    }

    #[test]
    fn north_line_without_marks_returns_upper_chain() {
        let points = vec![
            point(0.0, 0.0, None),
            point(1.0, 2.0, None),
            point(2.0, 0.0, None),
        ];
        let hull = convex_hull_of_points(&points);
        let line = north_line(&hull, &[], &points);
        assert_eq!(line.len(), 3);
        assert_eq!(line[0], (0.0, 0.0));
        assert_eq!(line[1], (1.0, 2.0));
        assert_eq!(line[2], (2.0, 0.0));
    }

    #[test]
    fn validates_wot_order_and_north_side() {
        let points = vec![
            point(0.0, 2.0, Some(WotMark::Start)),
            point(1.0, 3.0, Some(WotMark::Via)),
            point(2.0, 2.0, Some(WotMark::End)),
            point(1.0, 0.0, None),
        ];
        assert!(validate_wot_marks(&points).is_ok());
        let mut bad = points.clone();
        bad[0].x = 5.0;
        assert!(validate_wot_marks(&bad).is_err());
    }
}
