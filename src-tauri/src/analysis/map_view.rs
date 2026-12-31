use crate::analysis::colorscale::{PALETTES, build_bands, build_colorscale};
use crate::core::error::{AppError, AppResult};
use crate::core::levels::{LevelMode, expand_levels, parse_manual_input};
use crate::core::map_payload::{MapBuildRequest, MapPlotPayload};
use crate::core::model::{AutoMode, IsolineStyle, StrokeStyle};

fn finite_range(grid: &crate::core::model::Grid) -> AppResult<(f64, f64)> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for value in &grid.z {
        if value.is_finite() {
            lo = lo.min(*value);
            hi = hi.max(*value);
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return Err(AppError::new("网格中没有有效 Z 值，无法生成等值线"));
    }
    Ok((lo, hi))
}

pub fn resolve_levels_from_request(
    req: &MapBuildRequest,
    zmin: f64,
    zmax: f64,
) -> AppResult<Vec<f64>> {
    let mode = match req.auto_mode {
        AutoMode::Manual => LevelMode::Manual(parse_manual_input(&req.level_expression)?),
        AutoMode::Standard => LevelMode::Standard(req.auto_count),
        AutoMode::Steps125 => LevelMode::Steps125(req.auto_count),
        AutoMode::Linear => LevelMode::Linear(req.auto_count),
    };
    expand_levels(&mode, zmin, zmax)
}

pub fn build_map_view(req: MapBuildRequest) -> AppResult<MapPlotPayload> {
    let (zmin, zmax) = finite_range(&req.grid)?;
    let levels = resolve_levels_from_request(&req, zmin, zmax)?;
    let palette = if PALETTES.contains(&req.palette.as_str()) {
        req.palette.clone()
    } else {
        let user = crate::analysis::colorscale::list_user_colormaps()?;
        if user.contains_key(&req.palette) {
            req.palette.clone()
        } else {
            "viridis".to_string()
        }
    };
    let bands = build_bands(&levels, zmin, zmax, &palette, req.reverse);
    let style = IsolineStyle {
        levels: levels.clone(),
        bands: bands.clone(),
        fill_enabled: req.fill_enabled,
        label_decimals: req.label_decimals,
        label_exponential: req.label_exponential,
        line_style: StrokeStyle {
            color: req.line_color.clone(),
            width: req.line_width,
            smoothing: req.line_smoothing,
        },
        ..Default::default()
    };
    let colorscale = build_colorscale(&style, zmin, zmax);
    let mut palette_names = PALETTES.iter().map(|p| p.to_string()).collect::<Vec<_>>();
    for name in crate::analysis::colorscale::list_user_colormaps()?.keys() {
        if !palette_names.contains(name) {
            palette_names.push(name.clone());
        }
    }
    let label_format = if req.label_exponential {
        ".2e".to_string()
    } else {
        format!(".{}f", req.label_decimals)
    };

    Ok(MapPlotPayload {
        grid: req.grid,
        hull: req.hull,
        levels,
        bands,
        colorscale,
        palette_names,
        fill_enabled: req.fill_enabled,
        show_color_legend: req.show_color_legend && req.fill_enabled,
        reverse: req.reverse,
        label_shadow: req.label_shadow,
        label_format,
        line: style.line_style,
        wot_line: req.wot_line,
        wot_labels: req.wot_labels,
        zmin,
        zmax,
        x_name: req.x_name,
        x_unit: req.x_unit,
        y_name: req.y_name,
        y_unit: req.y_unit,
        z_name: req.z_name,
        z_unit: req.z_unit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::colorscale::palette_stops;
    use crate::core::model::{AutoMode, Grid};

    fn request(expression: &str) -> MapBuildRequest {
        let nx = 6;
        let ny = 6;
        let x = (0..nx).map(|i| i as f64 * 10.0).collect::<Vec<_>>();
        let y = (0..ny).map(|j| j as f64).collect::<Vec<_>>();
        let z = (0..nx * ny)
            .map(|i| 95.0 + i as f64 * 0.6)
            .collect::<Vec<_>>();
        MapBuildRequest {
            grid: Grid { x, y, z, nx, ny },
            level_expression: expression.to_string(),
            auto_mode: AutoMode::Manual,
            auto_count: 10,
            palette: "viridis".to_string(),
            reverse: false,
            fill_enabled: true,
            show_color_legend: true,
            label_decimals: 1,
            label_exponential: false,
            label_shadow: false,
            line_color: "#2b2b2b".to_string(),
            line_width: 1.0,
            line_smoothing: 0.0,
            x_name: "N".to_string(),
            x_unit: "rpm".to_string(),
            y_name: "PME".to_string(),
            y_unit: "bar".to_string(),
            z_name: "BEFF".to_string(),
            z_unit: "g/kWh".to_string(),
            hull: Vec::new(),
            wot_line: Vec::new(),
            wot_labels: Vec::new(),
        }
    }

    #[test]
    fn builds_equidistant_payload() {
        let payload = build_map_view(request("100,5,115")).unwrap();
        assert_eq!(payload.levels, vec![100.0, 105.0, 110.0, 115.0]);
        assert_eq!(payload.bands.len(), 5);
        assert!(payload.bands.windows(2).all(|pair| pair[0].hi == pair[1].lo));
        assert_eq!(payload.label_format, ".1f");
    }

    #[test]
    fn bands_skip_out_of_range_levels_and_cover_data_extent() {
        let payload = build_map_view(request("100,10,130")).unwrap();
        // 数据范围为 95..116，仅 100、110 在内部；120、130 不应产生零宽色块。
        assert_eq!(payload.bands.len(), 3);
        assert_eq!((payload.bands[0].lo, payload.bands[2].hi), (95.0, 116.0));
        assert!(payload.bands.iter().all(|band| band.hi > band.lo));
    }

    #[test]
    fn builds_non_equidistant_payload() {
        let payload = build_map_view(request("100,104,109,115")).unwrap();
        assert_eq!(payload.bands.len(), 5);
    }

    #[test]
    fn palette_stops_are_available_for_builtins() {
        assert_eq!(palette_stops("viridis").len(), 9);
    }

    #[test]
    fn palette_and_reverse_update_bands_and_colorscale() {
        let mut req = request("100,104,109,115");
        let viridis = build_map_view(req.clone()).unwrap();
        req.palette = "turbo".to_string();
        let turbo = build_map_view(req.clone()).unwrap();
        assert_ne!(viridis.bands[0].color, turbo.bands[0].color);
        assert_ne!(viridis.colorscale, turbo.colorscale);

        req.reverse = true;
        let reversed = build_map_view(req).unwrap();
        assert_eq!(reversed.bands[0].color, turbo.bands.last().unwrap().color);
        assert_eq!(
            reversed.bands.last().unwrap().color,
            turbo.bands[0].color
        );
        assert_eq!(reversed.colorscale[0].1, reversed.bands[0].color);
        assert_eq!(
            reversed.colorscale.last().unwrap().1,
            reversed.bands.last().unwrap().color
        );
        assert_ne!(reversed.colorscale, turbo.colorscale);
    }

    #[test]
    fn real_engine_csv_auto_levels_cover_data_range() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("发动机万有特性.csv");
        let dataset = crate::io::map_import::import_map(
            &path,
            crate::io::map_import::ImportOptions::default(),
        )
        .unwrap();
        let grid = crate::analysis::grid::interpolate(
            &dataset.points,
            &crate::analysis::grid::InterpOptions::default(),
        )
        .unwrap();
        let mut req = request("");
        req.grid = grid;
        req.auto_mode = AutoMode::Standard;
        req.auto_count = 10;
        let payload = build_map_view(req).unwrap();
        assert_eq!(payload.levels.len(), 10);
        assert!(payload.levels[0] >= payload.zmin - 1e-6);
        assert!(payload.levels[9] <= payload.zmax + 1e-6);
        assert!(payload.levels[0] > 200.0);
    }

}
