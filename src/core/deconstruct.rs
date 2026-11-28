// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 明暗重构：把一张图拆成「轮廓 / 底色 / 暗部 / 高光 / 完整」五步。
//!
//! 对齐 Qt 版 `core/deconstructor.cpp`：按亮度分桶取调色板，
//! 底色取量化后出现最多的颜色，暗部与高光用 `valueThreshold` 切分。

use serde::{Deserialize, Serialize};

use super::color::Rgb;
use super::image::Img;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DeconstructOptions {
    pub palette_colors: usize,
    pub value_threshold: i32,
}

impl Default for DeconstructOptions {
    fn default() -> Self {
        DeconstructOptions {
            palette_colors: 6,
            value_threshold: 20,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DeconstructStep {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// base64 PNG
    pub image: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeconstructResult {
    pub palette: Vec<String>,
    pub base: String,
    pub steps: Vec<DeconstructStep>,
}

#[inline]
fn lum(p: &[u8; 4]) -> i32 {
    (0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64) as i32
}

/// 按亮度分桶取调色板（只统计 alpha ≥ 128）
pub fn extract_palette(img: &Img, max_colors: usize) -> Vec<Rgb> {
    let max_colors = max_colors.clamp(2, 32);
    let mut pixels: Vec<(i32, [u8; 4])> = Vec::new();
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.get(x, y);
            if p[3] < 128 {
                continue;
            }
            pixels.push((lum(&p), p));
        }
    }
    if pixels.is_empty() {
        return Vec::new();
    }
    let min_l = pixels.iter().map(|(l, _)| *l).min().unwrap_or(0);
    let max_l = pixels.iter().map(|(l, _)| *l).max().unwrap_or(255);

    let mut buckets: Vec<(u64, u64, u64, u64)> = vec![(0, 0, 0, 0); max_colors];
    for (l, p) in &pixels {
        let idx = if max_l == min_l {
            0
        } else {
            (((l - min_l) * max_colors as i32) / (max_l - min_l)).clamp(0, max_colors as i32 - 1)
                as usize
        };
        let b = &mut buckets[idx];
        b.0 += p[0] as u64;
        b.1 += p[1] as u64;
        b.2 += p[2] as u64;
        b.3 += 1;
    }
    let mut out: Vec<Rgb> = buckets
        .iter()
        .filter(|b| b.3 > 0)
        .map(|b| {
            Rgb::new(
                (b.0 / b.3) as u8,
                (b.1 / b.3) as u8,
                (b.2 / b.3) as u8,
            )
        })
        .collect();
    out.sort_by_key(|c| c.luminance() as i32);
    out
}

fn nearest(palette: &[Rgb], c: &Rgb) -> Rgb {
    let mut best = palette[0];
    let mut best_d = i32::MAX;
    for p in palette {
        let d = c.dist2(p);
        if d < best_d {
            best_d = d;
            best = *p;
        }
    }
    best
}

pub fn deconstruct(img: &Img, opts: DeconstructOptions) -> Result<DeconstructResult, String> {
    let palette = extract_palette(img, opts.palette_colors);
    if palette.is_empty() {
        return Err("图片里没有可用的不透明像素".into());
    }

    // 底色 = 量化后出现次数最多的颜色
    let mut counts = std::collections::HashMap::new();
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.get(x, y);
            if p[3] < 128 {
                continue;
            }
            let q = nearest(&palette, &Rgb::new(p[0], p[1], p[2]));
            *counts.entry((q.r, q.g, q.b)).or_insert(0usize) += 1;
        }
    }
    let base = counts
        .iter()
        .max_by_key(|(_, n)| **n)
        .map(|((r, g, b), _)| Rgb::new(*r, *g, *b))
        .unwrap_or(palette[0]);
    let base_lum = base.luminance() as i32;

    // ① 轮廓
    let mut outline = Img::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.get(x, y);
            if p[3] < 128 {
                continue;
            }
            let mut edge = false;
            'outer: for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0
                        || ny < 0
                        || nx >= img.width as i32
                        || ny >= img.height as i32
                    {
                        edge = true;
                        break 'outer;
                    }
                    if img.alpha(nx as u32, ny as u32) < 128 {
                        edge = true;
                        break 'outer;
                    }
                }
            }
            if edge {
                outline.set(x, y, p);
            }
        }
    }

    // ② 底色：整幅压成最近的调色板色
    let mut base_img = Img::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.get(x, y);
            if p[3] < 128 {
                continue;
            }
            let q = nearest(&palette, &Rgb::new(p[0], p[1], p[2]));
            base_img.set(x, y, [q.r, q.g, q.b, 255]);
        }
    }

    // ③ 暗部 / ④ 高光：命中条件的像素上色，其余压成底色
    let mut shadow = Img::new(img.width, img.height);
    let mut highlight = Img::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.get(x, y);
            if p[3] < 128 {
                continue;
            }
            let l = lum(&p);
            let q = nearest(&palette, &Rgb::new(p[0], p[1], p[2]));
            shadow.set(
                x,
                y,
                if base_lum - l >= opts.value_threshold {
                    [q.r, q.g, q.b, 255]
                } else {
                    [base.r, base.g, base.b, 255]
                },
            );
            highlight.set(
                x,
                y,
                if l - base_lum >= opts.value_threshold {
                    [q.r, q.g, q.b, 255]
                } else {
                    [base.r, base.g, base.b, 255]
                },
            );
        }
    }

    let steps = vec![
        ("outline", "① 轮廓", "只留最外圈像素，看清形体的边界。"),
        ("base", "② 底色", "整幅压成最近的调色板色，先确认大色块。"),
        ("shadow", "③ 暗部", "只保留比底色更暗的层次，检查暗部是否成组。"),
        ("highlight", "④ 高光", "只保留比底色更亮的层次，检查受光面方向。"),
        ("full", "⑤ 完整", "原图对照，逐层回填看差在哪一步。"),
    ];

    let mut out = Vec::new();
    for (id, name, desc) in steps {
        let image = match id {
            "outline" => &outline,
            "base" => &base_img,
            "shadow" => &shadow,
            "highlight" => &highlight,
            _ => img,
        };
        out.push(DeconstructStep {
            id: id.into(),
            name: name.into(),
            desc: desc.into(),
            image: image.to_png_base64()?,
        });
    }

    Ok(DeconstructResult {
        palette: palette.iter().map(|c| c.hex()).collect(),
        base: base.hex(),
        steps: out,
    })
}
