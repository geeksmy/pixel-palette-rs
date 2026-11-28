// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 轻量 RGBA 图像容器。
//!
//! Qt 版到处用 `QImage`；这里提供一个只保留重写版真正需要的能力的最小实现：
//! 创建 / 逐像素读写 / 最近邻缩放 / PNG 编解码 / base64 传输。

use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{ImageFormat, RgbaImage};
use serde::Serialize;

use super::color::Rgb;

#[derive(Clone, Debug)]
pub struct Img {
    pub width: u32,
    pub height: u32,
    /// RGBA8，长度 = width * height * 4
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ImgStats {
    pub width: u32,
    pub height: u32,
    pub colors: usize,
    pub has_alpha: bool,
}

impl Img {
    pub fn new(width: u32, height: u32) -> Img {
        Img {
            width,
            height,
            data: vec![0; (width as usize) * (height as usize) * 4],
        }
    }

    pub fn filled(width: u32, height: u32, c: Rgb) -> Img {
        let mut img = Img::new(width, height);
        for px in img.data.chunks_exact_mut(4) {
            px[0] = c.r;
            px[1] = c.g;
            px[2] = c.b;
            px[3] = 255;
        }
        img
    }

    pub fn from_rgba(width: u32, height: u32, data: Vec<u8>) -> Img {
        Img {
            width,
            height,
            data,
        }
    }

    #[inline]
    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y as usize) * (self.width as usize) + x as usize) * 4;
        [
            self.data[i],
            self.data[i + 1],
            self.data[i + 2],
            self.data[i + 3],
        ]
    }

    #[inline]
    pub fn set(&mut self, x: u32, y: u32, px: [u8; 4]) {
        let i = ((y as usize) * (self.width as usize) + x as usize) * 4;
        self.data[i..i + 4].copy_from_slice(&px);
    }

    #[inline]
    pub fn rgb(&self, x: u32, y: u32) -> Rgb {
        let p = self.get(x, y);
        Rgb::new(p[0], p[1], p[2])
    }

    #[inline]
    pub fn alpha(&self, x: u32, y: u32) -> u8 {
        self.get(x, y)[3]
    }

    /// 最近邻缩放 —— 像素画绝不能用双线性，所以这里只有这一种缩放。
    pub fn resize_nearest(&self, w: u32, h: u32) -> Img {
        if w == self.width && h == self.height {
            return self.clone();
        }
        let mut out = Img::new(w.max(1), h.max(1));
        if w == 0 || h == 0 || self.width == 0 || self.height == 0 {
            return out;
        }
        for y in 0..out.height {
            let sy = (y as u64 * self.height as u64 / out.height as u64) as u32;
            for x in 0..out.width {
                let sx = (x as u64 * self.width as u64 / out.width as u64) as u32;
                let px = self.get(sx.min(self.width - 1), sy.min(self.height - 1));
                out.set(x, y, px);
            }
        }
        out
    }

    pub fn has_alpha(&self) -> bool {
        self.data.chunks_exact(4).any(|p| p[3] < 255)
    }

    pub fn unique_colors(&self) -> usize {
        let mut set = std::collections::HashSet::new();
        for p in self.data.chunks_exact(4) {
            if p[3] >= 128 {
                set.insert([p[0], p[1], p[2]]);
            }
        }
        set.len()
    }

    pub fn stats(&self) -> ImgStats {
        ImgStats {
            width: self.width,
            height: self.height,
            colors: self.unique_colors(),
            has_alpha: self.has_alpha(),
        }
    }

    /// 去白底 / 抠透明：把 alpha < 128 的像素刷成完全透明
    pub fn flatten_alpha(&self) -> Img {
        let mut out = self.clone();
        for px in out.data.chunks_exact_mut(4) {
            if px[3] < 128 {
                px[3] = 0;
            } else {
                px[3] = 255;
            }
        }
        out
    }

    pub fn to_png_bytes(&self) -> Result<Vec<u8>, String> {
        let buf = self.to_rgba_image();
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(buf)
            .write_to(&mut out, ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(out.into_inner())
    }

    pub fn to_rgba_image(&self) -> RgbaImage {
        RgbaImage::from_raw(self.width, self.height, self.data.clone())
            .unwrap_or_else(|| RgbaImage::new(self.width.max(1), self.height.max(1)))
    }

    pub fn to_png_base64(&self) -> Result<String, String> {
        Ok(STANDARD.encode(self.to_png_bytes()?))
    }

    pub fn from_png_base64(b64: &str) -> Result<Img, String> {
        let clean = b64.rsplit(',').next().unwrap_or(b64);
        let bytes = STANDARD.decode(clean).map_err(|e| e.to_string())?;
        Img::from_bytes(&bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Img, String> {
        let dynimg = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
        let rgba = dynimg.to_rgba8();
        Ok(Img::from_rgba(rgba.width(), rgba.height(), rgba.into_raw()))
    }

    pub fn from_path(path: &str) -> Result<Img, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("读取失败：{e}"))?;
        Img::from_bytes(&bytes)
    }

    pub fn save_png(&self, path: &str) -> Result<(), String> {
        let bytes = self.to_png_bytes()?;
        if let Some(parent) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, bytes).map_err(|e| e.to_string())
    }

    /// 取前景像素（alpha ≥ 128）作为颜色集合，用于调色板统计
    pub fn foreground_palette(&self) -> Vec<Rgb> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for p in self.data.chunks_exact(4) {
            if p[3] < 128 {
                continue;
            }
            if seen.insert([p[0], p[1], p[2]]) {
                out.push(Rgb::new(p[0], p[1], p[2]));
            }
        }
        out
    }
}
