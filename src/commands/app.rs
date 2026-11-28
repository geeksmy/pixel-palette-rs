// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 应用级命令：设置、窗口、日志、启动信息。

use serde_json::{json, Value};
use tauri::{Manager, WebviewWindow};

use crate::core::{logger, paths, settings};

/// 首屏需要的一切元信息，一次取回，减少 IPC 往返
#[tauri::command]
pub fn app_info() -> Value {
    let s = settings::get();
    json!({
        "name": "PixelPalette",
        "version": env!("CARGO_PKG_VERSION"),
        "dataDir": paths::data_dir().to_string_lossy(),
        "logFile": logger::log_file_path(),
        "settings": s,
        "fontPt": s.font_pt(),
        "exportDir": s.export_dir_path().to_string_lossy(),
        // 前端据此切换标题栏形态：macOS 用系统红黄绿，其它平台自绘按钮
        "platform": std::env::consts::OS,
    })
}

#[tauri::command]
pub fn get_settings() -> settings::Settings {
    settings::get()
}

#[tauri::command]
pub fn save_settings(patch: settings::Settings) -> settings::Settings {
    settings::update(patch)
}

#[tauri::command]
pub fn set_theme(theme: String) -> settings::Settings {
    settings::set_theme(&theme)
}

#[tauri::command]
pub fn set_last_tab(index: usize) -> settings::Settings {
    settings::set_last_tab(index)
}

#[tauri::command]
pub fn reset_settings() -> settings::Settings {
    settings::reset()
}

/// 无边框窗口的自绘标题栏需要这三个
#[tauri::command]
pub fn window_minimize(window: WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn window_toggle_maximize(window: WebviewWindow) -> Result<bool, String> {
    let max = window.is_maximized().map_err(|e| e.to_string())?;
    if max {
        window.unmaximize().map_err(|e| e.to_string())?;
    } else {
        window.maximize().map_err(|e| e.to_string())?;
    }
    Ok(!max)
}

#[tauri::command]
pub fn window_close(window: WebviewWindow) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn window_is_maximized(window: WebviewWindow) -> bool {
    window.is_maximized().unwrap_or(false)
}

/// 标题栏拖拽区域（Tauri 自带的 data-tauri-drag-region 更好用，这个留作兜底）
#[tauri::command]
pub fn window_start_drag(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn log_tail(lines: usize) -> Vec<String> {
    logger::tail(lines.clamp(1, 2000))
}

#[tauri::command]
pub fn log_write(level: String, category: String, message: String) {
    let l = match level.as_str() {
        "debug" => logger::Level::Debug,
        "warn" => logger::Level::Warn,
        "error" => logger::Level::Error,
        "fatal" => logger::Level::Fatal,
        _ => logger::Level::Info,
    };
    logger::write(l, &category, &message);
}

#[tauri::command]
pub fn open_data_dir() -> Result<(), String> {
    let dir = paths::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    tauri_plugin_opener::open_path(dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    tauri_plugin_opener::open_path(path, None::<&str>).map_err(|e| e.to_string())
}

/// 备份：扫描数据目录
#[tauri::command]
pub fn backup_files() -> Vec<crate::core::backup::FileInfo> {
    crate::core::backup::scan_files()
}

#[tauri::command]
pub fn backup_export(path: String) -> Result<usize, String> {
    crate::core::backup::export_all(&path)
}

#[tauri::command]
pub fn backup_import(path: String) -> Result<usize, String> {
    crate::core::backup::import_all(&path)
}

#[tauri::command]
pub fn backup_clear() -> Result<usize, String> {
    crate::core::backup::clear_all()
}

#[tauri::command]
pub fn default_export_dir() -> String {
    settings::get().export_dir_path().to_string_lossy().to_string()
}

/// 保存任意 base64 PNG 到指定路径（导出中心的兜底出口）
#[tauri::command]
pub fn save_png_b64(png_b64: String, path: String) -> Result<String, String> {
    let img = crate::commands::decode_png(&png_b64)?;
    if let Some(p) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(p);
    }
    img.save_png(&path)?;
    Ok(path)
}

/// 写入一段文本（.gpl / .txt / .json 导出用）
#[tauri::command]
pub fn save_text_file(content: String, path: String) -> Result<String, String> {
    if let Some(p) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(p);
    }
    std::fs::write(&path, content).map_err(|e| format!("写入失败：{e}"))?;
    Ok(path)
}

/// 防止未使用告警（Manager 在部分 cfg 下需要）
#[allow(dead_code)]
fn _touch(app: &tauri::AppHandle) {
    let _ = app.get_webview_window("main");
}
