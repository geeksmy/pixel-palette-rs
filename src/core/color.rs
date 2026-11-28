// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 颜色基础类型与 HSV 换算。
//!
//! 语义刻意与 Qt 的 `QColor::getHsv()/fromHsv()` 对齐：
//! H 取 0..=359（无彩色时为 -1），S / V 取 0..=255。
//! 这样从 Qt 版本移植过来的算法可以逐行对照。

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hsv {
    /// 0..=359，无彩色时 -1
    pub h: i32,
    /// 0..=255
    pub s: i32,
    /// 0..=255
    pub v: i32,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }

    pub fn hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// 接受 `#RRGGBB` / `RRGGBB` / `#RGB` / `#AARRGGBB`
    pub fn from_hex(input: &str) -> Option<Rgb> {
        let mut s = input.trim().trim_start_matches('#').to_string();
        if s.len() == 3 {
            s = s.chars().flat_map(|c| [c, c]).collect();
        }
        if s.len() == 8 {
            // Qt 的 #AARRGGBB：丢掉 alpha
            s = s[2..].to_string();
        }
        if s.len() != 6 || !s.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let v = u32::from_str_radix(&s, 16).ok()?;
        Some(Rgb {
            r: ((v >> 16) & 0xFF) as u8,
            g: ((v >> 8) & 0xFF) as u8,
            b: (v & 0xFF) as u8,
        })
    }

    pub fn to_hsv(&self) -> Hsv {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let v = (max * 255.0).round() as i32;
        if delta.abs() < 1e-9 {
            return Hsv { h: -1, s: 0, v };
        }
        let s = ((delta / max) * 255.0).round() as i32;
        let mut h = if max == r {
            60.0 * (((g - b) / delta) % 6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        if h < 0.0 {
            h += 360.0;
        }
        Hsv {
            h: (h.round() as i32) % 360,
            s,
            v,
        }
    }

    /// ITU-R BT.601 亮度，与 Qt 版本的 luminance() 一致
    pub fn luminance(&self) -> f64 {
        0.299 * self.r as f64 + 0.587 * self.g as f64 + 0.114 * self.b as f64
    }

    pub fn dist2(&self, o: &Rgb) -> i32 {
        let dr = self.r as i32 - o.r as i32;
        let dg = self.g as i32 - o.g as i32;
        let db = self.b as i32 - o.b as i32;
        dr * dr + dg * dg + db * db
    }
}

impl Hsv {
    pub fn from_hsv(h: i32, s: i32, v: i32) -> Hsv {
        Hsv {
            h: if s <= 0 { -1 } else { ((h % 360) + 360) % 360 },
            s: s.clamp(0, 255),
            v: v.clamp(0, 255),
        }
    }

    pub fn to_rgb(&self) -> Rgb {
        let v = self.v.clamp(0, 255) as f64 / 255.0;
        let s = self.s.clamp(0, 255) as f64 / 255.0;
        if s <= 0.0 {
            let g = (v * 255.0).round() as u8;
            return Rgb::new(g, g, g);
        }
        let h = ((self.h % 360) + 360) as f64 % 360.0 / 60.0;
        let i = h.floor() as i32;
        let f = h - i as f64;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * f);
        let t = v * (1.0 - s * (1.0 - f));
        let (r, g, b) = match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        Rgb::new(
            (r * 255.0).round() as u8,
            (g * 255.0).round() as u8,
            (b * 255.0).round() as u8,
        )
    }
}

/// 色相环最短距离（0..=180）
pub fn hue_distance(a: i32, b: i32) -> i32 {
    let d = (a - b).abs() % 360;
    if d > 180 {
        360 - d
    } else {
        d
    }
}

/// 沿色相环偏移，结果归一化到 0..=359
pub fn shift_hue(base: &Rgb, offset: i32) -> Rgb {
    let hsv = base.to_hsv();
    let h = if hsv.h < 0 { 0 } else { hsv.h };
    Hsv::from_hsv(h + offset, hsv.s, hsv.v).to_rgb()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let c = Rgb::from_hex("#FF8C00").unwrap();
        assert_eq!(c, Rgb::new(255, 140, 0));
        assert_eq!(c.hex(), "#FF8C00");
    }

    #[test]
    fn hsv_roundtrip_within_one_step() {
        // H/S/V 都量化到整数（与 Qt 的 getHsv()/fromHsv() 一致），
        // 往返允许每通道 ±1 的舍入误差。
        for hex in ["#FF8C00", "#000000", "#FFFFFF", "#1D2B53", "#00E436"] {
            let c = Rgb::from_hex(hex).unwrap();
            let back = c.to_hsv().to_rgb();
            let d = |a: u8, b: u8| (a as i32 - b as i32).abs() <= 1;
            assert!(
                d(c.r, back.r) && d(c.g, back.g) && d(c.b, back.b),
                "{hex} -> {}",
                back.hex()
            );
        }
    }
}
