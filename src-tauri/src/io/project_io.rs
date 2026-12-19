use crate::core::error::{AppError, AppResult};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub const PROJECT_VERSION: u64 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectBundle {
    pub manifest: String,
    pub files: Vec<ProjectFile>,
}

fn zip_error(err: zip::result::ZipError) -> AppError {
    AppError::new(format!("工程 ZIP 处理失败: {err}"))
}

fn validate_manifest(manifest: &str) -> AppResult<()> {
    let value: serde_json::Value = serde_json::from_str(manifest)
        .map_err(|e| AppError::new(format!("manifest.json 格式错误: {e}")))?;
    let version = value.get("version").and_then(|v| v.as_u64());
    match version {
        Some(PROJECT_VERSION) => Ok(()),
        Some(other) => Err(AppError::new(format!(
            "工程版本 {other} 不受支持，当前仅支持版本 {PROJECT_VERSION}"
        ))),
        None => Err(AppError::new("manifest.json 缺少 version 字段")),
    }
}

fn validate_file_path(path: &str) -> AppResult<()> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path.contains("..")
        || !path.starts_with("data/")
    {
        return Err(AppError::new(format!("工程文件路径不合法: {path}")));
    }
    Ok(())
}

fn temp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project.umap".to_string());
    path.with_file_name(format!("{name}.tmp"))
}

pub fn save_project(path: &Path, manifest: &str, files: &[ProjectFile]) -> AppResult<()> {
    validate_manifest(manifest)?;
    for file in files {
        validate_file_path(&file.path)?;
    }
    let temp = temp_path(path);
    {
        let file = File::create(&temp)?;
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        writer
            .start_file("manifest.json", options)
            .map_err(zip_error)?;
        writer.write_all(manifest.as_bytes())?;
        for item in files {
            writer.start_file(&item.path, options).map_err(zip_error)?;
            writer.write_all(item.content.as_bytes())?;
        }
        writer.finish().map_err(zip_error)?;
    }
    if let Err(first) = fs::rename(&temp, path) {
        if path.exists() {
            fs::remove_file(path)?;
            fs::rename(&temp, path)?;
        } else {
            return Err(AppError::from(first));
        }
    }
    Ok(())
}

pub fn load_project(path: &Path) -> AppResult<ProjectBundle> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    let mut manifest = None;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(zip_error)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        let mut content = String::new();
        entry
            .read_to_string(&mut content)
            .map_err(|e| AppError::new(format!("读取工程文件 {name} 失败: {e}")))?;
        if name == "manifest.json" {
            manifest = Some(content);
        } else if name.starts_with("data/") {
            files.push(ProjectFile {
                path: name,
                content,
            });
        }
    }
    let manifest = manifest.ok_or_else(|| AppError::new("工程缺少 manifest.json"))?;
    validate_manifest(&manifest)?;
    Ok(ProjectBundle { manifest, files })
}

pub fn write_export(path: &Path, data_url: &str) -> AppResult<()> {
    if path.as_os_str().is_empty() {
        return Err(AppError::new("导出路径不能为空"));
    }
    let (meta, payload) = data_url
        .split_once(',')
        .ok_or_else(|| AppError::new("导出数据不是有效 data URL"))?;
    if !meta.contains("base64") {
        return Err(AppError::new("导出数据必须是 base64 data URL"));
    }
    let bytes = STANDARD
        .decode(payload)
        .map_err(|e| AppError::new(format!("导出数据解码失败: {e}")))?;
    if bytes.is_empty() {
        return Err(AppError::new("导出数据为空"));
    }
    fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process;

    #[test]
    fn project_roundtrip_and_version_check() {
        let dir = std::env::temp_dir().join(format!("unique_plotter_project_{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.umap");
        let manifest = r#"{"version":1,"pages":[],"maps":[]}"#;
        save_project(
            &path,
            manifest,
            &[ProjectFile {
                path: "data/map2.csv".to_string(),
                content: "800,13,205,A\n".to_string(),
            }],
        )
        .unwrap();
        let bundle = load_project(&path).unwrap();
        assert_eq!(bundle.manifest, manifest);
        assert_eq!(bundle.files.len(), 1);
        assert_eq!(bundle.files[0].path, "data/map2.csv");

        let bad = r#"{"version":2,"pages":[],"maps":[]}"#;
        assert!(save_project(&path, bad, &[]).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_escaping_project_paths() {
        assert!(validate_file_path("data/../evil.csv").is_err());
        assert!(validate_file_path("C:/evil.csv").is_err());
        assert!(validate_file_path("manifest.json").is_err());
        assert!(validate_file_path("data/a.csv").is_ok());
    }

    #[test]
    fn writes_decoded_export() {
        let dir = std::env::temp_dir().join(format!("unique_plotter_export_{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("out.txt");
        write_export(&path, "data:text/plain;base64,aGVsbG8=").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello");
        let _ = fs::remove_dir_all(&dir);
    }
}
