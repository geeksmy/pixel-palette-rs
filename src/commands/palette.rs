// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 调色板命令：内置库、色板文件读写、快照、健康度、配色陷阱、我的调色板。

use std::path::Path;

use serde_json::{json, Value};

use crate::core::color::Rgb;
use crate::core::palettes::{self, PixelPalette};
use crate::core::{analyze, paletteio, store};

fn parse_all(colors: &[String]) -> Result<Vec<Rgb>, String> {
    colors
        .iter()
        .map(|c| Rgb::from_hex(c).ok_or_else(|| format!("色值「{c}」不合法")))
        .collect()
}

#[tauri::command]
pub fn palette_categories() -> Vec<&'static str> {
    palettes::CATEGORIES.to_vec()
}

#[tauri::command]
pub fn palette_all() -> Vec<PixelPalette> {
    palettes::all().to_vec()
}

#[tauri::command]
pub fn palette_filter(category: String, keyword: String) -> Vec<PixelPalette> {
    let by_cat = if keyword.trim().is_empty() {
        palettes::filter(&category)
    } else {
        palettes::search(&keyword)
            .into_iter()
            .filter(|p| {
                category.is_empty()
                    || category == "全部"
                    || p.category == category
            })
            .collect()
    };
    by_cat
}

#[tauri::command]
pub fn palette_get(id: String) -> Option<PixelPalette> {
    palettes::all().iter().find(|p| p.id == id).cloned()
}

#[tauri::command]
pub fn palette_swatches(id: String) -> Vec<crate::core::colorscheme::Swatch> {
    palettes::all()
        .iter()
        .find(|p| p.id == id)
        .map(|p| palettes::swatches(p))
        .unwrap_or_default()
}

/// 导出 .gpl（GIMP / Aseprite 通用）
#[tauri::command]
pub fn palette_export_gpl(name: String, colors: Vec<String>, path: String) -> Result<String, String> {
    let rgb = parse_all(&colors)?;
    paletteio::write_text(Path::new(&path), &paletteio::to_gpl(&name, &rgb))?;
    Ok(path)
}

#[tauri::command]
pub fn palette_aseprite_hex(colors: Vec<String>) -> Result<String, String> {
    Ok(paletteio::to_aseprite_hex_list(&parse_all(&colors)?))
}

#[tauri::command]
pub fn palette_aseprite_rgb(colors: Vec<String>) -> Result<String, String> {
    Ok(paletteio::to_aseprite_rgb_list(&parse_all(&colors)?))
}

/// 直接返回一段可复制的文本（前端点「复制」用）
#[tauri::command]
pub fn palette_text(kind: String, name: String, colors: Vec<String>) -> Result<String, String> {
    let rgb = parse_all(&colors)?;
    Ok(match kind.as_str() {
        "gpl" => paletteio::to_gpl(&name, &rgb),
        "aseprite_hex" => paletteio::to_aseprite_hex_list(&rgb),
        "aseprite_rgb" => paletteio::to_aseprite_rgb_list(&rgb),
        _ => colors.join(", "),
    })
}

// ---------------------------------------------------------------- 快照

#[tauri::command]
pub fn snapshot_save(name: String, colors: Vec<String>) -> Result<String, String> {
    let rgb = parse_all(&colors)?;
    let p = paletteio::save_snapshot(&name, &rgb)?;
    Ok(p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn snapshot_list() -> Vec<Value> {
    paletteio::list_snapshots()
        .into_iter()
        .map(|s| {
            json!({
                "name": s.name,
                "createdAt": s.created_at,
                "colors": s.colors,
                "count": s.colors.len(),
            })
        })
        .collect()
}

#[tauri::command]
pub fn snapshot_load(name: String) -> Result<Value, String> {
    let s = paletteio::load_snapshot(&name)?;
    Ok(json!({
        "name": s.name,
        "createdAt": s.created_at,
        "colors": s.colors,
    }))
}

#[tauri::command]
pub fn snapshot_delete(name: String) -> Result<(), String> {
    paletteio::delete_snapshot(&name)
}

// ---------------------------------------------------------------- 分析

#[tauri::command]
pub fn palette_health(colors: Vec<String>) -> Result<analyze::PaletteHealth, String> {
    Ok(analyze::palette_health(&parse_all(&colors)?))
}

#[tauri::command]
pub fn palette_traps(colors: Vec<String>) -> Result<Vec<analyze::ColorTrap>, String> {
    Ok(analyze::detect_traps(&parse_all(&colors)?))
}

// ---------------------------------------------------------------- 我的调色板

#[tauri::command]
pub fn vault_list() -> Vec<store::VaultPalette> {
    store::load_vault()
}

#[tauri::command]
pub fn vault_add(
    name: String,
    source: String,
    note: String,
    colors: Vec<String>,
) -> Result<store::VaultPalette, String> {
    if colors.is_empty() {
        return Err("调色板至少要有一个颜色".into());
    }
    parse_all(&colors)?;
    store::add_vault(store::VaultPalette {
        name,
        source,
        note,
        colors,
        created_at: String::new(),
    })
}

#[tauri::command]
pub fn vault_remove(index: usize) -> Result<(), String> {
    store::remove_vault(index)
}

#[tauri::command]
pub fn vault_clear() -> Result<(), String> {
    store::clear_vault();
    Ok(())
}

/// 校验内置库完整性（设置页「自检」用）
#[tauri::command]
pub fn palette_self_check() -> Result<Value, String> {
    palettes::validate()?;
    Ok(json!({
        "ok": true,
        "count": palettes::all().len(),
        "categories": palettes::CATEGORIES.len(),
    }))
}
