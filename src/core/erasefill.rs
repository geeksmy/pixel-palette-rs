// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 擦除修复（对应 Qt 版 `core/erasefill.cpp`）。
//!
//! 三种模式：
//!   • `Smooth`  — 推拉金字塔（push-pull）多尺度取样，适合大面积去水印/去文字；
//!   • `Nearest` — BFS 由边界向内扩散，边缘锐利，适合像素画补洞；
//!   • `Solid`   — 直接涂纯色。
//!
//! 遮罩约定：有 alpha 通道时 `alpha > 32` 为待填补，否则亮度 > 127 为待填补。
//!
//! 与 Qt 版的差异：Qt 内部用预乘 ARGB 做金字塔平均。这里用直通 RGBA，
//! 平均时按 alpha 加权。像素画的 alpha 基本只有 0/255 两档，两者结果一致，
//! 而无预乘的实现在 Rust 侧少一层来回换算。

use super::color::Rgb;
use super::image::Img;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EraseMode {
    Smooth,
    Nearest,
    Solid,
}

impl EraseMode {
    /// 全部模式，顺序与 Qt 版下拉框一致
    pub const ALL: &'static [EraseMode] = &[
        EraseMode::Smooth,
        EraseMode::Nearest,
        EraseMode::Solid,
    ];

    pub fn as_i32(&self) -> i32 {
        match self {
            EraseMode::Smooth => 0,
            EraseMode::Nearest => 1,
            EraseMode::Solid => 2,
        }
    }
    pub fn from_i32(v: i32) -> EraseMode {
        match v {
            1 => EraseMode::Nearest,
            2 => EraseMode::Solid,
            _ => EraseMode::Smooth,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            EraseMode::Smooth => "平滑填充",
            EraseMode::Nearest => "邻近取样",
            EraseMode::Solid => "纯色填充",
        }
    }
    pub fn desc(&self) -> &'static str {
        match self {
            EraseMode::Smooth => "多尺度推拉取样，过渡自然，适合大面积修补",
            EraseMode::Nearest => "取最近的已知像素，边缘锐利，适合硬边块面",
            EraseMode::Solid => "直接用指定颜色覆盖，适合清空或打底",
        }
    }
}

/// 8 邻域偏移 + 权重（对角略低）
const NB: [(i32, i32); 8] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];
const NB_W: [f32; 8] = [1.0, 1.0, 1.0, 1.0, 0.7071, 0.7071, 0.7071, 0.7071];

/// 把遮罩统一成 w*h 的 0/1 数组
fn build_mask(mask: &Img, w: u32, h: u32) -> Vec<u8> {
    let n = (w * h) as usize;
    let mut m = vec![0u8; n];
    if mask.width == 0 || mask.height == 0 {
        return m;
    }
    let mm = if mask.width != w || mask.height != h {
        mask.resize_nearest(w, h)
    } else {
        mask.clone()
    };

    if mm.has_alpha() {
        for i in 0..n {
            m[i] = if mm.data[i * 4 + 3] > 32 { 1 } else { 0 };
        }
    } else {
        for i in 0..n {
            let o = i * 4;
            let lum = (0.299 * mm.data[o] as f32
                + 0.587 * mm.data[o + 1] as f32
                + 0.114 * mm.data[o + 2] as f32) as i32;
            m[i] = if lum > 127 { 1 } else { 0 };
        }
    }
    m
}

/// 8 邻域膨胀若干轮
fn grow_mask(src: &[u8], w: i32, h: i32, radius: i32) -> Vec<u8> {
    let mut cur = src.to_vec();
    for _ in 0..radius {
        let mut next = cur.clone();
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if cur[i] != 0 {
                    continue;
                }
                let mut hit = false;
                for &(dx, dy) in NB.iter() {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    if cur[(ny * w + nx) as usize] != 0 {
                        hit = true;
                        break;
                    }
                }
                if hit {
                    next[i] = 1;
                }
            }
        }
        cur = next;
    }
    cur
}

#[inline]
fn put(px: &mut [[u8; 4]], i: usize, c: [u8; 4]) {
    px[i] = c;
}

/// 取 (x,y) 周围「已知」像素的加权均值
fn average_known(
    px: &[[u8; 4]],
    known: &[u8],
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Option<[u8; 4]> {
    let (mut ws, mut a, mut r, mut g, mut b) = (0f32, 0f32, 0f32, 0f32, 0f32);
    for (k, &(dx, dy)) in NB.iter().enumerate() {
        let (nx, ny) = (x + dx, y + dy);
        if nx < 0 || ny < 0 || nx >= w || ny >= h {
            continue;
        }
        let idx = (ny * w + nx) as usize;
        if known[idx] == 0 {
            continue;
        }
        let wt = NB_W[k];
        let v = px[idx];
        ws += wt;
        a += wt * v[3] as f32;
        r += wt * v[0] as f32;
        g += wt * v[1] as f32;
        b += wt * v[2] as f32;
    }
    if ws <= 0.0 {
        return None;
    }
    Some([
        (r / ws + 0.5) as u8,
        (g / ws + 0.5) as u8,
        (b / ws + 0.5) as u8,
        (a / ws + 0.5) as u8,
    ])
}

// ---------------------------------------------------------------------------
//  推拉金字塔
// ---------------------------------------------------------------------------

struct Level {
    w: i32,
    h: i32,
    /// 直通 RGBA
    px: Vec<[u8; 4]>,
    /// 0 = 未知，255 = 完全已知
    wt: Vec<u8>,
}

fn push_pull_fill(src: &Img, hole: &[u8]) -> Img {
    let w = src.width as i32;
    let h = src.height as i32;
    let n = (w * h) as usize;

    let mut levels: Vec<Level> = Vec::with_capacity(16);
    {
        let mut px = vec![[0u8; 4]; n];
        let mut wt = vec![0u8; n];
        let mut known_count = 0usize;
        for i in 0..n {
            if hole[i] != 0 {
                continue;
            }
            let o = i * 4;
            px[i] = [
                src.data[o],
                src.data[o + 1],
                src.data[o + 2],
                src.data[o + 3],
            ];
            wt[i] = 255;
            known_count += 1;
        }
        if known_count == 0 {
            return src.clone();
        }
        levels.push(Level { w, h, px, wt });
    }

    while levels.last().unwrap().w > 2 || levels.last().unwrap().h > 2 {
        let fine = levels.last().unwrap();
        let lw = (fine.w + 1) / 2;
        let lh = (fine.h + 1) / 2;
        let ln = (lw * lh) as usize;
        let mut px = vec![[0u8; 4]; ln];
        let mut wt = vec![0u8; ln];

        for y in 0..lh {
            for x in 0..lw {
                let (mut sw, mut sr, mut sg, mut sb, mut sa) = (0i32, 0i32, 0i32, 0i32, 0i32);
                for dy in 0..2 {
                    let sy = y * 2 + dy;
                    if sy >= fine.h {
                        continue;
                    }
                    for dx in 0..2 {
                        let sx = x * 2 + dx;
                        if sx >= fine.w {
                            continue;
                        }
                        let si = (sy * fine.w + sx) as usize;
                        let wv = fine.wt[si] as i32;
                        if wv == 0 {
                            continue;
                        }
                        let v = fine.px[si];
                        sw += wv;
                        sr += wv * v[0] as i32;
                        sg += wv * v[1] as i32;
                        sb += wv * v[2] as i32;
                        sa += wv * v[3] as i32;
                    }
                }
                if sw == 0 {
                    continue;
                }
                let i = (y * lw + x) as usize;
                px[i] = [
                    (sr / sw) as u8,
                    (sg / sw) as u8,
                    (sb / sw) as u8,
                    (sa / sw) as u8,
                ];
                wt[i] = (sw / 4).min(255) as u8;
            }
        }
        let (fw, fh) = (fine.w, fine.h);
        let _ = (fw, fh);
        levels.push(Level {
            w: lw,
            h: lh,
            px,
            wt,
        });
    }

    // 最粗一级仍有空洞时用已知像素均值兜底，避免向洞内插值发黑
    {
        let top = levels.last_mut().unwrap();
        let (mut sr, mut sg, mut sb, mut sa) = (0f64, 0f64, 0f64, 0f64);
        let mut cnt = 0usize;
        for i in 0..top.px.len() {
            if top.wt[i] == 0 {
                continue;
            }
            let v = top.px[i];
            sr += v[0] as f64;
            sg += v[1] as f64;
            sb += v[2] as f64;
            sa += v[3] as f64;
            cnt += 1;
        }
        if cnt == 0 {
            return src.clone();
        }
        let avg = [
            (sr / cnt as f64) as u8,
            (sg / cnt as f64) as u8,
            (sb / cnt as f64) as u8,
            (sa / cnt as f64) as u8,
        ];
        for i in 0..top.px.len() {
            if top.wt[i] == 0 {
                top.px[i] = avg;
            }
        }
    }

    // 自粗向细回填
    for li in (0..levels.len().saturating_sub(1)).rev() {
        let (cw, ch) = (levels[li + 1].w, levels[li + 1].h);
        let coarse_px = levels[li + 1].px.clone();
        let fine = &mut levels[li];
        for y in 0..fine.h {
            for x in 0..fine.w {
                let i = (y * fine.w + x) as usize;
                if fine.wt[i] == 255 {
                    continue;
                }
                let cx = (x as f64 + 0.5) * 0.5 - 0.5;
                let cy = (y as f64 + 0.5) * 0.5 - 0.5;
                let x0 = cx.floor() as i32;
                let y0 = cy.floor() as i32;
                let tx = cx - x0 as f64;
                let ty = cy - y0 as f64;

                let (mut sr, mut sg, mut sb, mut sa) = (0f64, 0f64, 0f64, 0f64);
                for dy in 0..2 {
                    let wy = if dy == 1 { ty } else { 1.0 - ty };
                    let sy = (y0 + dy).clamp(0, ch - 1);
                    for dx in 0..2 {
                        let wgt = (if dx == 1 { tx } else { 1.0 - tx }) * wy;
                        if wgt <= 0.0 {
                            continue;
                        }
                        let sx = (x0 + dx).clamp(0, cw - 1);
                        let v = coarse_px[(sy * cw + sx) as usize];
                        sr += wgt * v[0] as f64;
                        sg += wgt * v[1] as f64;
                        sb += wgt * v[2] as f64;
                        sa += wgt * v[3] as f64;
                    }
                }
                fine.px[i] = [
                    (sr + 0.5) as u8,
                    (sg + 0.5) as u8,
                    (sb + 0.5) as u8,
                    (sa + 0.5) as u8,
                ];
                fine.wt[i] = 255;
            }
        }
    }

    match_boundary_color(&mut levels[0], hole, w, h);

    let l0 = &levels[0];
    let mut out = vec![0u8; n * 4];
    for i in 0..n {
        out[i * 4] = l0.px[i][0];
        out[i * 4 + 1] = l0.px[i][1];
        out[i * 4 + 2] = l0.px[i][2];
        out[i * 4 + 3] = l0.px[i][3];
    }
    Img {
        width: w as u32,
        height: h as u32,
        data: out,
    }
}

// ---------------------------------------------------------------------------
//  边界色彩对齐
// ---------------------------------------------------------------------------

fn correct_region(
    level: &mut Level,
    hole: &[u8],
    w: i32,
    h: i32,
    bx0: i32,
    by0: i32,
    bx1: i32,
    by1: i32,
) {
    let mut hist = [[0i32; 256]; 3];
    let mut ring_count = 0i32;
    let mut inner_sum = [0f64; 3];
    let mut inner_count = 0i32;

    let sx0 = (bx0 - 1).max(0);
    let sy0 = (by0 - 1).max(0);
    let sx1 = (bx1 + 1).min(w - 1);
    let sy1 = (by1 + 1).min(h - 1);

    for y in sy0..=sy1 {
        for x in sx0..=sx1 {
            let i = (y * w + x) as usize;
            let is_hole = hole[i] != 0;
            let mut touches_hole = false;
            let mut touches_known = false;
            let nxs = [x - 1, x + 1, x, x];
            let nys = [y, y, y - 1, y + 1];
            for k in 0..4 {
                let (nx, ny) = (nxs[k], nys[k]);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                if hole[(ny * w + nx) as usize] != 0 {
                    touches_hole = true;
                } else {
                    touches_known = true;
                }
            }
            if !is_hole {
                if !touches_hole {
                    continue;
                }
                let v = level.px[i];
                hist[0][v[0] as usize] += 1;
                hist[1][v[1] as usize] += 1;
                hist[2][v[2] as usize] += 1;
                ring_count += 1;
            } else if touches_known {
                let v = level.px[i];
                inner_sum[0] += v[0] as f64;
                inner_sum[1] += v[1] as f64;
                inner_sum[2] += v[2] as f64;
                inner_count += 1;
            }
        }
    }
    if ring_count < 8 || inner_count == 0 {
        return;
    }

    let mut delta = [0i32; 3];
    for c in 0..3 {
        let mut acc = 0i32;
        let mut median = 0i32;
        for v in 0..256 {
            acc += hist[c][v];
            if acc * 2 >= ring_count {
                median = v as i32;
                break;
            }
        }
        let d = (median as f64 - inner_sum[c] / inner_count as f64).round() as i32;
        delta[c] = d.clamp(-32, 32);
    }
    if delta == [0, 0, 0] {
        return;
    }

    for y in by0..=by1 {
        for x in bx0..=bx1 {
            let i = (y * w + x) as usize;
            if hole[i] == 0 {
                continue;
            }
            let v = level.px[i];
            let a = v[3] as i32;
            level.px[i] = [
                (v[0] as i32 + delta[0]).clamp(0, a) as u8,
                (v[1] as i32 + delta[1]).clamp(0, a) as u8,
                (v[2] as i32 + delta[2]).clamp(0, a) as u8,
                v[3],
            ];
        }
    }
}

fn match_boundary_color(level: &mut Level, hole: &[u8], w: i32, h: i32) {
    let n = (w * h) as usize;
    let mut visited = vec![0u8; n];
    let mut stack: Vec<i32> = Vec::new();

    for sy in 0..h {
        for sx in 0..w {
            let si = (sy * w + sx) as usize;
            if hole[si] == 0 || visited[si] != 0 {
                continue;
            }
            stack.clear();
            stack.push(si as i32);
            visited[si] = 1;
            let (mut bx0, mut bx1, mut by0, mut by1) = (sx, sx, sy, sy);
            let mut q = 0usize;
            while q < stack.len() {
                let idx = stack[q];
                q += 1;
                let x = idx % w;
                let y = idx / w;
                bx0 = bx0.min(x);
                bx1 = bx1.max(x);
                by0 = by0.min(y);
                by1 = by1.max(y);
                let nxs = [x - 1, x + 1, x, x];
                let nys = [y, y, y - 1, y + 1];
                for k in 0..4 {
                    let (nx, ny) = (nxs[k], nys[k]);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let ni = (ny * w + nx) as usize;
                    if hole[ni] == 0 || visited[ni] != 0 {
                        continue;
                    }
                    visited[ni] = 1;
                    stack.push(ni as i32);
                }
            }
            if stack.len() < 16 {
                continue;
            }
            correct_region(level, hole, w, h, bx0, by0, bx1, by1);
        }
    }
}

// ---------------------------------------------------------------------------
//  邻近取样
// ---------------------------------------------------------------------------

fn nearest_fill(src: &Img, hole: &[u8]) -> Img {
    let w = src.width as i32;
    let h = src.height as i32;
    let n = (w * h) as usize;

    let mut px = vec![[0u8; 4]; n];
    for i in 0..n {
        let o = i * 4;
        px[i] = [
            src.data[o],
            src.data[o + 1],
            src.data[o + 2],
            src.data[o + 3],
        ];
    }
    let mut known = vec![0u8; n];
    let mut holes: Vec<i32> = Vec::with_capacity(n / 8);
    for i in 0..n {
        if hole[i] != 0 {
            holes.push(i as i32);
        } else {
            known[i] = 1;
        }
    }

    let mut queue: Vec<i32> = Vec::with_capacity(holes.len());
    for &idx in &holes {
        let x = idx % w;
        let y = idx / w;
        if let Some(v) = average_known(&px, &known, x, y, w, h) {
            px[idx as usize] = v;
            known[idx as usize] = 1;
            queue.push(idx);
        }
    }

    let mut head = 0usize;
    while head < queue.len() {
        let idx = queue[head];
        head += 1;
        let x = idx % w;
        let y = idx / w;
        let v = px[idx as usize];
        for &(dx, dy) in NB.iter() {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let ni = (ny * w + nx) as usize;
            if known[ni] != 0 {
                continue;
            }
            put(&mut px, ni, v);
            known[ni] = 1;
            queue.push(ni as i32);
        }
    }

    let mut out = vec![0u8; n * 4];
    for i in 0..n {
        out[i * 4] = px[i][0];
        out[i * 4 + 1] = px[i][1];
        out[i * 4 + 2] = px[i][2];
        out[i * 4 + 3] = px[i][3];
    }
    Img {
        width: w as u32,
        height: h as u32,
        data: out,
    }
}

// ---------------------------------------------------------------------------
//  对外入口
// ---------------------------------------------------------------------------

/// 对 `src` 应用擦除修复：`mask` 里被标为前景的区域会被填补或涂色。
pub fn apply(src: &Img, mask: &Img, mode: EraseMode, solid: Rgb) -> Img {
    let w = src.width;
    let h = src.height;
    if w == 0 || h == 0 {
        return src.clone();
    }
    let hole = build_mask(mask, w, h);
    if !hole.iter().any(|&b| b != 0) {
        return src.clone();
    }

    match mode {
        EraseMode::Solid => {
            let mut out = src.clone();
            for i in 0..(w * h) as usize {
                if hole[i] != 0 {
                    let o = i * 4;
                    out.data[o] = solid.r;
                    out.data[o + 1] = solid.g;
                    out.data[o + 2] = solid.b;
                    out.data[o + 3] = 255;
                }
            }
            out
        }
        // 膨胀 2px：覆盖笔刷/选区的抗锯齿边缘，避免边缘残留发暗
        EraseMode::Smooth => {
            let grown = grow_mask(&hole, w as i32, h as i32, 2);
            push_pull_fill(src, &grown)
        }
        EraseMode::Nearest => nearest_fill(src, &hole),
    }
}

/// 遮罩是否为空（对应 Qt 的 `isEmptyMask`）
pub fn is_empty_mask(mask: &Img, w: u32, h: u32) -> bool {
    if mask.width == 0 || mask.height == 0 {
        return true;
    }
    !build_mask(mask, w, h).iter().any(|&b| b != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_mode_paints_mask() {
        let src = Img::filled(4, 4, Rgb { r: 10, g: 20, b: 30 });
        // 遮罩默认全透明 = 不填补，把中间 2x2 涂成不透明即标记为待填补
        let mut mask = Img::filled(4, 4, Rgb { r: 0, g: 0, b: 0 });
        for i in (0..16).map(|i| i * 4 + 3) {
            mask.data[i] = 0;
        }
        for y in 1..3 {
            for x in 1..3 {
                mask.set(x, y, [255, 255, 255, 255]);
            }
        }
        let out = apply(&src, &mask, EraseMode::Solid, Rgb { r: 200, g: 0, b: 0 });
        assert_eq!(out.get(1, 1), [200, 0, 0, 255]);
        assert_eq!(out.get(0, 0), [10, 20, 30, 255]);
    }

    #[test]
    fn nearest_fills_from_border() {
        let mut src = Img::filled(5, 5, Rgb { r: 0, g: 0, b: 0 });
        // 画一圈蓝色边框，中间挖空
        for i in 0..5 {
            src.set(i, 0, [0, 0, 200, 255]);
            src.set(i, 4, [0, 0, 200, 255]);
            src.set(0, i, [0, 0, 200, 255]);
            src.set(4, i, [0, 0, 200, 255]);
        }
        let mut mask = Img::filled(5, 5, Rgb { r: 0, g: 0, b: 0 });
        for i in (0..25).map(|i| i * 4 + 3) {
            mask.data[i] = 0;
        }
        for y in 1..4 {
            for x in 1..4 {
                mask.set(x, y, [255, 255, 255, 255]);
            }
        }
        let out = apply(&src, &mask, EraseMode::Nearest, Rgb { r: 0, g: 0, b: 0 });
        for y in 1..4 {
            for x in 1..4 {
                assert_eq!(out.get(x, y), [0, 0, 200, 255]);
            }
        }
    }
}
