// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 导出历史记录（对应 Qt 版 `core/exportmanager.h`）。
//!
//! 每次任意 Tab 导出文件都在这里留一条记录，`📋 版本记录` / 导出中心
//! 会读它来做「最近导出」列表。

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportRecord {
    /// ISO8601
    pub time: String,
    /// 哪个 Tab 导出的
    pub tool_name: String,
    /// 一句话描述
    pub description: String,
    /// "image" / "report" / "palette" / "chart"
    pub kind: String,
    /// 导出到哪个文件（可选）
    pub file_path: String,
    /// 缩略图（base64 PNG，可选）
    pub thumbnail_base64: String,
    /// 附加数据
    pub data: serde_json::Value,
}

fn file_path() -> PathBuf {
    super::paths::data_dir().join("export_history.json")
}

fn store() -> &'static Mutex<Vec<ExportRecord>> {
    static H: Mutex<Vec<ExportRecord>> = Mutex::new(Vec::new());
    &H
}

fn lock() -> std::sync::MutexGuard<'static, Vec<ExportRecord>> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

pub fn init() {
    let loaded: Vec<ExportRecord> = std::fs::read_to_string(file_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    *lock() = loaded;
}

fn persist() {
    let list = lock().clone();
    if let Some(parent) = file_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(&list) {
        let _ = std::fs::write(file_path(), text);
    }
}

/// 记录一次导出；返回落库后的记录（补全了时间）
pub fn record(mut r: ExportRecord) -> ExportRecord {
    if r.time.is_empty() {
        r.time = chrono::Local::now().to_rfc3339();
    }
    let mut list = lock();
    list.push(r.clone());
    // 只保留最近 300 条，避免 JSON 无限增长
    if list.len() > 300 {
        let drop_n = list.len() - 300;
        list.drain(0..drop_n);
    }
    drop(list);
    persist();
    r
}

pub fn history() -> Vec<ExportRecord> {
    let mut v = lock().clone();
    v.sort_by(|a, b| b.time.cmp(&a.time));
    v
}

pub fn clear() {
    lock().clear();
    persist();
}

pub fn remove_at(index: usize) {
    let mut list = lock();
    if index < list.len() {
        list.remove(index);
    }
    drop(list);
    persist();
}
