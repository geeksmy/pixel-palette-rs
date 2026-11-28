// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 精灵表布局识别与切帧。
//!
//! 对齐 Qt 版 `core/spritesheetlayout.cpp`：有 alpha 时按全透明行列切，
//! 无 alpha 时用四角众数色做背景并给三通道容差。

use serde::{Deserialize, Serialize};

use super::color::Rgb;
use super::image::Img;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SpriteSheetLayout {
    pub cols: u32,
    pub rows: u32,
    pub spacing_x: u32,
    pub spacing_y: u32,
    pub margin_x: u32,
    pub margin_y: u32,
}

impl Default for SpriteSheetLayout {
    fn default() -> Self {
        SpriteSheetLayout {
            cols: 1,
            rows: 1,
            spacing_x: 0,
            spacing_y: 0,
            margin_x: 0,
            margin_y: 0,
        }
    }
}

impl SpriteSheetLayout {
    pub fn frame_size(&self, sheet: (u32, u32)) -> (u32, u32) {
        let cols = self.cols.max(1);
        let rows = self.rows.max(1);
        let w = sheet
            .0
            .saturating_sub(self.margin_x * 2 + self.spacing_x * (cols - 1))
            / cols;
        let h = sheet
            .1
            .saturating_sub(self.margin_y * 2 + self.spacing_y * (rows - 1))
            / rows;
        (w.max(1), h.max(1))
    }

    pub fn frame_rect(&self, index: u32, sheet: (u32, u32)) -> (u32, u32, u32, u32) {
        let (fw, fh) = self.frame_size(sheet);
        let cols = self.cols.max(1);
        let col = index % cols;
        let row = index / cols;
        (
            self.margin_x + col * (fw + self.spacing_x),
            self.margin_y + row * (fh + self.spacing_y),
            fw,
            fh,
        )
    }

    pub fn frame_count(&self) -> u32 {
        self.cols.max(1) * self.rows.max(1)
    }

    /// 把所有帧切出来
    pub fn frames(&self, sheet: &Img) -> Vec<Img> {
        let size = (sheet.width, sheet.height);
        let mut out = Vec::with_capacity(self.frame_count() as usize);
        for i in 0..self.frame_count() {
            let (x, y, w, h) = self.frame_rect(i, size);
            let mut f = Img::new(w, h);
            for yy in 0..h {
                for xx in 0..w {
                    let sx = x + xx;
                    let sy = y + yy;
                    if sx < sheet.width && sy < sheet.height {
                        f.set(xx, yy, sheet.get(sx, sy));
                    }
                }
            }
            out.push(f);
        }
        out
    }

    /// 自动识别布局；失败时返回 1×1
    pub fn detect(sheet: &Img) -> SpriteSheetLayout {
        if sheet.width < 2 || sheet.height < 2 {
            return SpriteSheetLayout::default();
        }

        let has_alpha = sheet.has_alpha();
        let bg = if has_alpha {
            None
        } else {
            Some(corner_mode_color(sheet))
        };

        let is_bg = |p: [u8; 4]| -> bool {
            match &bg {
                None => p[3] < 8,
                Some(c) => {
                    (p[0] as i32 - c.r as i32).abs() <= 6
                        && (p[1] as i32 - c.g as i32).abs() <= 6
                        && (p[2] as i32 - c.b as i32).abs() <= 6
                }
            }
        };

        // 列方向：某列含有非背景像素即视为内容列
        let mut col_has = vec![false; sheet.width as usize];
        let mut row_has = vec![false; sheet.height as usize];
        for y in 0..sheet.height {
            for x in 0..sheet.width {
                if !is_bg(sheet.get(x, y)) {
                    col_has[x as usize] = true;
                    row_has[y as usize] = true;
                }
            }
        }

        let col_bands = bands(&col_has);
        let row_bands = bands(&row_has);

        let (cols, margin_x, spacing_x) = match col_bands.len() {
            0 => return SpriteSheetLayout::default(),
            1 => (1u32, 0u32, 0u32),
            n => {
                let start = col_bands[0].0;
                let gap = col_bands[1].0.saturating_sub(col_bands[0].1);
                (n as u32, start, gap)
            }
        };
        let (rows, margin_y, spacing_y) = match row_bands.len() {
            0 => return SpriteSheetLayout::default(),
            1 => (1u32, 0u32, 0u32),
            n => {
                let start = row_bands[0].0;
                let gap = row_bands[1].0.saturating_sub(row_bands[0].1);
                (n as u32, start, gap)
            }
        };

        if cols == 1 && rows == 1 {
            return SpriteSheetLayout::default();
        }

        let layout = SpriteSheetLayout {
            cols,
            rows,
            spacing_x,
            spacing_y,
            margin_x,
            margin_y,
        };

        // 自校验：首帧与末帧都必须落在图内
        let size = (sheet.width, sheet.height);
        let (fx, fy, fw, fh) = layout.frame_rect(0, size);
        let (lx, ly, lw, lh) = layout.frame_rect(layout.frame_count() - 1, size);
        if fw == 0
            || fh == 0
            || fx + fw > sheet.width
            || fy + fh > sheet.height
            || lx + lw > sheet.width
            || ly + lh > sheet.height
        {
            return SpriteSheetLayout::default();
        }
        layout
    }
}

/// 把布尔序列里的连续 true 段合并成 (start, end) 区间
fn bands(flags: &[bool]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut start: Option<u32> = None;
    for (i, &f) in flags.iter().enumerate() {
        match (f, start) {
            (true, None) => start = Some(i as u32),
            (false, Some(s)) => {
                out.push((s, i as u32));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, flags.len() as u32));
    }
    out
}

/// 四角出现次数最多的颜色（无 alpha 图当作背景色）
fn corner_mode_color(img: &Img) -> Rgb {
    let pts = [
        (0, 0),
        (img.width - 1, 0),
        (0, img.height - 1),
        (img.width - 1, img.height - 1),
    ];
    let colors: Vec<Rgb> = pts.iter().map(|&(x, y)| img.rgb(x, y)).collect();
    colors
        .iter()
        .max_by_key(|c| colors.iter().filter(|o| *o == *c).count())
        .copied()
        .unwrap_or(Rgb::new(0, 0, 0))
}
