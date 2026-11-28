// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! Tauri 命令层。
//!
//! 只做三件事：把前端传来的 JSON / base64 解成 `core` 类型、调用 `core`、
//! 把结果编码回 JSON / base64。任何业务逻辑都不写在这里。

pub mod app;
pub mod color;
pub mod effects;
pub mod image;
pub mod learn;
pub mod ops;
pub mod palette;
pub mod store;

use base64::{engine::general_purpose::STANDARD, Engine as _};

use crate::core::image::Img;

/// 前端统一用「PNG 的 base64」传图，避免 JSON 里塞字节数组。
pub(crate) fn decode_png(b64: &str) -> Result<Img, String> {
    let raw = b64.trim();
    // 允许直接传 data URL
    let raw = raw.split_once(',').map(|(_, b)| b).unwrap_or(raw);
    let bytes = STANDARD
        .decode(raw)
        .map_err(|_| "图片数据损坏，无法解码".to_string())?;
    Img::from_bytes(&bytes)
}

pub(crate) fn encode_png(img: &Img) -> Result<String, String> {
    let bytes = img.to_png_bytes()?;
    Ok(STANDARD.encode(bytes))
}

/// 前端用的图片载荷：base64 PNG + 尺寸信息
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImagePayload {
    pub png: String,
    pub width: u32,
    pub height: u32,
    pub colors: usize,
    pub has_alpha: bool,
}

pub(crate) fn payload(img: &Img) -> Result<ImagePayload, String> {
    Ok(ImagePayload {
        png: encode_png(img)?,
        width: img.width,
        height: img.height,
        colors: img.unique_colors(),
        has_alpha: img.has_alpha(),
    })
}
