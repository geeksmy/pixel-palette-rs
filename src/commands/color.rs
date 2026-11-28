// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 颜色相关命令：调色轮、色彩关系、明度、冷暖、色阶、对比度。

use serde_json::Value;

use crate::core::color::{Hsv, Rgb};
use crate::core::colorscheme::{self, HarmonyRule, ShadingStop, Swatch};
use crate::core::colortemperature::{self, ColorTemperature};
use crate::core::effects::{self, ContrastScore, ValueHistogram, ValueReading};

fn parse(hex: &str) -> Result<Rgb, String> {
    Rgb::from_hex(hex).ok_or_else(|| format!("色值「{hex}」不是合法的 #RRGGBB"))
}

#[tauri::command]
pub fn color_info(hex: String) -> Result<Value, String> {
    let c = parse(&hex)?;
    let Hsv { h, s, v } = c.to_hsv();
    Ok(serde_json::json!({
        "hex": c.hex(),
        "rgb": [c.r, c.g, c.b],
        "hsv": [h, s, v],
        "hue": if h < 0 { 0 } else { h },
        "gray": c.luminance().round() as i32,
        "temperature": colortemperature::temperature_of(&c),
    }))
}

#[tauri::command]
pub fn color_from_hsv(h: i32, s: i32, v: i32) -> String {
    Hsv::from_hsv(h, s, v).to_rgb().hex()
}

#[tauri::command]
pub fn color_from_rgb(r: u8, g: u8, b: u8) -> String {
    Rgb::new(r, g, b).hex()
}

/// 配色规则列表（前端渲染下拉框用）
#[tauri::command]
pub fn harmony_rules() -> Vec<Value> {
    HarmonyRule::ALL
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.as_str(),
                "title": r.title(),
                "note": r.note(),
                "labels": r.labels(),
            })
        })
        .collect()
}

#[tauri::command]
pub fn harmony_palette(hex: String, rule: String) -> Result<Vec<Swatch>, String> {
    let c = parse(&hex)?;
    Ok(colorscheme::generate_palette(&c, HarmonyRule::from_str(&rule)))
}

#[tauri::command]
pub fn shading_ramp(
    hex: String,
    steps: i32,
    end_hex: Option<String>,
    strength: f64,
) -> Result<Vec<ShadingStop>, String> {
    let base = parse(&hex)?;
    let end = match end_hex {
        Some(e) if !e.trim().is_empty() => Some(parse(&e)?),
        _ => None,
    };
    Ok(colorscheme::generate_shading_ramp(&base, steps, end, strength))
}

#[tauri::command]
pub fn value_delta(a: String, b: String) -> Result<i32, String> {
    Ok(colorscheme::value_delta(&parse(&a)?, &parse(&b)?))
}

#[tauri::command]
pub fn color_temperature(hex: String) -> Result<ColorTemperature, String> {
    Ok(colortemperature::temperature_of(&parse(&hex)?))
}

#[tauri::command]
pub fn value_reading(hex: String) -> Result<ValueReading, String> {
    Ok(effects::value_reading(&parse(&hex)?))
}

#[tauri::command]
pub fn contrast_score(a: String, b: String) -> Result<ContrastScore, String> {
    Ok(effects::score_contrast(&parse(&a)?, &parse(&b)?))
}

#[tauri::command]
pub fn color_relation(a: String, b: String) -> Result<effects::ColorRelation, String> {
    Ok(effects::color_relation(&parse(&a)?, &parse(&b)?))
}

/// 色轮底图：前端按 HSV 极坐标渲染性能更好，这里只提供中心/半径参数与取样点
#[tauri::command]
pub fn color_wheel_probe(hex: String) -> Result<Value, String> {
    let c = parse(&hex)?;
    let Hsv { h, s, v } = c.to_hsv();
    // 极坐标：角度 = hue，半径占比 = sat / 255
    let angle = if h < 0 { 0.0 } else { h as f64 };
    Ok(serde_json::json!({
        "angle": angle,
        "radius": s as f64 / 255.0,
        "value": v,
        "hex": c.hex(),
    }))
}

/// 明度分布直方图（传图）
#[tauri::command]
pub fn image_value_histogram(png: String) -> Result<ValueHistogram, String> {
    let img = crate::commands::decode_png(&png)?;
    Ok(effects::value_histogram(&img))
}
