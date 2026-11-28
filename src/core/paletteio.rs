// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 调色板文件读写：`.gpl`、Aseprite 文本、JSON 快照。
//!
//! 格式逐条对齐 Qt 版 `core/palettefileio.cpp`。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::color::Rgb;

/// 导出 GIMP `.gpl`
pub fn to_gpl(name: &str, colors: &[Rgb]) -> String {
    let mut out = String::from("GIMP Palette\n");
    out.push_str(&format!("Name: {name}\n"));
    out.push_str("Columns: 8\n#\n");
    for (i, c) in colors.iter().enumerate() {
        out.push_str(&format!(
            "{:>3} {:>3} {:>3}\tColor {}\n",
            c.r,
            c.g,
            c.b,
            i + 1
        ));
    }
    out
}

/// Aseprite 调色板导入用的十六进制列表
pub fn to_aseprite_hex_list(colors: &[Rgb]) -> String {
    colors
        .iter()
        .map(|c| c.hex())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Aseprite 用的逐行 RGB
pub fn to_aseprite_rgb_list(colors: &[Rgb]) -> String {
    colors
        .iter()
        .map(|c| format!("{},{},{}", c.r, c.g, c.b))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PaletteSnapshot {
    pub name: String,
    /// ISO8601
    pub created_at: String,
    /// `#RRGGBB` 列表
    pub colors: Vec<String>,
}

pub fn sanitize_file_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .take(40)
        .collect();
    if cleaned.is_empty() {
        "unnamed".into()
    } else {
        cleaned
    }
}

fn snapshot_path(name: &str) -> PathBuf {
    super::paths::snapshots_dir().join(format!("{}.json", sanitize_file_name(name)))
}

pub fn save_snapshot(name: &str, colors: &[Rgb]) -> Result<PathBuf, String> {
    let dir = super::paths::snapshots_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let snap = PaletteSnapshot {
        name: name.to_string(),
        created_at: chrono::Local::now().to_rfc3339(),
        colors: colors.iter().map(|c| c.hex()).collect(),
    };
    let path = snapshot_path(name);
    let text = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn load_snapshot(name: &str) -> Result<PaletteSnapshot, String> {
    let path = snapshot_path(name);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读取失败：{e}"))?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

pub fn list_snapshots() -> Vec<PaletteSnapshot> {
    let dir = super::paths::snapshots_dir();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<PaletteSnapshot> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect();
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}

pub fn delete_snapshot(name: &str) -> Result<(), String> {
    let path = snapshot_path(name);
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

pub fn write_text(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, content).map_err(|e| e.to_string())
}
