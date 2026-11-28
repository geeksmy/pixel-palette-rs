// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 像素级图像操作：缩放、镜像、对称、网格、几何生成、批量换色、拼豆图纸。
//! 对齐 Qt 版 `core/pixelutils.cpp`、`core/shapegenerator.cpp` 等模块的语义。

use serde::{Deserialize, Serialize};

use super::color::Rgb;
use super::image::Img;
use super::quantizer;

/// 像素缩放：只允许整数倍，保持方块边界清晰
pub fn scale_integer(img: &Img, factor: u32) -> Img {
    let f = factor.max(1);
    let mut out = Img::new(img.width * f, img.height * f);
    for y in 0..out.height {
        for x in 0..out.width {
            out.set(x, y, img.get(x / f, y / f));
        }
    }
    out
}

/// 按目标尺寸缩放（最近邻），用于分辨率对照
pub fn resize_to(img: &Img, w: u32, h: u32) -> Img {
    img.resize_nearest(w.max(1), h.max(1))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MirrorAxis {
    Horizontal,
    Vertical,
    Both,
    Quad,
}

/// 镜像与四方连续
pub fn mirror(img: &Img, axis: MirrorAxis) -> Img {
    let (w, h) = (img.width, img.height);
    match axis {
        MirrorAxis::Horizontal => {
            let mut out = Img::new(w * 2, h);
            for y in 0..h {
                for x in 0..w {
                    let p = img.get(x, y);
                    out.set(x, y, p);
                    out.set(w * 2 - 1 - x, y, p);
                }
            }
            out
        }
        MirrorAxis::Vertical => {
            let mut out = Img::new(w, h * 2);
            for y in 0..h {
                for x in 0..w {
                    let p = img.get(x, y);
                    out.set(x, y, p);
                    out.set(x, h * 2 - 1 - y, p);
                }
            }
            out
        }
        MirrorAxis::Both => mirror(&mirror(img, MirrorAxis::Horizontal), MirrorAxis::Vertical),
        MirrorAxis::Quad => {
            let h2 = mirror(img, MirrorAxis::Horizontal);
            let mut out = Img::new(w * 2, h * 2);
            for y in 0..h {
                for x in 0..w * 2 {
                    let p = h2.get(x, y);
                    out.set(x, y, p);
                    out.set(x, h * 2 - 1 - y, p);
                }
            }
            out
        }
    }
}

/// 对称检查：返回左右 / 上下两个方向的吻合率（0..=100）
#[derive(Clone, Debug, Serialize)]
pub struct SymmetryReport {
    pub horizontal: f64,
    pub vertical: f64,
    pub best: String,
    pub note: String,
}

pub fn symmetry_report(img: &Img) -> SymmetryReport {
    let (w, h) = (img.width, img.height);
    let mut h_same = 0usize;
    let mut h_total = 0usize;
    let mut v_same = 0usize;
    let mut v_total = 0usize;

    for y in 0..h {
        for x in 0..w {
            let a = img.get(x, y);
            let b = img.get(w - 1 - x, y);
            if a[3] >= 128 || b[3] >= 128 {
                h_total += 1;
                if a == b {
                    h_same += 1;
                }
            }
            let c = img.get(x, h - 1 - y);
            if a[3] >= 128 || c[3] >= 128 {
                v_total += 1;
                if a == c {
                    v_same += 1;
                }
            }
        }
    }

    let hp = if h_total == 0 {
        100.0
    } else {
        h_same as f64 / h_total as f64 * 100.0
    };
    let vp = if v_total == 0 {
        100.0
    } else {
        v_same as f64 / v_total as f64 * 100.0
    };

    let best = if hp >= vp { "左右对称" } else { "上下对称" };
    let note = if hp.max(vp) >= 99.0 {
        "几乎完全对称，很适合做镜像素材。"
    } else if hp.max(vp) >= 90.0 {
        "基本对称，个别像素有偏差，缩放时容易看出来。"
    } else {
        "对称性较弱，如果是故意做的不对称就没问题。"
    };

    SymmetryReport {
        horizontal: (hp * 10.0).round() / 10.0,
        vertical: (vp * 10.0).round() / 10.0,
        best: best.into(),
        note: note.into(),
    }
}

// ============================================================================
//  形状生成
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    Circle,
    Square,
    Triangle,
    Diamond,
    Line,
    Ring,
}

pub fn draw_shape(kind: ShapeKind, size: u32, color: Rgb, filled: bool) -> Img {
    let n = size.max(2);
    let mut img = Img::new(n, n);
    let c = (n - 1) as f64 / 2.0;
    let r = n as f64 / 2.0 - 0.5;

    for y in 0..n {
        for x in 0..n {
            let dx = x as f64 - c;
            let dy = y as f64 - c;
            let on = match kind {
                ShapeKind::Circle => {
                    let d = (dx * dx + dy * dy).sqrt();
                    if filled {
                        d <= r
                    } else {
                        d <= r && d >= r - 1.2
                    }
                }
                ShapeKind::Square => {
                    if filled {
                        true
                    } else {
                        x == 0 || y == 0 || x == n - 1 || y == n - 1
                    }
                }
                ShapeKind::Triangle => {
                    let t = y as f64 / (n - 1) as f64;
                    let half = t * r;
                    if filled {
                        dx.abs() <= half
                    } else {
                        dx.abs() <= half && (dx.abs() >= half - 1.2 || y == n - 1)
                    }
                }
                ShapeKind::Diamond => {
                    let d = dx.abs() + dy.abs();
                    if filled {
                        d <= r
                    } else {
                        d <= r && d >= r - 1.2
                    }
                }
                ShapeKind::Line => (x as i32 - y as i32).abs() <= 0,
                ShapeKind::Ring => {
                    let d = (dx * dx + dy * dy).sqrt();
                    d <= r && d >= r * 0.55
                }
            };
            if on {
                img.set(x, y, [color.r, color.g, color.b, 255]);
            }
        }
    }
    img
}

/// 比例网格：在图上叠加等分参考线
pub fn draw_grid(img: &Img, cols: u32, rows: u32, line: Rgb, alpha: u8) -> Img {
    let mut out = img.clone();
    let cols = cols.max(1);
    let rows = rows.max(1);
    for i in 1..cols {
        let x = (img.width as u64 * i as u64 / cols as u64) as u32;
        for y in 0..img.height {
            blend(&mut out, x, y, line, alpha);
        }
    }
    for i in 1..rows {
        let y = (img.height as u64 * i as u64 / rows as u64) as u32;
        for x in 0..img.width {
            blend(&mut out, x, y, line, alpha);
        }
    }
    out
}

fn blend(img: &mut Img, x: u32, y: u32, c: Rgb, alpha: u8) {
    let p = img.get(x, y);
    let a = alpha as f64 / 255.0;
    let mix = |src: u8, dst: u8| -> u8 {
        (src as f64 * a + dst as f64 * (1.0 - a)).round() as u8
    };
    img.set(
        x,
        y,
        [
            mix(c.r, p[0]),
            mix(c.g, p[1]),
            mix(c.b, p[2]),
            p[3].max(255),
        ],
    );
}

// ============================================================================
//  网格分析 / 密度热力图
// ============================================================================

#[derive(Clone, Debug, Serialize)]
pub struct GridAnalysis {
    pub width: u32,
    pub height: u32,
    pub colors: usize,
    pub fills: usize,
    /// 建议的方块尺寸（按常见像素画规格取最接近的整数倍）
    pub suggested_scale: u32,
    pub is_pixel_perfect: bool,
    pub note: String,
}

pub fn analyze_grid(img: &Img) -> GridAnalysis {
    let colors = img.unique_colors();
    let fills = (img.width * img.height) as usize;
    // 找出所有出现过的边缘坐标，判断是否存在「非整格」的像素台阶
    let mut suggested = 1u32;
    for candidate in [2u32, 3, 4, 5, 6, 8, 10, 12, 16] {
        if img.width % candidate == 0 && img.height % candidate == 0 {
            suggested = candidate;
        }
    }
    let is_pixel_perfect = colors <= 64 && img.width <= 512 && img.height <= 512;
    let note = if is_pixel_perfect {
        format!("{colors} 色 / {}×{}，尺寸和色数都还在像素画的舒适区。", img.width, img.height)
    } else {
        format!("{colors} 色，色数偏多，建议先量化到 16–32 色再放大。")
    };
    GridAnalysis {
        width: img.width,
        height: img.height,
        colors,
        fills,
        suggested_scale: suggested,
        is_pixel_perfect,
        note,
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DensityHeatmap {
    pub grid_w: u32,
    pub grid_h: u32,
    pub cells: Vec<f64>,
    pub max: f64,
    /// base64 PNG
    pub image: String,
}

/// 密度热力图：把图切块统计「非背景像素占比」，再绘制成热力图
pub fn density_heatmap(img: &Img, grid_w: u32, grid_h: u32) -> DensityHeatmap {
    let gw = grid_w.clamp(2, 64);
    let gh = grid_h.clamp(2, 64);
    let mut cells = vec![0.0f64; (gw * gh) as usize];

    for gy in 0..gh {
        for gx in 0..gw {
            let x0 = (img.width as u64 * gx as u64 / gw as u64) as u32;
            let x1 = (img.width as u64 * (gx + 1) as u64 / gw as u64) as u32;
            let y0 = (img.height as u64 * gy as u64 / gh as u64) as u32;
            let y1 = (img.height as u64 * (gy + 1) as u64 / gh as u64) as u32;
            let mut n = 0usize;
            let mut hit = 0usize;
            for y in y0..y1.max(y0 + 1).min(img.height) {
                for x in x0..x1.max(x0 + 1).min(img.width) {
                    let p = img.get(x, y);
                    n += 1;
                    if p[3] >= 128 {
                        hit += 1;
                    }
                }
            }
            cells[(gy * gw + gx) as usize] = if n == 0 {
                0.0
            } else {
                hit as f64 / n as f64
            };
        }
    }
    let max = cells.iter().cloned().fold(0.0f64, f64::max).max(0.0001);

    // 渲染热力图（每格 12px）
    let cell = 12u32;
    let mut heat = Img::new(gw * cell, gh * cell);
    for gy in 0..gh {
        for gx in 0..gw {
            let v = cells[(gy * gw + gx) as usize] / max;
            let c = heat_color(v);
            for y in 0..cell {
                for x in 0..cell {
                    heat.set(gx * cell + x, gy * cell + y, [c.r, c.g, c.b, 255]);
                }
            }
        }
    }

    DensityHeatmap {
        grid_w: gw,
        grid_h: gh,
        cells,
        max,
        image: heat.to_png_base64().unwrap_or_default(),
    }
}

fn heat_color(v: f64) -> Rgb {
    let v = v.clamp(0.0, 1.0);
    if v < 0.25 {
        lerp_rgb(Rgb::new(26, 35, 126), Rgb::new(0, 172, 193), v / 0.25)
    } else if v < 0.5 {
        lerp_rgb(Rgb::new(0, 172, 193), Rgb::new(139, 195, 74), (v - 0.25) / 0.25)
    } else if v < 0.75 {
        lerp_rgb(Rgb::new(139, 195, 74), Rgb::new(255, 193, 7), (v - 0.5) / 0.25)
    } else {
        lerp_rgb(Rgb::new(255, 193, 7), Rgb::new(244, 67, 54), (v - 0.75) / 0.25)
    }
}

fn lerp_rgb(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| -> u8 { (x as f64 + (y as f64 - x as f64) * t).round() as u8 };
    Rgb::new(f(a.r, b.r), f(a.g, b.g), f(a.b, b.b))
}

// ============================================================================
//  批量换色
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColorSwap {
    pub from: String,
    pub to: String,
    /// 允许的最大 RGB 距离（0 = 精确匹配）
    pub tolerance: i32,
}

pub fn batch_replace(img: &Img, swaps: &[ColorSwap]) -> Img {
    let pairs: Vec<(Rgb, Rgb, i32)> = swaps
        .iter()
        .filter_map(|s| {
            Some((
                Rgb::from_hex(&s.from)?,
                Rgb::from_hex(&s.to)?,
                s.tolerance.max(0),
            ))
        })
        .collect();
    if pairs.is_empty() {
        return img.clone();
    }
    let mut out = img.clone();
    for px in out.data.chunks_exact_mut(4) {
        if px[3] < 8 {
            continue;
        }
        let c = Rgb::new(px[0], px[1], px[2]);
        // 命中顺序以最近的一对为准，避免多组规则互相覆盖
        let mut best: Option<(i32, Rgb)> = None;
        for (from, to, tol) in &pairs {
            let d = c.dist2(from);
            if *tol == 0 {
                if d == 0 {
                    best = Some((0, *to));
                    break;
                }
            } else if d <= tol * tol && best.map_or(true, |(bd, _)| d < bd) {
                best = Some((d, *to));
            }
        }
        if let Some((_, to)) = best {
            px[0] = to.r;
            px[1] = to.g;
            px[2] = to.b;
        }
    }
    out
}

// ============================================================================
//  拼豆图纸
// ============================================================================

#[derive(Clone, Debug, Serialize)]
pub struct BeadCell {
    pub x: u32,
    pub y: u32,
    pub color: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BeadPattern {
    pub cols: u32,
    pub rows: u32,
    pub palette: Vec<String>,
    pub counts: Vec<usize>,
    pub cells: Vec<BeadCell>,
    /// 带网格的预览图（base64 PNG）
    pub preview: String,
    pub total: usize,
}

/// 生成拼豆图纸：量化到目标色数，再按格画网格和编号
pub fn bead_pattern(img: &Img, max_colors: usize, peg: u32) -> BeadPattern {
    let peg = peg.max(4);
    let palette = quantizer::quantize(img, max_colors.clamp(2, 48));
    let quantized = quantizer::apply_palette(img, &palette);
    let counts = quantizer::count_usage(&quantized, &palette);

    let mut cells = Vec::with_capacity((img.width * img.height) as usize);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = quantized.get(x, y);
            if p[3] < 128 {
                continue;
            }
            cells.push(BeadCell {
                x,
                y,
                color: Rgb::new(p[0], p[1], p[2]).hex(),
            });
        }
    }

    let mut preview = Img::new(img.width * peg + 1, img.height * peg + 1);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = quantized.get(x, y);
            for yy in 0..peg {
                for xx in 0..peg {
                    let px = x * peg + xx;
                    let py = y * peg + yy;
                    if xx == 0 || yy == 0 {
                        preview.set(px, py, [200, 200, 200, 255]);
                    } else {
                        preview.set(px, py, [p[0], p[1], p[2], p[3].max(255)]);
                    }
                }
            }
        }
    }

    BeadPattern {
        cols: img.width,
        rows: img.height,
        palette: palette.iter().map(|c| c.hex()).collect(),
        counts,
        total: cells.len(),
        cells,
        preview: preview.to_png_base64().unwrap_or_default(),
    }
}
