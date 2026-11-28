// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 图像效果命令：抖动、色盲模拟、明度分阶、轮廓、剪影、参考图简化。

use serde_json::{json, Value};

use crate::commands::{decode_png, payload, ImagePayload};
use crate::core::color::Rgb;
use crate::core::effects::{self, ColorBlindType};

fn rgb(hex: &str, field: &str) -> Result<Rgb, String> {
    Rgb::from_hex(hex).ok_or_else(|| format!("{field} 的色值「{hex}」不合法"))
}

/// 抖动图案（预览用，直接给前端一张小图）
#[tauri::command]
pub fn dither_pattern(
    c1: String,
    c2: String,
    size: u32,
    ratio: f64,
) -> Result<ImagePayload, String> {
    let img = effects::generate_dither(&rgb(&c1, "颜色 1")?, &rgb(&c2, "颜色 2")?, size, ratio);
    payload(&img)
}

/// 抖动预览：拿一张图，按给定两色做有序抖动
#[tauri::command]
pub fn dither_preview(
    png: String,
    c1: String,
    c2: String,
    size: u32,
    ratio: f64,
) -> Result<ImagePayload, String> {
    let src = decode_png(&png)?;
    let img = effects::dither_image(
        &src,
        &rgb(&c1, "颜色 1")?,
        &rgb(&c2, "颜色 2")?,
        size,
        ratio,
    );
    payload(&img)
}

/// 多色抖动：按权重在 2~8 种颜色之间铺开（对应 Qt 版 DitherPreviewTab 的权重列表）
#[tauri::command]
pub fn dither_multi(colors: Vec<String>, weights: Vec<f64>, size: u32) -> Result<ImagePayload, String> {
    let mut list = Vec::with_capacity(colors.len());
    for (i, hex) in colors.iter().enumerate() {
        let c = rgb(hex, &format!("颜色 {}", i + 1))?;
        let w = weights.get(i).copied().unwrap_or(1.0);
        list.push((c, w));
    }
    payload(&effects::generate_multi_dither(&list, size))
}

#[tauri::command]
pub fn color_blind_types() -> Vec<Value> {
    [
        ColorBlindType::Normal,
        ColorBlindType::Protanopia,
        ColorBlindType::Deuteranopia,
        ColorBlindType::Tritanopia,
    ]
    .iter()
    .map(|t| {
        json!({
            "id": t.as_str(),
            "name": t.name(),
            "desc": t.desc(),
        })
    })
    .collect()
}

/// 单色色盲模拟（调色板列表批量用）
#[tauri::command]
pub fn simulate_colors(colors: Vec<String>, kind: String) -> Result<Vec<String>, String> {
    let t = ColorBlindType::from_str(&kind);
    let mut out = Vec::with_capacity(colors.len());
    for c in &colors {
        let src = Rgb::from_hex(c).ok_or_else(|| format!("色值「{c}」不合法"))?;
        out.push(effects::simulate(&src, t).hex());
    }
    Ok(out)
}

#[tauri::command]
pub fn simulate_image(png: String, kind: String) -> Result<ImagePayload, String> {
    let img = decode_png(&png)?;
    payload(&effects::simulate_image(&img, ColorBlindType::from_str(&kind)))
}

/// 明度分阶（把图片的明度压到 N 档）
#[tauri::command]
pub fn posterize(png: String, levels: i32) -> Result<ImagePayload, String> {
    let img = decode_png(&png)?;
    payload(&effects::posterize_value(&img, levels.clamp(2, 16)))
}

#[tauri::command]
pub fn extract_outline(png: String) -> Result<ImagePayload, String> {
    payload(&effects::extract_outline(&decode_png(&png)?))
}

#[tauri::command]
pub fn make_silhouette(png: String, color: String) -> Result<ImagePayload, String> {
    let c = rgb(&color, "剪影色")?;
    payload(&effects::silhouette(&decode_png(&png)?, c))
}

/// 参考图简化：缩小 + 减色 + 放大回原尺寸
#[tauri::command]
pub fn simplify_image(
    png: String,
    target_w: u32,
    target_h: u32,
    colors: usize,
) -> Result<ImagePayload, String> {
    payload(&effects::simplify(
        &decode_png(&png)?,
        target_w.max(1),
        target_h.max(1),
        colors.clamp(2, 64),
    ))
}

#[tauri::command]
pub fn image_histogram(png: String) -> Result<effects::ValueHistogram, String> {
    Ok(effects::value_histogram(&decode_png(&png)?))
}

/// 明度检查（调色板整组读数）
#[tauri::command]
pub fn value_readings(colors: Vec<String>) -> Result<Vec<effects::ValueReading>, String> {
    let mut out = Vec::with_capacity(colors.len());
    for c in &colors {
        let src = Rgb::from_hex(c).ok_or_else(|| format!("色值「{c}」不合法"))?;
        out.push(effects::value_reading(&src));
    }
    Ok(out)
}
