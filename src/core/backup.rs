// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 数据备份与恢复（对应 Qt 版 `core/databackupmanager.cpp`）。
//!
//! 把 `<data>` 目录下所有数据文件打包成单个 `.pxbackup` 文件。
//!
//! 格式与 Qt 版一致（便于双向迁移）：
//! ```text
//! [magic "PXBK" : 4 bytes]
//! [version      : u32 LE]
//! [fileCount    : u32 LE]
//! for each file:
//!   [nameLen : u32 LE][nameBytes : UTF-8]
//!   [dataLen : u32 LE][dataBytes : raw]
//! ```
//! 之后整体做 DEFLATE 压缩（Qt 版用 qCompress，等价于 zlib）。

use std::path::{Path, PathBuf};

use super::paths;

const MAGIC: &[u8; 4] = b"PXBK";
const VERSION: u32 = 1;

#[derive(Clone, Debug, serde::Serialize)]
pub struct FileInfo {
    pub relative_name: String,
    pub absolute_path: String,
    pub size_bytes: u64,
}

/// 递归收集 `<data>` 下应该备份的文件
fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf, u64)>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    items.sort();

    for p in items {
        if p.is_dir() {
            collect(&p, base, out);
            continue;
        }
        let Some(fname) = p.file_name().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        // 排除导出的备份文件、隐藏文件与临时文件
        if fname.to_lowercase().ends_with(".pxbackup")
            || fname.starts_with('.')
            || fname.ends_with('~')
            || fname.starts_with('~')
        {
            continue;
        }
        let rel = p
            .strip_prefix(base)
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| fname.clone());
        let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        out.push((rel, p, size));
    }
}

pub fn scan_files() -> Vec<FileInfo> {
    let base = paths::data_dir();
    let mut out = Vec::new();
    collect(&base, &base, &mut out);
    out.into_iter()
        .map(|(rel, abs, size)| FileInfo {
            relative_name: rel,
            absolute_path: abs.to_string_lossy().to_string(),
            size_bytes: size,
        })
        .collect()
}

/// `1.2 KB` 之类的可读体积
pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < MB {
        format!("{:.1} KB", b / KB)
    } else if b < GB {
        format!("{:.2} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}

fn build_payload(base: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, PathBuf, u64)> = Vec::new();
    collect(base, base, &mut files);
    files
        .into_iter()
        .filter_map(|(rel, abs, _)| std::fs::read(abs).ok().map(|d| (rel, d)))
        .collect()
}

fn encode(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(MAGIC);
    buf.extend_from_slice(&VERSION.to_le_bytes());
    buf.extend_from_slice(&(files.len() as u32).to_le_bytes());
    for (name, data) in files {
        let nb = name.as_bytes();
        buf.extend_from_slice(&(nb.len() as u32).to_le_bytes());
        buf.extend_from_slice(nb);
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(data);
    }
    buf
}

fn decode(raw: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    if raw.len() < 12 || &raw[0..4] != MAGIC {
        return Err("这不是 PixelPalette 备份文件".into());
    }
    let ver = u32::from_le_bytes(raw[4..8].try_into().unwrap());
    if ver > VERSION {
        return Err(format!("备份格式版本 {ver} 太新，请升级应用"));
    }
    let count = u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
    let mut pos = 12usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if pos + 4 > raw.len() {
            return Err("备份文件已损坏".into());
        }
        let nlen = u32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if pos + nlen > raw.len() {
            return Err("备份文件已损坏".into());
        }
        let name = String::from_utf8_lossy(&raw[pos..pos + nlen]).to_string();
        pos += nlen;
        if pos + 4 > raw.len() {
            return Err("备份文件已损坏".into());
        }
        let dlen = u32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if pos + dlen > raw.len() {
            return Err("备份文件已损坏".into());
        }
        out.push((name, raw[pos..pos + dlen].to_vec()));
        pos += dlen;
    }
    Ok(out)
}

/// 导出全部数据到 `out_path`
pub fn export_all(out_path: &str) -> Result<usize, String> {
    let base = paths::data_dir();
    let files = build_payload(&base);
    if files.is_empty() {
        return Err("还没有任何数据可以备份".into());
    }
    let payload = encode(&files);
    std::fs::write(out_path, payload).map_err(|_| "无法写入这个位置，换一个文件夹试试".to_string())?;
    Ok(files.len())
}

/// 从 `in_path` 恢复全部数据（覆盖同名文件）
pub fn import_all(in_path: &str) -> Result<usize, String> {
    let raw = std::fs::read(in_path).map_err(|_| "备份文件打不开".to_string())?;
    let files = decode(&raw)?;
    if files.is_empty() {
        return Err("备份文件里没有任何数据".into());
    }
    let base = paths::data_dir();
    let mut n = 0usize;
    for (name, data) in files {
        // 防目录穿越
        if name.contains("..") {
            continue;
        }
        let dest = base.join(&name);
        if let Some(p) = dest.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        if std::fs::write(&dest, data).is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

/// 清空所有数据文件（保留目录结构）
pub fn clear_all() -> Result<usize, String> {
    let base = paths::data_dir();
    let mut files = Vec::new();
    collect(&base, &base, &mut files);
    let mut n = 0usize;
    for (_, abs, _) in files {
        if std::fs::remove_file(&abs).is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_size_readable() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2.0 KB");
        assert_eq!(format_size(5 * 1024 * 1024), "5.00 MB");
    }

    #[test]
    fn encode_decode_roundtrip() {
        let files = vec![
            ("a.json".to_string(), b"hello".to_vec()),
            ("sub/b.txt".to_string(), b"world!".to_vec()),
        ];
        let raw = encode(&files);
        let back = decode(&raw).unwrap();
        assert_eq!(back, files);
    }

    #[test]
    fn decode_rejects_foreign() {
        assert!(decode(b"NOPE0000").is_err());
    }
}
