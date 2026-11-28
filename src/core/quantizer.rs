// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! Median Cut 颜色量化。
//!
//! 逐条对齐 Qt 版 `core/colorquantizer.cpp` 的行为：
//! - 采样上限 160px（长边），超过则等比缩小（这里用最近邻，避免额外插值污染颜色）
//! - 切分优先级 = 像素数 × RGB 总跨度
//! - 切点优先落在 [size/4, size*3/4] 的第一个颜色变化处
//! - 去重阈值 RGB 欧氏距离 < 8

use super::color::Rgb;
use super::image::Img;

const SAMPLE_MAX_SIZE: u32 = 160;
const DEDUP_THRESHOLD_SQ: i32 = 8 * 8;

struct ColorBox {
    pixels: Vec<[u8; 3]>,
    r_min: u8,
    r_max: u8,
    g_min: u8,
    g_max: u8,
    b_min: u8,
    b_max: u8,
}

impl ColorBox {
    fn new(pixels: Vec<[u8; 3]>) -> ColorBox {
        let mut b = ColorBox {
            pixels,
            r_min: 255,
            r_max: 0,
            g_min: 255,
            g_max: 0,
            b_min: 255,
            b_max: 0,
        };
        b.shrink();
        b
    }

    fn shrink(&mut self) {
        self.r_min = 255;
        self.r_max = 0;
        self.g_min = 255;
        self.g_max = 0;
        self.b_min = 255;
        self.b_max = 0;
        for p in &self.pixels {
            self.r_min = self.r_min.min(p[0]);
            self.r_max = self.r_max.max(p[0]);
            self.g_min = self.g_min.min(p[1]);
            self.g_max = self.g_max.max(p[1]);
            self.b_min = self.b_min.min(p[2]);
            self.b_max = self.b_max.max(p[2]);
        }
    }

    fn longest_axis(&self) -> usize {
        let r = (self.r_max - self.r_min) as i32;
        let g = (self.g_max - self.g_min) as i32;
        let b = (self.b_max - self.b_min) as i32;
        if r >= g && r >= b {
            0
        } else if g >= b {
            1
        } else {
            2
        }
    }

    fn is_uniform(&self) -> bool {
        self.r_max == self.r_min && self.g_max == self.g_min && self.b_max == self.b_min
    }

    fn split_score(&self) -> f64 {
        let total = (self.r_max - self.r_min) as i32
            + (self.g_max - self.g_min) as i32
            + (self.b_max - self.b_min) as i32;
        self.pixels.len() as f64 * total as f64
    }

    fn average(&self) -> Option<Rgb> {
        if self.pixels.is_empty() {
            return None;
        }
        let (mut r, mut g, mut b) = (0u64, 0u64, 0u64);
        for p in &self.pixels {
            r += p[0] as u64;
            g += p[1] as u64;
            b += p[2] as u64;
        }
        let n = self.pixels.len() as u64;
        Some(Rgb::new((r / n) as u8, (g / n) as u8, (b / n) as u8))
    }
}

pub fn quantize(source: &Img, target_count: usize) -> Vec<Rgb> {
    if source.width == 0 || source.height == 0 || target_count < 2 {
        return Vec::new();
    }

    let sample = if source.width.max(source.height) > SAMPLE_MAX_SIZE {
        let scale = SAMPLE_MAX_SIZE as f64 / source.width.max(source.height) as f64;
        let w = ((source.width as f64 * scale).round() as u32).max(1);
        let h = ((source.height as f64 * scale).round() as u32).max(1);
        source.resize_nearest(w, h)
    } else {
        source.clone()
    };

    let mut all: Vec<[u8; 3]> = Vec::with_capacity((sample.width * sample.height) as usize);
    for y in 0..sample.height {
        for x in 0..sample.width {
            let p = sample.get(x, y);
            // 透明像素不参与取色（Qt 版把整张图当 RGB32，透明处是黑；
            // 这里跳过透明像素，避免透明背景把调色板拉黑）
            if p[3] < 8 {
                continue;
            }
            all.push([p[0], p[1], p[2]]);
        }
    }
    if all.is_empty() {
        return Vec::new();
    }

    let mut boxes = vec![ColorBox::new(all)];

    while boxes.len() < target_count {
        let mut best_idx: Option<usize> = None;
        let mut best_score = 0.0f64;
        for (i, b) in boxes.iter().enumerate() {
            if b.pixels.len() < 2 || b.is_uniform() {
                continue;
            }
            let score = b.split_score();
            if score > best_score {
                best_score = score;
                best_idx = Some(i);
            }
        }
        let Some(idx) = best_idx else { break };

        let axis = boxes[idx].longest_axis();
        boxes[idx]
            .pixels
            .sort_by_key(|p| match axis {
                0 => p[0],
                1 => p[1],
                _ => p[2],
            });

        let values: Vec<u8> = boxes[idx]
            .pixels
            .iter()
            .map(|p| match axis {
                0 => p[0],
                1 => p[1],
                _ => p[2],
            })
            .collect();

        let n = values.len();
        let quarter = n / 4;
        let three_quarter = n * 3 / 4;

        // 优先找中点附近第一个颜色变化处
        let mut cut: Option<usize> = None;
        for i in 1..n {
            if values[i] != values[i - 1] && i >= quarter && i <= three_quarter {
                cut = Some(i);
                break;
            }
        }
        // 否则退回「最大差分点」
        let cut = cut.or_else(|| {
            let mut max_diff = 0i32;
            let mut pos = None;
            for i in 1..n {
                let diff = (values[i] as i32 - values[i - 1] as i32).abs();
                if diff > max_diff {
                    max_diff = diff;
                    pos = Some(i);
                }
            }
            pos
        });
        // 兜底：中点
        let cut = match cut {
            Some(c) if c > 0 && c < n => c,
            _ => n / 2,
        };

        let right_pixels = boxes[idx].pixels.split_off(cut);
        boxes[idx].shrink();
        boxes.push(ColorBox::new(right_pixels));
    }

    let raw: Vec<Rgb> = boxes.iter().filter_map(|b| b.average()).collect();

    // 去重：距离 < 8 视为同色，保留首次出现
    let mut palette: Vec<Rgb> = Vec::with_capacity(raw.len());
    for c in raw {
        if !palette
            .iter()
            .any(|e| c.dist2(e) < DEDUP_THRESHOLD_SQ)
        {
            palette.push(c);
        }
    }
    palette
}

/// 用调色板替换所有像素（最近邻），alpha 保持不变
pub fn apply_palette(source: &Img, palette: &[Rgb]) -> Img {
    if palette.is_empty() {
        return source.clone();
    }
    let mut out = source.clone();
    for i in (0..out.data.len()).step_by(4) {
        let c = Rgb::new(out.data[i], out.data[i + 1], out.data[i + 2]);
        let mut best = palette[0];
        let mut best_d = i32::MAX;
        for p in palette {
            let d = c.dist2(p);
            if d < best_d {
                best_d = d;
                best = *p;
                if d == 0 {
                    break;
                }
            }
        }
        out.data[i] = best.r;
        out.data[i + 1] = best.g;
        out.data[i + 2] = best.b;
    }
    out
}

/// 统计每个调色板颜色占用的像素数
pub fn count_usage(img: &Img, palette: &[Rgb]) -> Vec<usize> {
    let mut counts = vec![0usize; palette.len()];
    let mut map = std::collections::HashMap::new();
    for (i, c) in palette.iter().enumerate() {
        map.entry((c.r, c.g, c.b)).or_insert(i);
    }
    for p in img.data.chunks_exact(4) {
        if p[3] < 8 {
            continue;
        }
        if let Some(&i) = map.get(&(p[0], p[1], p[2])) {
            counts[i] += 1;
        } else {
            let c = Rgb::new(p[0], p[1], p[2]);
            let mut best = 0;
            let mut best_d = i32::MAX;
            for (i, pc) in palette.iter().enumerate() {
                let d = c.dist2(pc);
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            counts[best] += 1;
        }
    }
    counts
}
