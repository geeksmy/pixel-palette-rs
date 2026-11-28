// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! GIF 帧序列读写。
//!
//! Qt 版手写了 GIF89a 编码器；重写版直接用 `image` crate 的 GIF 编解码器，
//! 语义保持一致：
//!   • 每帧延时逐帧保留（毫秒）；
//!   • 循环次数 −1 = 无限、0 = 只播一次、N = N 次；
//!   • alpha 只保留「全透明 / 全不透明」两档（GIF 自身限制）。

use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
use image::{AnimationDecoder, Delay, Frame, RgbaImage};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;

use super::image::Img;

#[derive(Clone, Debug)]
pub struct GifFrame {
    pub image: Img,
    pub delay_ms: u32,
}

#[derive(Clone, Debug)]
pub struct GifData {
    pub width: u32,
    pub height: u32,
    pub frames: Vec<GifFrame>,
    /// −1 = 无限，0 = 一次，N = N 次（与 Qt QImageReader::loopCount 对齐）
    pub loop_count: i32,
}

impl GifData {
    pub fn is_valid(&self) -> bool {
        !self.frames.is_empty()
    }
}

/// 读取 GIF（或静态图片，视为单帧）
pub fn load(path: &Path) -> Result<GifData, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("读取失败：{e}"))?;
    let is_gif = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("gif"))
        .unwrap_or(false)
        || bytes.starts_with(b"GIF8");

    if !is_gif {
        let img = Img::from_path(&path.to_string_lossy())?;
        return Ok(GifData {
            width: img.width,
            height: img.height,
            frames: vec![GifFrame {
                image: img,
                delay_ms: 100,
            }],
            loop_count: 0,
        });
    }

    let cursor = Cursor::new(bytes);
    let decoder = GifDecoder::new(cursor).map_err(|e| format!("GIF 解码失败：{e}"))?;
    let mut frames = Vec::new();
    for f in decoder.into_frames().collect_frames().map_err(|e| e.to_string())? {
        let (num, den) = f.delay().numer_denom_ms();
        let delay_ms = if den == 0 { 100 } else { (num / den).max(20) };
        let buf = f.into_buffer();
        let (w, h) = buf.dimensions();
        frames.push(GifFrame {
            image: Img {
                width: w,
                height: h,
                data: buf.into_raw(),
            },
            delay_ms,
        });
    }
    if frames.is_empty() {
        return Err("这个文件里没有可用的帧".into());
    }
    let width = frames[0].image.width;
    let height = frames[0].image.height;
    Ok(GifData {
        width,
        height,
        frames,
        loop_count: -1,
    })
}

/// 写出动画 GIF
pub fn save(data: &GifData, path: &Path) -> Result<(), String> {
    if data.frames.is_empty() {
        return Err("没有可导出的帧".into());
    }
    let w = data.frames.iter().map(|f| f.image.width).max().unwrap_or(1);
    let h = data.frames.iter().map(|f| f.image.height).max().unwrap_or(1);

    let file = std::fs::File::create(path).map_err(|e| format!("创建文件失败：{e}"))?;
    let mut encoder = GifEncoder::new_with_speed(std::io::BufWriter::new(file), 10);
    let repeat = if data.loop_count < 0 {
        Repeat::Infinite
    } else {
        Repeat::Finite(data.loop_count.clamp(0, u16::MAX as i32) as u16)
    };
    encoder
        .set_repeat(repeat)
        .map_err(|e| format!("写入失败：{e}"))?;

    let frames: Vec<Frame> = data
        .frames
        .iter()
        .map(|f| {
            // 尺寸不一致时铺到统一画布上（左上对齐，其余透明）
            let mut canvas = RgbaImage::new(w, h);
            for y in 0..f.image.height.min(h) {
                for x in 0..f.image.width.min(w) {
                    let c = f.image.get(x, y);
                    canvas.put_pixel(x, y, image::Rgba(c));
                }
            }
            Frame::from_parts(
                canvas,
                0,
                0,
                Delay::from_numer_denom_ms(f.delay_ms.max(20), 1),
            )
        })
        .collect();

    encoder
        .encode_frames(frames)
        .map_err(|e| format!("编码失败：{e}"))?;
    Ok(())
}

/// 统计图片里实际用到的颜色数（只算 alpha ≥ 128 的像素，与 Qt 版一致）
pub fn count_colors(img: &Img) -> usize {
    let mut set: HashMap<[u8; 3], ()> = HashMap::new();
    for i in 0..(img.width * img.height) as usize {
        let o = i * 4;
        if img.data[o + 3] >= 128 {
            set.insert([img.data[o], img.data[o + 1], img.data[o + 2]], ());
        }
    }
    set.len()
}
