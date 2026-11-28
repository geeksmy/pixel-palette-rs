// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 抖动图案、色盲模拟、对比度评分。
//! 对齐 Qt 版 `core/imageeffects.cpp`。

use serde::Serialize;

use super::color::{hue_distance, Hsv, Rgb};
use super::image::Img;

/// Bayer 4x4 有序抖动矩阵（0..=15）
const BAYER4: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
];

/// 生成抖动图案。ratio = 色 1 占比（0..=1），0.5 就是经典棋盘格。
pub fn generate_dither(c1: &Rgb, c2: &Rgb, size: u32, ratio: f64) -> Img {
    let size = if size == 0 { 16 } else { size };
    let ratio = ratio.clamp(0.0, 1.0);
    let mut img = Img::new(size, size);
    let threshold = (ratio * 255.0) as i32;
    for y in 0..size {
        for x in 0..size {
            let t = BAYER4[(y % 4) as usize][(x % 4) as usize] as i32 * 17;
            let c = if t < threshold { c1 } else { c2 };
            img.set(x, y, [c.r, c.g, c.b, 255]);
        }
    }
    img
}

/// 多色有序抖动图案：按权重在多种颜色之间铺开。
///
/// 对应 Qt 版 `DitherPreviewTab::generateMultiDither()`：把权重归一化成累积概率，
/// 每个像素取 `(bayer + 0.5) / 16` 作为阈值，落进哪个区间就用哪个颜色。
pub fn generate_multi_dither(colors: &[(Rgb, f64)], size: u32) -> Img {
    let size = if size == 0 { 16 } else { size };
    if colors.is_empty() {
        return Img::new(size, size);
    }

    // 权重全为 0 时均分，避免除零
    let mut weights: Vec<f64> = colors.iter().map(|(_, w)| w.max(0.0)).collect();
    let mut total: f64 = weights.iter().sum();
    if total <= 0.0 {
        weights = vec![1.0; colors.len()];
        total = colors.len() as f64;
    }

    let mut cum = Vec::with_capacity(weights.len());
    let mut acc = 0.0;
    for w in &weights {
        acc += w / total;
        cum.push(acc);
    }
    if let Some(last) = cum.last_mut() {
        *last = 1.0001; // 保证最后一个区间能被命中
    }

    let mut img = Img::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let t = BAYER4[(y % 4) as usize][(x % 4) as usize];
            let threshold = (t as f64 + 0.5) / 16.0;
            let mut idx = 0usize;
            while idx + 1 < cum.len() && threshold >= cum[idx] {
                idx += 1;
            }
            let c = colors[idx].0;
            img.set(x, y, [c.r, c.g, c.b, 255]);
        }
    }
    img
}

/// 对一张真实图片做 4×4 Bayer 有序抖动，压成两种颜色。
///
/// `size` 是矩阵平铺的单位大小（相当于把 4×4 矩阵放大到 `size` 像素见方），
/// `ratio` 是明暗分界（0.5 = 中灰为界）。alpha 原样保留。
pub fn dither_image(img: &Img, c1: &Rgb, c2: &Rgb, size: u32, ratio: f64) -> Img {
    let ratio = ratio.clamp(0.0, 1.0);
    let size = if size == 0 { 16 } else { size };
    let cell = (size / 4).max(1);

    let mut out = Img::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            let px = img.get(x, y);
            let lum = Rgb::new(px[0], px[1], px[2]).luminance() / 255.0;
            let t = BAYER4[((y / cell) % 4) as usize][((x / cell) % 4) as usize];
            let bias = (t as f64 + 0.5) / 16.0 - 0.5;
            let c = if lum + bias < ratio { c1 } else { c2 };
            out.set(x, y, [c.r, c.g, c.b, px[3]]);
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorBlindType {
    Normal,
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl ColorBlindType {
    pub fn from_str(s: &str) -> ColorBlindType {
        match s {
            "protanopia" => ColorBlindType::Protanopia,
            "deuteranopia" => ColorBlindType::Deuteranopia,
            "tritanopia" => ColorBlindType::Tritanopia,
            _ => ColorBlindType::Normal,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ColorBlindType::Normal => "正常视觉",
            ColorBlindType::Protanopia => "红色盲 (Protanopia)",
            ColorBlindType::Deuteranopia => "绿色盲 (Deuteranopia)",
            ColorBlindType::Tritanopia => "蓝色盲 (Tritanopia)",
        }
    }

    /// 稳定的字符串 id，前后端通信与选项列表共用
    pub fn as_str(&self) -> &'static str {
        match self {
            ColorBlindType::Normal => "normal",
            ColorBlindType::Protanopia => "protanopia",
            ColorBlindType::Deuteranopia => "deuteranopia",
            ColorBlindType::Tritanopia => "tritanopia",
        }
    }

    pub fn desc(&self) -> &'static str {
        match self {
            ColorBlindType::Normal => "不做任何变换，作为对照基准",
            ColorBlindType::Protanopia => "缺失红色感受器，红绿难分，红色显得暗",
            ColorBlindType::Deuteranopia => "缺失绿色感受器，最常见的色盲类型",
            ColorBlindType::Tritanopia => "缺失蓝色感受器，蓝黄混淆，较为罕见",
        }
    }

    fn matrix(&self) -> Option<[[f64; 3]; 3]> {
        match self {
            ColorBlindType::Normal => None,
            ColorBlindType::Protanopia => Some([
                [0.567, 0.433, 0.000],
                [0.558, 0.442, 0.000],
                [0.000, 0.242, 0.758],
            ]),
            ColorBlindType::Deuteranopia => Some([
                [0.625, 0.375, 0.000],
                [0.700, 0.300, 0.000],
                [0.000, 0.300, 0.700],
            ]),
            ColorBlindType::Tritanopia => Some([
                [0.950, 0.050, 0.000],
                [0.000, 0.433, 0.567],
                [0.000, 0.475, 0.525],
            ]),
        }
    }
}

pub fn simulate(c: &Rgb, kind: ColorBlindType) -> Rgb {
    let Some(m) = kind.matrix() else {
        return *c;
    };
    let (r, g, b) = (
        c.r as f64 / 255.0,
        c.g as f64 / 255.0,
        c.b as f64 / 255.0,
    );
    let ch = |row: [f64; 3]| -> u8 {
        ((row[0] * r + row[1] * g + row[2] * b).clamp(0.0, 1.0) * 255.0).round() as u8
    };
    Rgb::new(ch(m[0]), ch(m[1]), ch(m[2]))
}

pub fn simulate_image(img: &Img, kind: ColorBlindType) -> Img {
    if kind == ColorBlindType::Normal {
        return img.clone();
    }
    let mut out = img.clone();
    for px in out.data.chunks_exact_mut(4) {
        let c = simulate(&Rgb::new(px[0], px[1], px[2]), kind);
        px[0] = c.r;
        px[1] = c.g;
        px[2] = c.b;
    }
    out
}

#[derive(Clone, Debug, Serialize)]
pub struct ContrastScore {
    pub stars: f64,
    pub delta_v: i32,
    pub delta_h: i32,
    pub delta_s: i32,
    pub comment: String,
}

pub fn score_contrast(a: &Rgb, b: &Rgb) -> ContrastScore {
    let ha = a.to_hsv();
    let hb = b.to_hsv();

    let delta_v = (ha.v - hb.v).abs();
    let delta_s = (ha.s - hb.s).abs();
    let delta_h = if ha.s < 20 || hb.s < 20 {
        0
    } else {
        hue_distance(ha.h.max(0), hb.h.max(0))
    };

    let n_v = delta_v as f64 / 255.0;
    let n_h = delta_h as f64 / 180.0;
    let n_s = delta_s as f64 / 255.0;

    let score01 = 0.60 * n_v + 0.30 * n_h + 0.10 * n_s;
    let stars = (1.0 + score01 * 4.0).clamp(1.0, 5.0);

    let comment = if stars >= 4.5 {
        "对比极其强烈，适合主角、强调元素、UI 高亮"
    } else if stars >= 3.5 {
        "对比明显，适合主体与次要元素的区分"
    } else if stars >= 2.5 {
        "对比适中，适合背景层次或次级信息"
    } else if stars >= 1.5 {
        "对比偏弱，谨慎使用，建议加大明度差"
    } else {
        "对比极弱，容易糊在一起，不建议同画面使用"
    };

    ContrastScore {
        stars: (stars * 10.0).round() / 10.0,
        delta_v,
        delta_h,
        delta_s,
        comment: comment.into(),
    }
}

/// 明度检查：把一个颜色的明度映射到 0-10 档，并给出建议
#[derive(Clone, Debug, Serialize)]
pub struct ValueReading {
    pub hex: String,
    pub gray: i32,
    pub hsv_v: i32,
    pub level: i32,
    pub band: String,
    pub advice: String,
}

pub fn value_reading(c: &Rgb) -> ValueReading {
    let hsv = c.to_hsv();
    let gray = c.luminance().round() as i32;
    let level = ((gray as f64 / 255.0) * 10.0).round().clamp(0.0, 10.0) as i32;
    let band = match level {
        0..=1 => "极暗",
        2..=3 => "暗部",
        4..=6 => "中间调",
        7..=8 => "亮部",
        _ => "高光",
    };
    let advice = match level {
        0..=1 => "已经很接近纯黑，细节会糊；想保留结构就把明度提两档。",
        2..=3 => "暗部区间。适合做阴影，但别让两块阴影贴太紧。",
        4..=6 => "中间调。像素画最容易在这里失去层次，注意每隔 2 档留一个台阶。",
        7..=8 => "亮部。适合受光面，记得给高光留一条更亮的边。",
        _ => "接近纯白。大面积使用会刺眼，建议只做小面积高光。",
    };
    ValueReading {
        hex: c.hex(),
        gray,
        hsv_v: hsv.v,
        level,
        band: band.into(),
        advice: advice.into(),
    }
}

/// 明度分布直方图（按 11 档：0, 25.5, ..., 255）
#[derive(Clone, Debug, Serialize)]
pub struct ValueHistogram {
    pub buckets: Vec<usize>,
    pub total: usize,
    pub labels: Vec<String>,
}

pub fn value_histogram(img: &Img) -> ValueHistogram {
    let mut buckets = vec![0usize; 11];
    let mut total = 0usize;
    for p in img.data.chunks_exact(4) {
        if p[3] < 128 {
            continue;
        }
        let gray = 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64;
        let idx = ((gray / 255.0 * 10.0).round() as usize).min(10);
        buckets[idx] += 1;
        total += 1;
    }
    let labels = (0..=10).map(|i| format!("{}", i * 10)).collect();
    ValueHistogram {
        buckets,
        total,
        labels,
    }
}

/// 把图片转成 N 级明度（用于明暗重构预览）
pub fn posterize_value(img: &Img, levels: i32) -> Img {
    let levels = levels.clamp(2, 32);
    let step = 255.0 / (levels - 1) as f64;
    let mut out = img.clone();
    for px in out.data.chunks_exact_mut(4) {
        let gray = 0.299 * px[0] as f64 + 0.587 * px[1] as f64 + 0.114 * px[2] as f64;
        let q = ((gray / step).round() * step).clamp(0.0, 255.0) as u8;
        px[0] = q;
        px[1] = q;
        px[2] = q;
    }
    out
}

/// 轮廓提取（8 邻域内存在透明像素或越界 → 轮廓）
pub fn extract_outline(img: &Img) -> Img {
    let mut out = Img::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            if img.alpha(x, y) < 128 {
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
                out.set(x, y, [0, 0, 0, 255]);
            }
        }
    }
    out
}

/// 剪影：所有前景像素刷成一个颜色
pub fn silhouette(img: &Img, color: Rgb) -> Img {
    let mut out = Img::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            if img.alpha(x, y) >= 128 {
                out.set(x, y, [color.r, color.g, color.b, 255]);
            }
        }
    }
    out
}

/// 参考图简化：把图片量化到目标尺寸 + 目标色数
pub fn simplify(img: &Img, target_w: u32, target_h: u32, colors: usize) -> Img {
    let small = img.resize_nearest(target_w.max(1), target_h.max(1));
    let palette = super::quantizer::quantize(&small, colors.max(2));
    super::quantizer::apply_palette(&small, &palette)
}

/// 颜色关系：两色之间的 HSV 关系描述
#[derive(Clone, Debug, Serialize)]
pub struct ColorRelation {
    pub delta_h: i32,
    pub delta_s: i32,
    pub delta_v: i32,
    pub relation: String,
    pub advice: String,
}

pub fn color_relation(a: &Rgb, b: &Rgb) -> ColorRelation {
    let ha = a.to_hsv();
    let hb = b.to_hsv();
    let dh = hue_distance(ha.h.max(0), hb.h.max(0));
    let relation = match dh {
        0..=15 => "同色相",
        16..=45 => "邻近色",
        46..=90 => "中差色",
        91..=135 => "对比色",
        136..=165 => "互补偏分裂",
        _ => "互补色",
    };
    let advice = match dh {
        0..=15 => "同色相靠明度和饱和度分层，最容易协调，也最考验层次控制。",
        16..=45 => "邻近色柔和统一，适合表现氛围、渐变与同一材质。",
        46..=90 => "中差色有一定对比又不刺眼，是很实用的过渡组合。",
        91..=135 => "对比色醒目，注意让其中一个当主角、另一个当配角。",
        136..=165 => "接近互补，已经很强；建议降低其中一方的饱和度。",
        _ => "互补色对比最强，最忌 1:1 平铺，用 8:2 的面积比最稳。",
    };
    ColorRelation {
        delta_h: dh,
        delta_s: (ha.s - hb.s).abs(),
        delta_v: (ha.v - hb.v).abs(),
        relation: relation.into(),
        advice: advice.into(),
    }
}

/// 冷暖色阶的 HSV 辅助：把色相换算成「度 → 色」用于色带渲染
pub fn hue_band(hue: i32, sat: i32, val: i32) -> Rgb {
    Hsv::from_hsv(hue, sat, val).to_rgb()
}
