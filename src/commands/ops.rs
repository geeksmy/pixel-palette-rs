// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 像素操作命令：量化、解构、对比分析、缩放镜像、网格、热力图、批量换色、拼豆、擦除修复。

use serde_json::{json, Value};

use crate::commands::{decode_png, encode_png, payload, ImagePayload};
use crate::core::color::Rgb;
use crate::core::image::Img;
use crate::core::pixelops::{self, MirrorAxis, ShapeKind};
use crate::core::{analyze, deconstruct, erasefill, quantizer};

/// 量化：返回调色板 + 用量 + 应用后的图
#[tauri::command]
pub fn quantize(png: String, colors: usize) -> Result<Value, String> {
    let img = decode_png(&png)?;
    let palette = quantizer::quantize(&img, colors.clamp(2, 64));
    let applied = quantizer::apply_palette(&img, &palette);
    let usage = quantizer::count_usage(&applied, &palette);
    Ok(json!({
        "palette": palette.iter().map(|c| c.hex()).collect::<Vec<_>>(),
        "usage": usage,
        "png": encode_png(&applied)?,
        "width": applied.width,
        "height": applied.height,
    }))
}

/// 只应用给定调色板
#[tauri::command]
pub fn apply_palette(png: String, colors: Vec<String>) -> Result<ImagePayload, String> {
    let img = decode_png(&png)?;
    let palette = colors
        .iter()
        .map(|c| Rgb::from_hex(c).ok_or_else(|| format!("色值「{c}」不合法")))
        .collect::<Result<Vec<_>, _>>()?;
    payload(&quantizer::apply_palette(&img, &palette))
}

/// 原图取色（不含透明像素）
#[tauri::command]
pub fn extract_colors(png: String, max: usize) -> Result<Vec<String>, String> {
    let img = decode_png(&png)?;
    Ok(quantizer::quantize(&img, max.clamp(2, 64))
        .iter()
        .map(|c| c.hex())
        .collect())
}

/// 解构：五步拆解图
#[tauri::command]
pub fn deconstruct_image(
    png: String,
    palette_colors: usize,
    value_threshold: i32,
) -> Result<deconstruct::DeconstructResult, String> {
    let img = decode_png(&png)?;
    deconstruct::deconstruct(
        &img,
        deconstruct::DeconstructOptions {
            palette_colors: palette_colors.clamp(2, 16),
            value_threshold: value_threshold.clamp(1, 128),
        },
    )
}

/// 练习对比：用户图 vs 参考图
#[tauri::command]
pub fn compare_draw(
    user_png: String,
    reference_png: String,
    color_threshold: i32,
    value_threshold: f64,
) -> Result<analyze::DiffReport, String> {
    let user = decode_png(&user_png)?;
    let reference = decode_png(&reference_png)?;
    Ok(analyze::analyze(
        &user,
        &reference,
        analyze::AnalyzeOptions {
            color_threshold: color_threshold.clamp(1, 128),
            value_threshold,
        },
    ))
}

// ---------------------------------------------------------------- 基础操作

#[tauri::command]
pub fn scale_image(png: String, factor: u32) -> Result<ImagePayload, String> {
    payload(&pixelops::scale_integer(&decode_png(&png)?, factor.clamp(1, 16)))
}

#[tauri::command]
pub fn resize_image(png: String, width: u32, height: u32) -> Result<ImagePayload, String> {
    payload(&pixelops::resize_to(&decode_png(&png)?, width, height))
}

#[tauri::command]
pub fn mirror_image(png: String, axis: String) -> Result<ImagePayload, String> {
    let a = match axis.as_str() {
        "vertical" => MirrorAxis::Vertical,
        "both" => MirrorAxis::Both,
        "quad" => MirrorAxis::Quad,
        _ => MirrorAxis::Horizontal,
    };
    payload(&pixelops::mirror(&decode_png(&png)?, a))
}

#[tauri::command]
pub fn symmetry_check(png: String) -> Result<pixelops::SymmetryReport, String> {
    Ok(pixelops::symmetry_report(&decode_png(&png)?))
}

#[tauri::command]
pub fn generate_shape(
    kind: String,
    size: u32,
    color: String,
    filled: bool,
) -> Result<ImagePayload, String> {
    let k = match kind.as_str() {
        "square" => ShapeKind::Square,
        "triangle" => ShapeKind::Triangle,
        "diamond" => ShapeKind::Diamond,
        "line" => ShapeKind::Line,
        "ring" => ShapeKind::Ring,
        _ => ShapeKind::Circle,
    };
    let c = Rgb::from_hex(&color).ok_or_else(|| format!("色值「{color}」不合法"))?;
    payload(&pixelops::draw_shape(k, size.clamp(2, 512), c, filled))
}

#[tauri::command]
pub fn grid_overlay(png: String, cols: u32, rows: u32, color: String, alpha: u8) -> Result<ImagePayload, String> {
    let c = Rgb::from_hex(&color).ok_or_else(|| format!("色值「{color}」不合法"))?;
    payload(&pixelops::draw_grid(
        &decode_png(&png)?,
        cols.clamp(1, 256),
        rows.clamp(1, 256),
        c,
        alpha,
    ))
}

#[tauri::command]
pub fn grid_analysis(png: String) -> Result<pixelops::GridAnalysis, String> {
    Ok(pixelops::analyze_grid(&decode_png(&png)?))
}

#[tauri::command]
pub fn heatmap(png: String, grid_w: u32, grid_h: u32) -> Result<pixelops::DensityHeatmap, String> {
    Ok(pixelops::density_heatmap(
        &decode_png(&png)?,
        grid_w.clamp(2, 64),
        grid_h.clamp(2, 64),
    ))
}

#[tauri::command]
pub fn replace_colors(png: String, swaps: Vec<pixelops::ColorSwap>) -> Result<ImagePayload, String> {
    // 先校验所有色值，避免出现「部分替换」的中间态
    for s in &swaps {
        Rgb::from_hex(&s.from).ok_or_else(|| format!("源色「{}」不合法", s.from))?;
        Rgb::from_hex(&s.to).ok_or_else(|| format!("目标色「{}」不合法", s.to))?;
    }
    payload(&pixelops::batch_replace(&decode_png(&png)?, &swaps))
}

#[tauri::command]
pub fn make_bead_pattern(
    png: String,
    colors: usize,
    peg: u32,
) -> Result<pixelops::BeadPattern, String> {
    Ok(pixelops::bead_pattern(
        &decode_png(&png)?,
        colors.clamp(2, 48),
        peg,
    ))
}

// ---------------------------------------------------------------- 擦除修复

#[tauri::command]
pub fn erase_modes() -> Vec<Value> {
    erasefill::EraseMode::ALL
        .iter()
        .map(|m| {
            json!({
                "id": m.as_i32(),
                "name": m.name(),
                "desc": m.desc(),
            })
        })
        .collect()
}

/// `mask` 是 base64 PNG：有 alpha 用 alpha 判断，没有就用亮度
#[tauri::command]
pub fn erase_fill(
    png: String,
    mask_png: Option<String>,
    mode: i32,
    solid_color: String,
) -> Result<ImagePayload, String> {
    let img = decode_png(&png)?;
    let mask = match mask_png {
        Some(m) if !m.trim().is_empty() => decode_png(&m)?,
        _ => Img::new(0, 0),
    };
    let mode = erasefill::EraseMode::from_i32(mode);
    let solid = Rgb::from_hex(&solid_color)
        .ok_or_else(|| format!("填充色「{solid_color}」不合法"))?;
    payload(&erasefill::apply(&img, &mask, mode, solid))
}

/// 判断遮罩是否为空（前端禁用「开始修复」按钮用）
#[tauri::command]
pub fn erase_mask_empty(mask_png: String, width: u32, height: u32) -> Result<bool, String> {
    let m = decode_png(&mask_png)?;
    Ok(erasefill::is_empty_mask(&m, width.max(1), height.max(1)))
}

/// 生成一个「按亮度阈值」的遮罩（擦除修复页的默认遮罩来源）
#[tauri::command]
pub fn erase_auto_mask(png: String, threshold: u8) -> Result<ImagePayload, String> {
    let src = decode_png(&png)?;
    let mut mask = Img::new(src.width, src.height);
    for y in 0..src.height {
        for x in 0..src.width {
            let p = src.get(x, y);
            let lum = (0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64) as u8;
            let hit = if src.has_alpha() {
                p[3] > 32
            } else {
                lum > threshold
            };
            mask.set(x, y, [255, 255, 255, if hit { 255 } else { 0 }]);
        }
    }
    payload(&mask)
}
