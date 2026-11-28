// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 导出水印设置（对应 Qt 版 `core/watermarksettings.cpp`）。
//!
//! 导出中心 / 打卡海报都会读这里的配置在图片上叠加水印。

use std::sync::Mutex;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatermarkMode {
    Off,
    Text,
    Image,
}

impl Default for WatermarkMode {
    fn default() -> Self {
        WatermarkMode::Off
    }
}

impl WatermarkMode {
    pub fn as_i32(&self) -> i32 {
        match self {
            WatermarkMode::Off => 0,
            WatermarkMode::Text => 1,
            WatermarkMode::Image => 2,
        }
    }
    pub fn from_i32(v: i32) -> WatermarkMode {
        match v {
            1 => WatermarkMode::Text,
            2 => WatermarkMode::Image,
            _ => WatermarkMode::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatermarkPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
    Tile,
}

impl Default for WatermarkPosition {
    fn default() -> Self {
        WatermarkPosition::BottomRight
    }
}

impl WatermarkPosition {
    pub fn as_i32(&self) -> i32 {
        match self {
            WatermarkPosition::TopLeft => 0,
            WatermarkPosition::TopRight => 1,
            WatermarkPosition::BottomLeft => 2,
            WatermarkPosition::BottomRight => 3,
            WatermarkPosition::Center => 4,
            WatermarkPosition::Tile => 5,
        }
    }
    pub fn from_i32(v: i32) -> WatermarkPosition {
        match v {
            0 => WatermarkPosition::TopLeft,
            1 => WatermarkPosition::TopRight,
            2 => WatermarkPosition::BottomLeft,
            4 => WatermarkPosition::Center,
            5 => WatermarkPosition::Tile,
            _ => WatermarkPosition::BottomRight,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            WatermarkPosition::TopLeft => "左上",
            WatermarkPosition::TopRight => "右上",
            WatermarkPosition::BottomLeft => "左下",
            WatermarkPosition::BottomRight => "右下",
            WatermarkPosition::Center => "居中",
            WatermarkPosition::Tile => "平铺",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Watermark {
    pub mode: WatermarkMode,
    pub text: String,
    pub font_family: String,
    pub font_size: i32,
    pub text_color: String,
    pub image_path: String,
    /// 0–100
    pub opacity: i32,
    pub position: WatermarkPosition,
    pub margin: i32,
    /// 0.0–1.0
    pub scale: f64,
    /// 角度
    pub rotation: i32,
}

impl Default for Watermark {
    fn default() -> Self {
        Watermark {
            mode: WatermarkMode::Off,
            text: "by PixelPalette".into(),
            font_family: "Microsoft YaHei".into(),
            font_size: 16,
            text_color: "#FFFFFF".into(),
            image_path: String::new(),
            opacity: 60,
            position: WatermarkPosition::BottomRight,
            margin: 16,
            scale: 0.2,
            rotation: -30,
        }
    }
}

fn store() -> &'static Mutex<Watermark> {
    static W: Mutex<Watermark> = Mutex::new(Watermark {
        mode: WatermarkMode::Off,
        text: String::new(),
        font_family: String::new(),
        font_size: 16,
        text_color: String::new(),
        image_path: String::new(),
        opacity: 60,
        position: WatermarkPosition::BottomRight,
        margin: 16,
        scale: 0.2,
        rotation: -30,
    });
    &W
}

fn lock() -> std::sync::MutexGuard<'static, Watermark> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

fn file_path() -> std::path::PathBuf {
    super::paths::data_dir().join("watermark.json")
}

pub fn init() {
    let mut w: Watermark = std::fs::read_to_string(file_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if w.text.is_empty() {
        w.text = "by PixelPalette".into();
    }
    if w.font_family.is_empty() {
        w.font_family = "Microsoft YaHei".into();
    }
    if w.text_color.is_empty() {
        w.text_color = "#FFFFFF".into();
    }
    *lock() = w;
}

pub fn get() -> Watermark {
    lock().clone()
}

pub fn set(w: Watermark) {
    *lock() = w;
    persist();
}

fn persist() {
    let w = lock().clone();
    let path = file_path();
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(text) = serde_json::to_string_pretty(&w) {
        let _ = std::fs::write(path, text);
    }
}

pub fn reset_to_defaults() {
    *lock() = Watermark::default();
    persist();
}
