use crate::core::error::{AppError, AppResult};
use crate::core::model::{Extent, WotMark, XyzDataset, XyzMatrix, XyzPoint};
use encoding_rs::GB18030;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Sep {
    #[default]
    Auto,
    Semicolon,
    Tab,
    Comma,
    Whitespace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Dec {
    #[default]
    Auto,
    Dot,
    Comma,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    pub separator: Sep,
    pub decimal: Dec,
    pub header_rows: usize,
    pub col_x: usize,
    pub col_y: usize,
    pub col_z: usize,
    pub col_wot: Option<usize>,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            separator: Sep::Auto,
            decimal: Dec::Auto,
            header_rows: 2,
            col_x: 0,
            col_y: 1,
            col_z: 2,
            col_wot: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Field<'a> {
    text: &'a str,
    quoted: bool,
}

fn unquote(raw: &str) -> Field<'_> {
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        Field {
            text: &trimmed[1..trimmed.len() - 1],
            quoted: true,
        }
    } else {
        Field {
            text: trimmed,
            quoted: false,
        }
    }
}

fn split_line(line: &str, sep: Sep) -> Vec<Field<'_>> {
    match sep {
        Sep::Auto => unreachable!("caller resolves Auto"),
        Sep::Whitespace => line.split_whitespace().map(unquote).collect(),
        Sep::Semicolon => line.split(';').map(unquote).collect(),
        Sep::Tab => line.split('\t').map(unquote).collect(),
        Sep::Comma => line.split(',').map(unquote).collect(),
    }
}

fn detect_separator(lines: &[&str]) -> Sep {
    let head = &lines[..lines.len().min(256)];
    let tail = &head[head.len().saturating_sub(4)..];
    let mut semicolon = 0usize;
    let mut tab = 0usize;
    let mut comma = 0usize;
    for line in tail {
        semicolon += line.chars().filter(|c| *c == ';').count();
        tab += line.chars().filter(|c| *c == '\t').count();
        comma += line.chars().filter(|c| *c == ',').count();
    }
    let best = semicolon.max(tab).max(comma);
    if best == 0 {
        Sep::Whitespace
    } else if semicolon == best {
        Sep::Semicolon
    } else if tab == best {
        Sep::Tab
    } else {
        Sep::Comma
    }
}

fn detect_decimal(lines: &[&str], sep: Sep) -> Dec {
    if sep == Sep::Comma {
        return Dec::Dot;
    }
    let mut dots = 0usize;
    let mut commas = 0usize;
    for line in lines.iter().take(256) {
        for raw in line.split(|c: char| c == ';' || c == '\t' || c.is_whitespace()) {
            let field = unquote(raw);
            if field.text.is_empty() {
                continue;
            }
            dots += field.text.chars().filter(|c| *c == '.').count();
            commas += field.text.chars().filter(|c| *c == ',').count();
        }
    }
    if commas > dots { Dec::Comma } else { Dec::Dot }
}

fn is_missing(field: Field<'_>) -> bool {
    let text = field.text.trim();
    if text.is_empty() || field.quoted {
        return true;
    }
    if text.contains('*') || text.contains('-') || text.contains('#') {
        return true;
    }
    let lower = text.to_ascii_lowercase();
    lower == "nan" || lower == "no value" || lower.starts_with("missing*") || lower == "missing"
}

fn parse_number(field: Field<'_>, decimal: Dec) -> Option<f64> {
    if is_missing(field) {
        return None;
    }
    let text = match decimal {
        Dec::Comma => field.text.replace(',', "."),
        Dec::Dot | Dec::Auto => field.text.to_string(),
    };
    let cleaned = text
        .trim()
        .trim_end_matches('%')
        .trim_end_matches('％')
        .trim();
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse_wot(field: Field<'_>) -> Option<WotMark> {
    if is_missing(field) {
        return None;
    }
    match field.text.trim() {
        "A" => Some(WotMark::Start),
        "V" => Some(WotMark::Via),
        "E" => Some(WotMark::End),
        "a" => Some(WotMark::StartQuiet),
        "v" => Some(WotMark::ViaQuiet),
        "e" => Some(WotMark::EndQuiet),
        _ => None,
    }
}

fn sanitize_name(raw: &str) -> String {
    raw.trim().replace(' ', "_")
}

fn build_names(
    lines: &[&str],
    first_data: usize,
    header_rows: usize,
    sep: Sep,
    cols: [usize; 4],
) -> ([String; 4], [String; 4]) {
    let mut names = [
        "Col0".to_string(),
        "Col1".to_string(),
        "Col2".to_string(),
        "Col3".to_string(),
    ];
    let mut units = [String::new(), String::new(), String::new(), String::new()];
    if first_data == 0 {
        return (names, units);
    }
    // 默认按“列名 + 单位”两行计算；若文件只有一行列名，则回退到首数据行的前一行。
    let header_idx = if first_data >= header_rows {
        first_data - header_rows
    } else {
        first_data.saturating_sub(1)
    };
    if header_idx >= lines.len() {
        return (names, units);
    }
    let fields = split_line(lines[header_idx], sep);
    if fields.is_empty() {
        return (names, units);
    }
    let unique: HashSet<&str> = fields.iter().map(|f| f.text).collect();
    let unique_rate = unique.len() as f64 / fields.len() as f64;
    if unique_rate < 0.8 {
        return (names, units);
    }
    let mut used = HashSet::new();
    for (i, col) in cols.iter().enumerate() {
        if let Some(field) = fields.get(*col) {
            let base = sanitize_name(field.text);
            if base.is_empty() {
                continue;
            }
            let mut name = base.clone();
            let mut suffix = 1;
            while used.contains(&name) {
                name = format!("{base}_{suffix}");
                suffix += 1;
            }
            used.insert(name.clone());
            names[i] = name;
        }
    }
    let unit_idx = header_idx + 1;
    if unit_idx < first_data && unit_idx < lines.len() {
        let unit_fields = split_line(lines[unit_idx], sep);
        for (i, col) in cols.iter().enumerate() {
            if let Some(field) = unit_fields.get(*col) {
                units[i] = sanitize_name(field.text);
            }
        }
    }
    (names, units)
}

fn dataset_id(source_name: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    source_name.hash(&mut hasher);
    format!("ds_{:x}", hasher.finish())
}

fn decode_text(bytes: &[u8]) -> AppResult<String> {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Ok(text.to_string());
    }
    let (text, _, had_errors) = GB18030.decode(bytes);
    if had_errors {
        return Err(AppError::new(
            "文件编码无法识别：请使用 UTF-8 或 GBK / GB18030 编码的文本文件",
        ));
    }
    Ok(text.into_owned())
}

const MAX_TEXT_FILE_BYTES: u64 = 512 * 1024 * 1024;

pub fn read_text(path: &Path) -> AppResult<String> {
    let meta = fs::metadata(path)?;
    if meta.len() > MAX_TEXT_FILE_BYTES {
        return Err(AppError::new(
            "文件超过 512 MB，请截取需要的数据段后再导入",
        ));
    }
    let bytes = fs::read(path)?;
    decode_text(&bytes)
}

pub fn preview_file(path: &Path, limit: usize) -> AppResult<Vec<String>> {
    let content = read_text(path)?;
    Ok(content.lines().take(limit).map(str::to_string).collect())
}

pub fn import_map(path: &Path, opts: ImportOptions) -> AppResult<XyzDataset> {
    let content = read_text(path)?;
    let lines: Vec<&str> = content.lines().collect();
    if lines.is_empty() {
        return Err(AppError::new("数据文件为空"));
    }
    if lines.len() < 3 {
        return Err(AppError::new("3D 数据至少需要 5 行"));
    }

    let sep = match opts.separator {
        Sep::Auto => detect_separator(&lines),
        other => other,
    };
    let decimal = match opts.decimal {
        Dec::Auto => detect_decimal(&lines, sep),
        other if sep == Sep::Comma && other == Dec::Comma => Dec::Dot,
        other => other,
    };
    let max_col = opts.col_x.max(opts.col_y).max(opts.col_z);

    let mut first_data = None;
    for (idx, line) in lines.iter().take(256).enumerate() {
        let fields = split_line(line, sep);
        if fields.len() <= max_col {
            continue;
        }
        if fields
            .first()
            .is_some_and(|f| f.text.trim_start().starts_with('#'))
        {
            continue;
        }
        if parse_number(fields[opts.col_x], decimal).is_some()
            && parse_number(fields[opts.col_y], decimal).is_some()
            && parse_number(fields[opts.col_z], decimal).is_some()
        {
            first_data = Some(idx);
            break;
        }
    }
    let first_data = first_data.ok_or_else(|| AppError::new("前 256 行内未找到首个数据行"))?;

    let cols = [
        opts.col_x,
        opts.col_y,
        opts.col_z,
        opts.col_wot.unwrap_or(0),
    ];
    let (names, units) = build_names(&lines, first_data, opts.header_rows, sep, cols);

    let mut points = Vec::new();
    for (idx, line) in lines.iter().enumerate().skip(first_data) {
        let fields = split_line(line, sep);
        if fields.len() <= max_col {
            continue;
        }
        if fields
            .first()
            .is_some_and(|f| f.text.trim_start().starts_with('#'))
        {
            continue;
        }
        let (Some(x), Some(y), Some(z)) = (
            parse_number(fields[opts.col_x], decimal),
            parse_number(fields[opts.col_y], decimal),
            parse_number(fields[opts.col_z], decimal),
        ) else {
            continue;
        };
        let wot_col = opts
            .col_wot
            .unwrap_or_else(|| fields.len().saturating_sub(1));
        let wot_mark = fields.get(wot_col).and_then(|f| parse_wot(*f));
        points.push(XyzPoint {
            x,
            y,
            z,
            wot_mark,
            label: Some((idx + 1).to_string()),
        });
    }

    if points.is_empty() {
        return Err(AppError::new("未解析到有效数据点"));
    }

    let source_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "dataset".to_string());
    let extent = Extent::from_points(&points);

    Ok(XyzDataset {
        id: dataset_id(&source_name),
        source_name,
        points,
        x_name: names[0].clone(),
        x_unit: units[0].clone(),
        y_name: names[1].clone(),
        y_unit: units[1].clone(),
        z_name: names[2].clone(),
        z_unit: units[2].clone(),
        extent,
        matrix: None,
    })
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixImportOptions {
    #[serde(default)]
    pub separator: Sep,
    #[serde(default)]
    pub decimal: Dec,
    #[serde(default)]
    pub x_name: String,
    #[serde(default)]
    pub x_unit: String,
    #[serde(default)]
    pub y_name: String,
    #[serde(default)]
    pub y_unit: String,
    #[serde(default)]
    pub z_name: String,
    #[serde(default)]
    pub z_unit: String,
}

impl Default for MatrixImportOptions {
    fn default() -> Self {
        Self {
            separator: Sep::Auto,
            decimal: Dec::Auto,
            x_name: String::new(),
            x_unit: String::new(),
            y_name: String::new(),
            y_unit: String::new(),
            z_name: String::new(),
            z_unit: String::new(),
        }
    }
}

fn parse_matrix_number(field: Field<'_>, decimal: Dec) -> Option<f64> {
    let text = field.text.trim();
    if text.is_empty() || field.quoted {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if lower == "nan"
        || lower == "missing"
        || lower == "no value"
        || text.contains('*')
        || text.starts_with('#')
    {
        return None;
    }
    let parsed = match decimal {
        Dec::Comma => text.replace(',', "."),
        Dec::Dot | Dec::Auto => text.to_string(),
    };
    let cleaned = parsed
        .trim()
        .trim_end_matches('%')
        .trim_end_matches('％')
        .trim();
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn clean_label(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// 导入矩阵表格：首行为 X 坐标（可带左上角标签或空白），首列为 Y 坐标，内部单元格为 Z。
/// 支持首行直接从第一个字段开始写 X 坐标的纯表格。
pub fn import_matrix(path: &Path, opts: &MatrixImportOptions) -> AppResult<XyzDataset> {
    let content = read_text(path)?;
    let lines: Vec<&str> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    if lines.len() < 3 {
        return Err(AppError::new(
            "矩阵至少需要 1 行 X 坐标和 2 行 Y/Z 数据",
        ));
    }
    let sep = match opts.separator {
        Sep::Auto => detect_separator(&lines),
        other => other,
    };
    let decimal = match opts.decimal {
        Dec::Auto => detect_decimal(&lines, sep),
        other if sep == Sep::Comma && other == Dec::Comma => Dec::Dot,
        other => other,
    };

    let mut header_fields = split_line(lines[0], sep);
    while header_fields
        .last()
        .is_some_and(|field| field.text.trim().is_empty())
    {
        header_fields.pop();
    }
    if header_fields.len() < 3 {
        return Err(AppError::new(
            "矩阵首行至少需要 2 个 X 坐标（可带左上角标签）",
        ));
    }
    let corner_numeric = parse_matrix_number(header_fields[0], decimal).is_some();
    let x_fields = if corner_numeric {
        &header_fields[..]
    } else {
        &header_fields[1..]
    };
    let xs_raw: Vec<f64> = x_fields
        .iter()
        .map(|field| {
            parse_matrix_number(*field, decimal)
                .ok_or_else(|| AppError::new("矩阵首行包含无法解析的 X 坐标"))
        })
        .collect::<AppResult<Vec<_>>>()?;
    if xs_raw.len() < 2 {
        return Err(AppError::new("矩阵至少需要 2 列 X 坐标"));
    }
    let m = xs_raw.len();

    let mut raw_rows: Vec<(f64, Vec<f64>)> = Vec::new();
    for (line_idx, line) in lines.iter().enumerate().skip(1) {
        let fields = split_line(*line, sep);
        if fields.len() < m + 1 {
            return Err(AppError::new(format!(
                "矩阵第 {} 行只有 {} 列，需要 Y 坐标加 {} 个 Z 值",
                line_idx + 1,
                fields.len(),
                m
            )));
        }
        let y = parse_matrix_number(fields[0], decimal).ok_or_else(|| {
            AppError::new(format!("矩阵第 {} 行 Y 坐标无法解析", line_idx + 1))
        })?;
        let z: Vec<f64> = (0..m)
            .map(|j| parse_matrix_number(fields[j + 1], decimal).unwrap_or(f64::NAN))
            .collect();
        raw_rows.push((y, z));
    }
    if raw_rows.len() < 2 {
        return Err(AppError::new("矩阵至少需要 2 行 Y 坐标"));
    }

    let mut x_order: Vec<usize> = (0..m).collect();
    x_order.sort_by(|a, b| xs_raw[*a].total_cmp(&xs_raw[*b]));
    for pair in x_order.windows(2) {
        if (xs_raw[pair[0]] - xs_raw[pair[1]]).abs() < 1e-12 {
            return Err(AppError::new("矩阵 X 坐标存在重复值"));
        }
    }
    let xs: Vec<f64> = x_order.iter().map(|&i| xs_raw[i]).collect();

    raw_rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for pair in raw_rows.windows(2) {
        if (pair[0].0 - pair[1].0).abs() < 1e-12 {
            return Err(AppError::new("矩阵 Y 坐标存在重复值"));
        }
    }
    let ys: Vec<f64> = raw_rows.iter().map(|(y, _)| *y).collect();
    let mut z_flat = Vec::with_capacity(xs.len() * ys.len());
    for (_, row) in &raw_rows {
        for &col in &x_order {
            z_flat.push(row[col]);
        }
    }

    let matrix = XyzMatrix {
        x: xs.clone(),
        y: ys.clone(),
        z: z_flat.clone(),
        nx: xs.len(),
        ny: ys.len(),
    };
    let mut points = Vec::new();
    for (row, &y) in ys.iter().enumerate() {
        for (col, &x) in xs.iter().enumerate() {
            let z = z_flat[row * xs.len() + col];
            if z.is_finite() {
                points.push(XyzPoint {
                    x,
                    y,
                    z,
                    wot_mark: None,
                    label: Some(format!("R{}C{}", row + 1, col + 1)),
                });
            }
        }
    }
    if points.is_empty() {
        return Err(AppError::new("矩阵中没有任何有效 Z 数值"));
    }

    let source_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "matrix".to_string());
    let extent = Extent::from_points(&points);
    Ok(XyzDataset {
        id: dataset_id(&source_name),
        source_name,
        points,
        x_name: clean_label(&opts.x_name, "X"),
        x_unit: opts.x_unit.trim().to_string(),
        y_name: clean_label(&opts.y_name, "Y"),
        y_unit: opts.y_unit.trim().to_string(),
        z_name: clean_label(&opts.z_name, "Z"),
        z_unit: opts.z_unit.trim().to_string(),
        extent,
        matrix: Some(matrix),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn imports_map2_with_headers_and_wot_marks() {
        let dataset = import_map(&fixture("map2.asc"), ImportOptions::default()).unwrap();
        assert!(dataset.points.len() > 100);
        assert_eq!(dataset.x_name, "N");
        assert_eq!(dataset.y_name, "PME");
        assert_eq!(dataset.z_name, "BEFF");
        assert_eq!(dataset.x_unit, "rpm");
        assert_eq!(dataset.y_unit, "bar");
        let marks: Vec<_> = dataset.points.iter().filter_map(|p| p.wot_mark).collect();
        assert_eq!(marks.len(), 3);
        assert_eq!(marks[0], WotMark::Start);
        assert_eq!(marks[2], WotMark::End);
        let wot: Vec<_> = dataset
            .points
            .iter()
            .filter(|p| p.wot_mark.is_some())
            .collect();
        assert!(wot[0].x < wot[2].x);
        assert!(dataset.extent.zmax > dataset.extent.zmin);
    }

    #[test]
    fn imports_real_engine_csv() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("发动机万有特性.csv");
        let dataset = import_map(&path, ImportOptions::default()).unwrap();
        assert_eq!(dataset.points.len(), 128);
        assert_eq!(dataset.x_name, "转速rpm");
        assert_eq!(dataset.y_name, "扭矩N.m");
        assert_eq!(dataset.z_name, "油耗g/kwh");
        assert!((dataset.extent.xmin - 1200.0).abs() < 1e-9);
        assert!((dataset.extent.xmax - 6000.0).abs() < 1e-9);
        assert!(dataset.extent.ymax > 127.0);
        assert!(dataset.extent.zmin > 200.0);
    }

    #[test]
    fn drops_bad_points_from_missing_fixture() {
        let dataset = import_map(&fixture("map_missing.asc"), ImportOptions::default()).unwrap();
        assert_eq!(dataset.points.len(), 4);
        assert!(dataset.points.iter().all(|p| p.z.is_finite()));
        assert_eq!(dataset.points[2].wot_mark, Some(WotMark::Start));
        assert_eq!(dataset.points[3].wot_mark, Some(WotMark::End));
    }

    #[test]
    fn detects_semicolon_separator() {
        let lines = ["a;b;c", "1;2;3", "4;5;6", "7;8;9"];
        assert_eq!(detect_separator(&lines), Sep::Semicolon);
        assert_eq!(detect_decimal(&lines, Sep::Semicolon), Dec::Dot);
    }

    #[test]
    fn quoted_numbers_are_missing() {
        let field = unquote("\"12.5\"");
        assert!(is_missing(field));
        assert_eq!(parse_number(field, Dec::Dot), None);
    }

    #[test]
    fn decodes_gbk_and_parses_percent_efficiency_csv() {
        let field = unquote("52.23%");
        assert_eq!(parse_number(field, Dec::Dot), Some(52.23));
        assert_eq!(parse_number(unquote("88.5％"), Dec::Dot), Some(88.5));

        let path = fixture("DHT21 系统效率map 20220426.csv");
        let head = preview_file(&path, 2).unwrap();
        assert_eq!(head[0], "n,扭矩,系统效率");
        let dataset = import_map(&path, ImportOptions::default()).unwrap();
        assert_eq!(dataset.points.len(), 262);
        assert_eq!(dataset.x_name, "n");
        assert_eq!(dataset.y_name, "扭矩");
        assert_eq!(dataset.z_name, "系统效率");
        assert_eq!(dataset.points[0].x, 500.0);
        assert!((dataset.points[0].y - 210.48).abs() < 1e-9);
        assert!((dataset.points[0].z - 52.23).abs() < 1e-9);
        assert!((dataset.points[1].z - 53.06).abs() < 1e-9);
        assert!((dataset.extent.zmax - 95.64).abs() < 1e-9);
    }

    #[test]
    fn imports_matrix_table_without_interpolation() {
        let opts = MatrixImportOptions {
            x_name: "转速".into(),
            x_unit: "rpm".into(),
            y_name: "扭矩".into(),
            y_unit: "N·m".into(),
            z_name: "效率".into(),
            z_unit: "%".into(),
            ..Default::default()
        };
        let ds = import_matrix(&fixture("motor_efficiency_matrix.csv"), &opts).unwrap();
        let matrix = ds.matrix.as_ref().expect("matrix payload");
        assert_eq!((matrix.nx, matrix.ny), (11, 11));
        assert_eq!(matrix.x[0], 1000.0);
        assert_eq!(matrix.x[10], 6000.0);
        assert_eq!(matrix.y[0], 0.0);
        assert_eq!(matrix.y[10], 200.0);
        assert_eq!(ds.points.len(), 121);
        assert_eq!(ds.x_name, "转速");
        assert_eq!(ds.x_unit, "rpm");
        assert_eq!(ds.z_name, "效率");
        assert_eq!(ds.z_unit, "%");
        assert!(matrix.z.iter().all(|v| v.is_finite()));
        assert!(ds.extent.zmax > 80.0 && ds.extent.zmin < 60.0);
    }

    #[test]
    fn matrix_parser_accepts_pure_numeric_header_and_missing_cells() {
        let tmp = std::env::temp_dir().join("unique_plotter_matrix_test.csv");
        fs::write(&tmp, "10,20,30\n1,1.5,*,2.5\n3,3.5,4.0,\n").unwrap();
        let ds = import_matrix(&tmp, &MatrixImportOptions::default()).unwrap();
        let matrix = ds.matrix.unwrap();
        assert_eq!((matrix.nx, matrix.ny), (3, 2));
        assert!(matrix.z[1].is_nan());
        assert!(matrix.z[5].is_nan());
        assert_eq!(ds.points.len(), 4);
        let _ = fs::remove_file(tmp);
    }

    #[test]
    fn read_text_loads_beyond_twenty_thousand_lines() {
        let path = std::env::temp_dir().join(format!(
            "unique_plotter_long_curve_{}.csv",
            std::process::id()
        ));
        let mut content = String::from("x,y,z\n");
        for i in 0..25_000 {
            content.push_str(&format!("{},{}\n", 1000 + i, 30 + (i % 50)));
        }
        fs::write(&path, content).unwrap();
        let text = read_text(&path).unwrap();
        assert_eq!(text.lines().count(), 25_001);
        let _ = fs::remove_file(&path);
    }
}
