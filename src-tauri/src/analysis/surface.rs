use crate::core::map_payload::{SurfacePayload, SurfaceRequest};
use crate::core::model::{Grid, SurfaceKind};

fn downsample(grid: &Grid, max: usize) -> Grid {
    if max == 0 || (grid.nx <= max && grid.ny <= max) {
        return grid.clone();
    }
    let indices = |size: usize| -> Vec<usize> {
        let count = size.min(max).max(2);
        (0..count)
            .map(|k| ((k * (size - 1)) / (count - 1)).min(size - 1))
            .collect()
    };
    let cols = indices(grid.nx);
    let rows = indices(grid.ny);
    let x = cols.iter().map(|&i| grid.x[i]).collect();
    let y = rows.iter().map(|&j| grid.y[j]).collect();
    let z = rows
        .iter()
        .flat_map(|&j| cols.iter().map(move |&i| grid.z[j * grid.nx + i]))
        .collect();
    Grid {
        x,
        y,
        z,
        nx: cols.len(),
        ny: rows.len(),
    }
}

pub fn build_surface_payload(req: SurfaceRequest) -> SurfacePayload {
    let grid = req.grid;
    let grid = if matches!(
        req.style.kind,
        SurfaceKind::BargraphSolid | SurfaceKind::BargraphColor
    ) {
        downsample(&grid, 20)
    } else {
        downsample(&grid, req.max_dim.unwrap_or(180))
    };
    let z = grid
        .z
        .chunks(grid.nx)
        .map(|row| {
            row.iter()
                .map(|v| if v.is_finite() { Some(*v) } else { None })
                .collect()
        })
        .collect();

    let solid = matches!(
        req.style.kind,
        SurfaceKind::SolidColor | SurfaceKind::BargraphSolid
    );
    let colorscale = if solid {
        vec![
            (0.0, req.style.color.clone()),
            (1.0, req.style.color.clone()),
        ]
    } else {
        req.colorscale.clone()
    };

    SurfacePayload {
        x: grid.x,
        y: grid.y,
        z,
        colorscale,
        kind: req.style.kind,
        color: req.style.color,
        bar_width_pct: req.style.bar_width_pct,
        show_spikes: req.style.show_spikes || req.style.kind == SurfaceKind::Spikes,
        reverse: req.style.reverse,
        zmin: req.zmin,
        zmax: req.zmax,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::SurfaceStyle;

    fn request() -> SurfaceRequest {
        let nx = 4;
        let ny = 4;
        let x = (0..nx).map(|i| i as f64).collect::<Vec<_>>();
        let y = x.clone();
        let z = (0..nx * ny).map(|i| i as f64).collect::<Vec<_>>();
        SurfaceRequest {
            grid: Grid { x, y, z, nx, ny },
            style: SurfaceStyle::default(),
            colorscale: vec![(0.0, "#000000".into()), (1.0, "#ffffff".into())],
            zmin: 0.0,
            zmax: 15.0,
            max_dim: None,
        }
    }

    #[test]
    fn bargraph_downsamples_to_20_by_20() {
        let mut req = request();
        req.grid = Grid {
            x: (0..40).map(|i| i as f64).collect(),
            y: (0..40).map(|i| i as f64).collect(),
            z: vec![1.0; 1600],
            nx: 40,
            ny: 40,
        };
        req.style.kind = SurfaceKind::BargraphColor;
        let payload = build_surface_payload(req);
        assert_eq!(payload.z.len(), 20);
        assert!(payload.z.iter().all(|row| row.len() == 20));
    }
}

#[cfg(test)]
mod max_dim_tests {
    use super::*;
    use crate::core::model::SurfaceStyle;

    #[test]
    fn max_dim_overrides_or_disables_surface_downsampling() {
        let nx = 40;
        let ny = 30;
        let mut base = SurfaceRequest {
            grid: Grid {
                x: (0..nx).map(|i| i as f64).collect(),
                y: (0..ny).map(|i| i as f64).collect(),
                z: (0..nx * ny).map(|i| (i % 20) as f64).collect(),
                nx,
                ny,
            },
            style: SurfaceStyle::default(),
            colorscale: vec![(0.0, "#000000".into()), (1.0, "#ffffff".into())],
            zmin: 0.0,
            zmax: 19.0,
            max_dim: None,
        };
        assert_eq!(build_surface_payload(base.clone()).x.len(), 40);

        base.max_dim = Some(10);
        let small = build_surface_payload(base.clone());
        assert_eq!(small.x.len(), 10);
        assert_eq!(small.y.len(), 10);

        base.max_dim = Some(0);
        let full = build_surface_payload(base);
        assert_eq!((full.x.len(), full.y.len()), (40, 30));
        assert_eq!(full.z.len(), 30);
        assert_eq!(full.z[0].len(), 40);
    }
}
