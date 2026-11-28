// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 应用目录解析。
//!
//! Qt 版用 `QStandardPaths::AppDataLocation`；Tauri 版在启动时把解析结果注入这里，
//! 让 `core/` 里的其它模块不必依赖 tauri 就能拿到路径。

use std::path::PathBuf;
use std::sync::OnceLock;

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
static PICTURES_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init(data_dir: PathBuf, pictures_dir: PathBuf) {
    let _ = DATA_DIR.set(data_dir);
    let _ = PICTURES_DIR.set(pictures_dir);
}

pub fn data_dir() -> PathBuf {
    DATA_DIR
        .get()
        .cloned()
        .unwrap_or_else(|| std::env::temp_dir().join("PixelPalette"))
}

pub fn pictures_dir() -> PathBuf {
    PICTURES_DIR
        .get()
        .cloned()
        .unwrap_or_else(|| data_dir().join("Pictures"))
}

/// 默认导出目录：<图片>/PixelPalette（与 Qt 版一致）
pub fn default_export_dir() -> PathBuf {
    pictures_dir().join("PixelPalette")
}

pub fn logs_dir() -> PathBuf {
    data_dir().join("logs")
}

pub fn snapshots_dir() -> PathBuf {
    data_dir().join("snapshots")
}

pub fn artworks_dir() -> PathBuf {
    data_dir().join("artworks")
}

pub fn ensure_dir(p: &PathBuf) -> std::io::Result<()> {
    std::fs::create_dir_all(p)
}
