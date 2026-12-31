use crate::core::error::{AppError, AppResult};
use crate::core::model::{ColorBand, IsolineStyle};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub const PALETTES: [&str; 7] = [
    "viridis", "turbo", "plasma", "thermal", "rainbow", "gray", "coolwarm",
];

const VIRIDIS: [&str; 9] = [
    "#440154", "#482878", "#3e4a89", "#31688e", "#26828e", "#1f9e89", "#35b779", "#a2d926",
    "#fde725",
];
const TURBO: [&str; 9] = [
    "#30123b", "#3b4cc0", "#3d8bfd", "#46b8f3", "#60d3c1", "#a2e45b", "#e9d502", "#fb8019",
    "#b40426",
];
const PLASMA: [&str; 9] = [
    "#0d0887", "#46039f", "#7201a8", "#9c179e", "#bd3786", "#d8576b", "#ed7953", "#fdb32f",
    "#f0f921",
];
const THERMAL: [&str; 9] = [
    "#3b0f70", "#641a80", "#8c2981", "#b6376b", "#de4968", "#f66e5c", "#fe9f6d", "#fecf92",
    "#fffcf5",
];
const RAINBOW: [&str; 9] = [
    "#660099", "#3333cc", "#0066ff", "#00a6a6", "#00cc66", "#66cc00", "#ffcc00", "#ff6600",
    "#cc0000",
];
const GRAY: [&str; 9] = [
    "#111111", "#2e2e2e", "#4b4b4b", "#686868", "#858585", "#a2a2a2", "#bfbfbf", "#dcdcdc",
    "#f9f9f9",
];
const COOLWARM: [&str; 9] = [
    "#3b4cc0", "#5c81d8", "#8fb4e8", "#c3d7f2", "#f7f7f7", "#f5c2a8", "#e88b6e", "#c64a3d",
    "#a50026",
];

fn palette_colors(name: &str) -> Vec<String> {
    let colors: &[&str] = match name {
        "turbo" => &TURBO,
        "plasma" => &PLASMA,
        "thermal" => &THERMAL,
        "rainbow" => &RAINBOW,
        "gray" => &GRAY,
        "coolwarm" => &COOLWARM,
        _ => &VIRIDIS,
    };
    colors.iter().map(|c| c.to_string()).collect()
}

pub fn palette_stops(name: &str) -> Vec<(f64, String)> {
    if !PALETTES.contains(&name) {
        if let Ok(maps) = list_user_colormaps() {
            if let Some(stops) = maps.get(name) {
                return stops.clone();
            }
        }
    }
    let colors = palette_colors(name);
    let last = colors.len().saturating_sub(1);
    colors
        .into_iter()
        .enumerate()
        .map(|(i, color)| (i as f64 / last as f64, color))
        .collect()
}

fn interpolate_hex(a: &str, b: &str, t: f64) -> String {
    let parse = |hex: &str| -> [u8; 3] {
        let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
        [
            ((value >> 16) & 0xff) as u8,
            ((value >> 8) & 0xff) as u8,
            (value & 0xff) as u8,
        ]
    };
    let ca = parse(a);
    let cb = parse(b);
    let mix = |i: usize| -> u8 { (ca[i] as f64 + (cb[i] as f64 - ca[i] as f64) * t).round() as u8 };
    format!("#{:02x}{:02x}{:02x}", mix(0), mix(1), mix(2))
}

pub fn sample_palette(name: &str, count: usize, reverse: bool) -> Vec<String> {
    if count == 0 {
        return Vec::new();
    }
    let stops = palette_stops(name);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let pos = if count == 1 {
            0.0
        } else {
            i as f64 / (count - 1) as f64
        };
        let mut color = stops
            .last()
            .map(|(_, c)| c.clone())
            .unwrap_or_else(|| "#000000".to_string());
        for pair in stops.windows(2) {
            if pos >= pair[0].0 && pos <= pair[1].0 {
                let span = pair[1].0 - pair[0].0;
                let t = if span.abs() < f64::EPSILON {
                    0.0
                } else {
                    (pos - pair[0].0) / span
                };
                color = interpolate_hex(&pair[0].1, &pair[1].1, t);
                break;
            }
        }
        out.push(color);
    }
    if reverse {
        out.reverse();
    }
    out
}

pub fn build_bands(
    levels: &[f64],
    zmin: f64,
    zmax: f64,
    palette: &str,
    reverse: bool,
) -> Vec<ColorBand> {
    if !zmin.is_finite() || !zmax.is_finite() || zmax <= zmin {
        return Vec::new();
    }
    let mut boundaries = vec![zmin, zmax];
    for &level in levels {
        if level.is_finite() && level > zmin && level < zmax {
            boundaries.push(level);
        }
    }
    boundaries.sort_by(|a, b| a.total_cmp(b));
    boundaries.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);

    let intervals: Vec<(f64, f64)> = boundaries
        .windows(2)
        .filter(|pair| pair[1] - pair[0] > 1e-12)
        .map(|pair| (pair[0], pair[1]))
        .collect();
    let colors = sample_palette(palette, intervals.len(), reverse);
    intervals
        .into_iter()
        .enumerate()
        .map(|(i, (lo, hi))| ColorBand {
            lo,
            hi,
            color: colors[i].clone(),
        })
        .collect()
}

/// 相邻 band 边界之间生成硬边 colorscale；零宽区间已在上游排除。
pub fn build_colorscale(style: &IsolineStyle, zmin: f64, zmax: f64) -> Vec<(f64, String)> {
    let bands = if !style.bands.is_empty() {
        style.bands.clone()
    } else {
        build_bands(&style.levels, zmin, zmax, "viridis", false)
    };
    if bands.is_empty() {
        return vec![(0.0, "#440154".to_string()), (1.0, "#fde725".to_string())];
    }
    let span = zmax - zmin;
    if span <= 0.0 || !span.is_finite() {
        return vec![(0.0, bands[0].color.clone()), (1.0, bands[0].color.clone())];
    }
    let position = |v: f64| ((v - zmin) / span).clamp(0.0, 1.0);
    let epsilon = 1e-6;
    let mut stops = vec![(0.0_f64, bands[0].color.clone())];
    for pair in bands.windows(2) {
        let t = position(pair[0].hi);
        let low = (t - epsilon).max(0.0);
        let high = (t + epsilon).min(1.0);
        stops.push((low, pair[0].color.clone()));
        stops.push((high, pair[1].color.clone()));
    }
    stops.push((1.0, bands.last().unwrap().color.clone()));
    stops
}

fn user_colormap_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".umap").join("colormaps.json")
}

pub fn list_user_colormaps() -> AppResult<BTreeMap<String, Vec<(f64, String)>>> {
    let path = user_colormap_path();
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let text = fs::read_to_string(path)?;
    if text.trim().is_empty() {
        return Ok(BTreeMap::new());
    }
    let value: BTreeMap<String, Vec<(f64, String)>> =
        serde_json::from_str(&text).map_err(|e| AppError::new(format!("用户色表格式错误: {e}")))?;
    Ok(value)
}

pub fn save_user_colormap(name: &str, stops: Vec<(f64, String)>) -> AppResult<()> {
    if name.trim().is_empty() {
        return Err(AppError::new("色表名称不能为空"));
    }
    if stops.len() < 2 {
        return Err(AppError::new("色表至少需要两个颜色点"));
    }
    let mut maps = list_user_colormaps()?;
    maps.insert(name.trim().to_string(), stops);
    let path = user_colormap_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("json.tmp");
    fs::write(
        &temp,
        serde_json::to_string_pretty(&maps).unwrap_or_default(),
    )?;
    fs::rename(temp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_hard_edge_colorscale() {
        let style = IsolineStyle {
            levels: vec![100.0, 110.0, 120.0],
            bands: (0..4)
                .map(|i| ColorBand {
                    lo: 90.0 + i as f64 * 10.0,
                    hi: 100.0 + i as f64 * 10.0,
                    color: format!("#{i:06x}"),
                })
                .collect(),
            ..Default::default()
        };
        let stops = build_colorscale(&style, 90.0, 130.0);
        assert_eq!(stops.len(), 8);
        assert_eq!(stops[0].1, "#000000");
        assert_eq!(stops[1].1, "#000000");
        assert_eq!(stops[2].1, "#000001");
    }

    #[test]
    fn sample_palette_returns_requested_count() {
        assert_eq!(sample_palette("viridis", 5, false).len(), 5);
        let forward = sample_palette("turbo", 4, false);
        let reverse = sample_palette("turbo", 4, true);
        assert_eq!(forward[0], reverse[3]);
    }
}
