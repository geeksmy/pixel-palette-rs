// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 使用习惯记录（对应 Qt 版 `core/usagemanager.cpp`）。
//!
//! 首页的「收藏」与「最近使用」都读这里。最多 12 个收藏、8 个最近使用。

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

const MAX_RECENT: usize = 8;
const MAX_FAVORITES: usize = 12;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub favorites: Vec<i32>,
    pub recent_used: Vec<i32>,
}

fn file_path() -> PathBuf {
    super::paths::data_dir().join("usage.json")
}

fn store() -> &'static Mutex<Usage> {
    static U: Mutex<Usage> = Mutex::new(Usage {
        favorites: Vec::new(),
        recent_used: Vec::new(),
    });
    &U
}

fn lock() -> std::sync::MutexGuard<'static, Usage> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

fn persist() {
    let data = lock().clone();
    let path = file_path();
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(text) = serde_json::to_string_pretty(&data) {
        let _ = std::fs::write(path, text);
    }
}

pub fn init() {
    let loaded: Usage = std::fs::read_to_string(file_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    *lock() = loaded;
}

pub fn favorites() -> Vec<i32> {
    lock().favorites.clone()
}

pub fn is_favorite(tab: i32) -> bool {
    lock().favorites.contains(&tab)
}

pub fn add_favorite(tab: i32) {
    if tab < 0 {
        return;
    }
    let mut u = lock();
    if u.favorites.contains(&tab) {
        return;
    }
    u.favorites.push(tab);
    while u.favorites.len() > MAX_FAVORITES {
        u.favorites.remove(0);
    }
    drop(u);
    persist();
}

pub fn remove_favorite(tab: i32) {
    let mut u = lock();
    u.favorites.retain(|&x| x != tab);
    drop(u);
    persist();
}

pub fn toggle_favorite(tab: i32) -> bool {
    if is_favorite(tab) {
        remove_favorite(tab);
        false
    } else {
        add_favorite(tab);
        true
    }
}

pub fn clear_favorites() {
    lock().favorites.clear();
    persist();
}

pub fn recent_used() -> Vec<i32> {
    lock().recent_used.clone()
}

/// 记录一次使用：置顶并截断到 8 条。首页（0）不计入。
pub fn record_usage(tab: i32) {
    if tab <= 0 {
        return;
    }
    let mut u = lock();
    u.recent_used.retain(|&x| x != tab);
    u.recent_used.insert(0, tab);
    u.recent_used.truncate(MAX_RECENT);
    drop(u);
    persist();
}

pub fn clear_recent() {
    lock().recent_used.clear();
    persist();
}

pub fn data_file_path() -> String {
    file_path().to_string_lossy().to_string()
}
