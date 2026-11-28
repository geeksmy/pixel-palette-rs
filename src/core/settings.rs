// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 应用设置。
//!
//! 对应 Qt 版 `core/appsettings.cpp` 的键与默认值，改成 JSON 落盘：
//! `ui/theme` → `theme`、`ui/fontSize` → `font_size`、`startup/*`、`perf/*`、`export/default_dir`。

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

fn default_theme() -> String {
    "light".into()
}
fn default_font_size() -> String {
    "medium".into()
}
fn default_true() -> bool {
    true
}
fn default_cold_threshold() -> u64 {
    300
}
fn default_max_cold() -> usize {
    5
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub font_size: String,
    pub show_home: bool,
    pub last_tab_index: usize,
    pub cold_tab_threshold_sec: u64,
    pub max_cold_tabs: usize,
    pub export_dir: String,
    /// 侧边栏折叠状态（重写版新增，提升小屏可用性）
    pub sidebar_collapsed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: default_theme(),
            font_size: default_font_size(),
            show_home: default_true(),
            last_tab_index: 0,
            cold_tab_threshold_sec: default_cold_threshold(),
            max_cold_tabs: default_max_cold(),
            export_dir: String::new(),
            sidebar_collapsed: false,
        }
    }
}

impl Settings {
    /// 字号（pt），与 Qt 版 small/medium/large → 9/11/13 对齐
    pub fn font_pt(&self) -> u32 {
        match self.font_size.as_str() {
            "small" => 9,
            "large" => 13,
            _ => 11,
        }
    }

    pub fn export_dir_path(&self) -> PathBuf {
        if self.export_dir.trim().is_empty() {
            super::paths::default_export_dir()
        } else {
            PathBuf::from(&self.export_dir)
        }
    }
}

fn store() -> &'static Mutex<Settings> {
    static S: OnceLock<Mutex<Settings>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Settings::default()))
}

fn settings_file() -> PathBuf {
    super::paths::data_dir().join("settings.json")
}

pub fn init() {
    let path = settings_file();
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(s) = serde_json::from_str::<Settings>(&text) {
            *store().lock().unwrap() = s;
            return;
        }
    }
    save();
}

pub fn get() -> Settings {
    store().lock().unwrap().clone()
}

pub fn save() {
    let s = get();
    let path = settings_file();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(&s) {
        let _ = std::fs::write(path, text);
    }
}

pub fn update(patch: Settings) -> Settings {
    {
        let mut s = store().lock().unwrap();
        *s = patch;
    }
    save();
    get()
}

pub fn set_theme(theme: &str) -> Settings {
    let mut s = get();
    s.theme = theme.to_string();
    update(s)
}

pub fn set_last_tab(index: usize) -> Settings {
    let mut s = get();
    s.last_tab_index = index;
    update(s)
}

pub fn reset() -> Settings {
    let s = Settings::default();
    update(s)
}
