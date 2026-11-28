// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 图像读写命令：打开文件、拖拽导入、导出 PNG / GIF。

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::commands::{decode_png, encode_png, payload, ImagePayload};
use crate::core::gif;
use crate::core::image::Img;

/// 从磁盘读一张图，返回 base64 PNG + 元信息
#[tauri::command]
pub fn load_image(path: String) -> Result<Value, String> {
    let img = Img::from_path(&path)?;
    let p = Path::new(&path);
    Ok(json!({
        "png": encode_png(&img)?,
        "width": img.width,
        "height": img.height,
        "colors": img.unique_colors(),
        "hasAlpha": img.has_alpha(),
        "name": p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        "path": path,
        "sizeBytes": std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
    }))
}

/// 从裸 base64 PNG 载入（跨页联动用：上游只传内存里的图，没有磁盘路径）
#[tauri::command]
pub fn load_image_png(png: String) -> Result<Value, String> {
    let img = decode_png(&png)?;
    Ok(json!({
        "png": encode_png(&img)?,
        "width": img.width,
        "height": img.height,
        "colors": img.unique_colors(),
        "hasAlpha": img.has_alpha(),
        "name": "来自其他页面",
        "path": "",
        "sizeBytes": 0,
    }))
}

/// 拖拽导入：一次读多张
#[tauri::command]
pub fn load_images(paths: Vec<String>) -> Vec<Value> {
    paths
        .iter()
        .filter_map(|p| {
            let img = Img::from_path(p).ok()?;
            Some(json!({
                "png": encode_png(&img).ok()?,
                "width": img.width,
                "height": img.height,
                "name": Path::new(p).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                "path": p,
            }))
        })
        .collect()
}

#[tauri::command]
pub fn save_image(png: String, path: String) -> Result<String, String> {
    let img = decode_png(&png)?;
    if let Some(parent) = Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
    }
    img.save_png(&path)?;
    Ok(path)
}

/// 按后缀自动选择格式导出（png / jpg / webp / bmp）
#[tauri::command]
pub fn export_image(png: String, path: String, quality: Option<u8>) -> Result<String, String> {
    let img = decode_png(&png)?;
    if let Some(parent) = Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
    }
    let ext = Path::new(&path)
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_else(|| "png".into());

    match ext.as_str() {
        "png" => img.save_png(&path)?,
        "jpg" | "jpeg" => {
            let rgba = img.to_rgba_image();
            let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
            let mut out = std::fs::File::create(&path).map_err(|e| format!("写入失败：{e}"))?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut out,
                quality.unwrap_or(92).clamp(1, 100),
            );
            enc.encode_image(&rgb).map_err(|e| format!("JPEG 编码失败：{e}"))?;
        }
        "webp" => {
            let rgba = img.to_rgba_image();
            image::DynamicImage::ImageRgba8(rgba)
                .save_with_format(&path, image::ImageFormat::WebP)
                .map_err(|e| format!("WebP 编码失败：{e}"))?;
        }
        "bmp" => {
            let rgba = img.to_rgba_image();
            image::DynamicImage::ImageRgba8(rgba)
                .save_with_format(&path, image::ImageFormat::Bmp)
                .map_err(|e| format!("BMP 编码失败：{e}"))?;
        }
        other => return Err(format!("不支持的导出格式 .{other}")),
    }
    Ok(path)
}

/// 读 GIF，返回每帧 base64 PNG + 延迟
#[tauri::command]
pub fn gif_load(path: String) -> Result<Value, String> {
    let data = gif::load(Path::new(&path))?;
    let frames: Vec<Value> = data
        .frames
        .iter()
        .map(|f| {
            json!({
                "png": encode_png(&f.image).ok().unwrap_or_default(),
                "delayMs": f.delay_ms,
                "width": f.image.width,
                "height": f.image.height,
            })
        })
        .collect();
    Ok(json!({
        "width": data.width,
        "height": data.height,
        "loopCount": data.loop_count,
        "frames": frames,
    }))
}

/// 写 GIF：frames 是 base64 PNG 数组
#[tauri::command]
pub fn gif_save(
    frames: Vec<String>,
    delays: Vec<u32>,
    path: String,
    loop_count: i32,
) -> Result<Value, String> {
    if frames.is_empty() {
        return Err("至少需要一帧才能导出".into());
    }
    let mut list = Vec::with_capacity(frames.len());
    for (i, f) in frames.iter().enumerate() {
        let img = decode_png(f).map_err(|e| format!("第 {} 帧：{e}", i + 1))?;
        list.push(gif::GifFrame {
            image: img,
            delay_ms: delays.get(i).copied().unwrap_or(100).max(20),
        });
    }
    let w = list.iter().map(|f| f.image.width).max().unwrap_or(1);
    let h = list.iter().map(|f| f.image.height).max().unwrap_or(1);

    let data = gif::GifData {
        width: w,
        height: h,
        frames: list,
        loop_count,
    };
    if let Some(parent) = Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
    }
    gif::save(&data, Path::new(&path))?;
    Ok(json!({
        "path": path,
        "frames": data.frames.len(),
        "width": w,
        "height": h,
        "sizeBytes": std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
    }))
}

/// 把一张图拆成精灵表帧
#[tauri::command]
pub fn sprite_frames(
    png: String,
    cols: u32,
    rows: u32,
    margin_x: u32,
    margin_y: u32,
    spacing_x: u32,
    spacing_y: u32,
) -> Result<Vec<Value>, String> {
    let img = decode_png(&png)?;
    let layout = crate::core::spritesheet::SpriteSheetLayout {
        cols: cols.max(1),
        rows: rows.max(1),
        spacing_x,
        spacing_y,
        margin_x,
        margin_y,
    };
    Ok(layout
        .frames(&img)
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!({
                "index": i,
                "png": encode_png(f).unwrap_or_default(),
                "width": f.width,
                "height": f.height,
            })
        })
        .collect())
}

/// 自动识别精灵表布局
#[tauri::command]
pub fn sprite_detect(png: String) -> Result<Value, String> {
    let img = decode_png(&png)?;
    let layout = crate::core::spritesheet::SpriteSheetLayout::detect(&img);
    let (fw, fh) = layout.frame_size((img.width, img.height));
    Ok(json!({
        "cols": layout.cols,
        "rows": layout.rows,
        "marginX": layout.margin_x,
        "marginY": layout.margin_y,
        "spacingX": layout.spacing_x,
        "spacingY": layout.spacing_y,
        "frameWidth": fw,
        "frameHeight": fh,
        "frameCount": layout.frame_count(),
    }))
}

/// 生成一张调色板预览条（导出海报、对比图常用）
#[tauri::command]
pub fn palette_strip(colors: Vec<String>, cell: u32) -> Result<ImagePayload, String> {
    let cell = cell.clamp(4, 128);
    let n = colors.len().max(1) as u32;
    let mut img = Img::new(cell * n, cell);
    for (i, hex) in colors.iter().enumerate() {
        let c = crate::core::color::Rgb::from_hex(hex)
            .ok_or_else(|| format!("色值「{hex}」不合法"))?;
        for y in 0..cell {
            for x in 0..cell {
                img.set(i as u32 * cell + x, y, [c.r, c.g, c.b, 255]);
            }
        }
    }
    payload(&img)
}

/// 拼合多张图为一张长图（学习中心 / 打卡海报用）
#[tauri::command]
pub fn concat_horizontal(pngs: Vec<String>, gap: u32) -> Result<ImagePayload, String> {
    let imgs: Vec<Img> = pngs.iter().map(|p| decode_png(p)).collect::<Result<_, _>>()?;
    if imgs.is_empty() {
        return Err("没有可以拼合的图片".into());
    }
    let h = imgs.iter().map(|i| i.height).max().unwrap_or(1);
    let w: u32 = imgs.iter().map(|i| i.width).sum::<u32>() + gap * (imgs.len() as u32 - 1);
    let mut out = Img::new(w, h);
    let mut x0 = 0u32;
    for im in &imgs {
        for y in 0..im.height {
            for x in 0..im.width {
                out.set(x0 + x, y, im.get(x, y));
            }
        }
        x0 += im.width + gap;
    }
    payload(&out)
}

/// 导出目录里生成一个不重名的文件名
#[tauri::command]
pub fn unique_path(dir: String, stem: String, ext: String) -> String {
    let base = PathBuf::from(&dir);
    let mut name = format!("{stem}.{ext}");
    let mut n = 1;
    while base.join(&name).exists() && n < 10000 {
        name = format!("{stem}_{n}.{ext}");
        n += 1;
    }
    base.join(name).to_string_lossy().to_string()
}
