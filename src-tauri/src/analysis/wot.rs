use crate::analysis::hull::{convex_hull_of_points, north_line};
use crate::core::model::{Series, WotMark, XyzPoint};

fn label_for(mark: Option<WotMark>) -> Option<String> {
    if mark.is_some_and(|m| m.is_quiet()) {
        return None;
    }
    match mark {
        Some(WotMark::Start) => Some("A".to_string()),
        Some(WotMark::Via) => Some("V".to_string()),
        Some(WotMark::End) => Some("E".to_string()),
        Some(WotMark::StartQuiet | WotMark::ViaQuiet | WotMark::EndQuiet) | None => None,
    }
}

/// 取 A/V/E 标记点按 x 排序；无标记时使用上凸链。
pub fn from_wot(points: &[XyzPoint]) -> Series {
    let marks: Vec<(usize, WotMark)> = points
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.wot_mark.map(|m| (i, m)))
        .collect();

    if marks.is_empty() {
        let line = north_line(&convex_hull_of_points(points), &[], points);
        return Series {
            name: "WOT".to_string(),
            x: line.iter().map(|p| p.0).collect(),
            y: line.iter().map(|p| p.1).collect(),
            labels: vec![None; line.len()],
        };
    }

    let mut selected: Vec<(f64, f64, Option<String>)> = marks
        .iter()
        .filter_map(|(index, mark)| {
            points
                .get(*index)
                .map(|p| (p.x, p.y, label_for(Some(*mark))))
        })
        .collect();
    selected.sort_by(|a, b| a.0.total_cmp(&b.0));
    selected.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);

    Series {
        name: "WOT".to_string(),
        x: selected.iter().map(|p| p.0).collect(),
        y: selected.iter().map(|p| p.1).collect(),
        labels: selected.into_iter().map(|p| p.2).collect(),
    }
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
    fn builds_series_from_marks_sorted_by_x() {
        let points = vec![
            point(2.0, 2.0, Some(WotMark::End)),
            point(0.0, 2.0, Some(WotMark::Start)),
            point(1.0, 3.0, Some(WotMark::ViaQuiet)),
            point(1.0, 0.0, None),
        ];
        let series = from_wot(&points);
        assert_eq!(series.x, vec![0.0, 1.0, 2.0]);
        assert_eq!(
            series.labels,
            vec![Some("A".into()), None, Some("E".into())]
        );
    }

    #[test]
    fn falls_back_to_north_line() {
        let points = vec![
            point(0.0, 0.0, None),
            point(1.0, 2.0, None),
            point(2.0, 0.0, None),
        ];
        let series = from_wot(&points);
        assert!(!series.x.is_empty());
        assert!(series.labels.iter().all(|l| l.is_none()));
    }

    #[test]
    fn fixture_map2_produces_three_marked_points() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("map2.asc");
        let dataset = crate::io::map_import::import_map(
            &path,
            crate::io::map_import::ImportOptions::default(),
        )
        .unwrap();
        let series = from_wot(&dataset.points);
        assert_eq!(series.x.len(), 3);
        assert!(series.x.windows(2).all(|p| p[0] < p[1]));
        assert_eq!(series.labels[0], Some("A".into()));
        assert_eq!(series.labels[2], Some("E".into()));
    }
}
