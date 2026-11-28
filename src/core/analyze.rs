// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 作品分析：像素画对比、调色板健康度、配色陷阱。
//! 对比部分对齐 Qt 版 `core/drawanalyzer.cpp`。

use serde::{Deserialize, Serialize};

use super::color::{hue_distance, Rgb};
use super::image::Img;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AnalyzeOptions {
    pub color_threshold: i32,
    pub value_threshold: f64,
}

impl Default for AnalyzeOptions {
    fn default() -> Self {
        AnalyzeOptions {
            color_threshold: 30,
            value_threshold: 10.0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DiffReport {
    pub total: usize,
    pub same: usize,
    pub extra: usize,
    pub missing: usize,
    pub color_off: usize,
    pub accuracy: f64,
    pub stars: i32,
    pub ref_centroid: (f64, f64),
    pub usr_centroid: (f64, f64),
    pub ref_value: f64,
    pub usr_value: f64,
    pub suggestions: Vec<String>,
    /// 四色差异图（base64 PNG）
    pub diff_image: String,
}

/// 把两张图对齐到同一尺寸后逐像素对比
pub fn analyze(user: &Img, reference: &Img, opts: AnalyzeOptions) -> DiffReport {
    let (w, h) = (reference.width.max(1), reference.height.max(1));
    let user = if user.width != w || user.height != h {
        user.resize_nearest(w, h)
    } else {
        user.clone()
    };

    let threshold_sq = opts.color_threshold * opts.color_threshold;
    let mut diff = Img::new(w, h);
    let (mut same, mut extra, mut missing, mut color_off) = (0usize, 0usize, 0usize, 0usize);
    let (mut ref_sx, mut ref_sy, mut usr_sx, mut usr_sy) = (0f64, 0f64, 0f64, 0f64);
    let (mut ref_sum, mut usr_sum) = (0f64, 0f64);
    let (mut ref_n, mut usr_n) = (0usize, 0usize);

    for y in 0..h {
        for x in 0..w {
            let r = reference.get(x, y);
            let u = user.get(x, y);
            let r_fg = r[3] >= 128;
            let u_fg = u[3] >= 128;

            if r_fg {
                ref_sx += x as f64;
                ref_sy += y as f64;
                ref_sum += 0.299 * r[0] as f64 + 0.587 * r[1] as f64 + 0.114 * r[2] as f64;
                ref_n += 1;
            }
            if u_fg {
                usr_sx += x as f64;
                usr_sy += y as f64;
                usr_sum += 0.299 * u[0] as f64 + 0.587 * u[1] as f64 + 0.114 * u[2] as f64;
                usr_n += 1;
            }

            match (r_fg, u_fg) {
                (true, true) => {
                    let d = Rgb::new(r[0], r[1], r[2]).dist2(&Rgb::new(u[0], u[1], u[2]));
                    if d <= threshold_sq {
                        same += 1;
                        diff.set(x, y, [255, 255, 255, 40]);
                    } else {
                        color_off += 1;
                        diff.set(x, y, [240, 200, 60, 220]);
                    }
                }
                (false, true) => {
                    extra += 1;
                    diff.set(x, y, [230, 80, 80, 220]);
                }
                (true, false) => {
                    missing += 1;
                    diff.set(x, y, [80, 130, 230, 220]);
                }
                (false, false) => {}
            }
        }
    }

    let total = same + extra + missing + color_off;
    let accuracy = if total == 0 {
        1.0
    } else {
        same as f64 / total as f64
    };

    let stars = if accuracy >= 0.95 {
        5
    } else if accuracy >= 0.90 {
        4
    } else if accuracy >= 0.80 {
        3
    } else if accuracy >= 0.70 {
        2
    } else {
        1
    };

    let centroid = |sx: f64, sy: f64, n: usize| -> (f64, f64) {
        if n == 0 {
            (0.0, 0.0)
        } else {
            (sx / n as f64, sy / n as f64)
        }
    };
    let rc = centroid(ref_sx, ref_sy, ref_n);
    let uc = centroid(usr_sx, usr_sy, usr_n);
    let ref_value = if ref_n == 0 { 0.0 } else { ref_sum / ref_n as f64 };
    let usr_value = if usr_n == 0 { 0.0 } else { usr_sum / usr_n as f64 };

    // 建议按权重排序
    let mut items: Vec<(f64, String)> = Vec::new();
    let offset_len = ((uc.0 - rc.0).powi(2) + (uc.1 - rc.1).powi(2)).sqrt();
    if offset_len >= opts.value_threshold {
        let dir = describe_direction(uc.0 - rc.0, uc.1 - rc.1);
        items.push((
            offset_len / 5.0,
            format!("整体轮廓偏向{dir}，重心偏离 {offset_len:.1} 像素。"),
        ));
    }
    if (usr_value - ref_value).abs() >= opts.value_threshold {
        let word = if usr_value > ref_value { "偏亮" } else { "偏暗" };
        items.push((
            (usr_value - ref_value).abs() / 50.0,
            format!("整体明度{word} {:.0}，先对齐明度再调颜色。", (usr_value - ref_value).abs()),
        ));
    }
    if missing > 0 {
        items.push((
            missing as f64 / 50.0,
            format!("有 {missing} 个像素漏画，多为边缘或细节。"),
        ));
    }
    if extra > 0 {
        items.push((
            extra as f64 / 50.0,
            format!("有 {extra} 个像素多画，注意别越出轮廓。"),
        ));
    }
    if color_off > 0 {
        let ratio = color_off as f64 / total.max(1) as f64;
        items.push((
            ratio * 3.0,
            format!("有 {color_off} 个像素颜色不对（占 {:.0}%），优先统一色相。", ratio * 100.0),
        ));
    }
    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let suggestions = if items.is_empty() {
        vec!["完美！没有明显偏差".to_string()]
    } else {
        items.into_iter().take(6).map(|(_, s)| s).collect()
    };

    DiffReport {
        total,
        same,
        extra,
        missing,
        color_off,
        accuracy: (accuracy * 1000.0).round() / 1000.0,
        stars,
        ref_centroid: rc,
        usr_centroid: uc,
        ref_value,
        usr_value,
        suggestions,
        diff_image: diff.to_png_base64().unwrap_or_default(),
    }
}

fn describe_direction(dx: f64, dy: f64) -> &'static str {
    let angle = dy.atan2(dx).to_degrees();
    match angle {
        a if (-22.5..22.5).contains(&a) => "右",
        a if (22.5..67.5).contains(&a) => "右下",
        a if (67.5..112.5).contains(&a) => "下",
        a if (112.5..157.5).contains(&a) => "左下",
        a if a >= 157.5 || a < -157.5 => "左",
        a if (-157.5..-112.5).contains(&a) => "左上",
        a if (-112.5..-67.5).contains(&a) => "上",
        _ => "右上",
    }
}

// ============================================================================
//  调色板健康度
// ============================================================================

#[derive(Clone, Debug, Serialize)]
pub struct PaletteHealth {
    pub score: i32,
    pub grade: String,
    pub count: usize,
    pub unique: usize,
    pub duplicate_pairs: Vec<(String, String)>,
    pub muddy_colors: Vec<String>,
    pub value_spread: i32,
    pub hue_spread: i32,
    pub issues: Vec<String>,
    pub tips: Vec<String>,
}

pub fn palette_health(colors: &[Rgb]) -> PaletteHealth {
    let count = colors.len();
    let mut unique = 0usize;
    for (i, c) in colors.iter().enumerate() {
        if !colors[..i].iter().any(|o| o == c) {
            unique += 1;
        }
    }

    let mut duplicates = Vec::new();
    for i in 0..colors.len() {
        for j in (i + 1)..colors.len() {
            if colors[i].dist2(&colors[j]) < 9 {
                duplicates.push((colors[i].hex(), colors[j].hex()));
            }
        }
    }

    // 发灰发脏：饱和度低且明度居中
    let muddy: Vec<String> = colors
        .iter()
        .filter(|c| {
            let h = c.to_hsv();
            (1..60).contains(&h.s) && h.v > 50 && h.v < 190
        })
        .map(|c| c.hex())
        .collect();

    let lums: Vec<i32> = colors.iter().map(|c| c.luminance() as i32).collect();
    let value_spread = match (lums.iter().min(), lums.iter().max()) {
        (Some(a), Some(b)) => b - a,
        _ => 0,
    };

    let hues: Vec<i32> = colors
        .iter()
        .map(|c| c.to_hsv().h)
        .filter(|h| *h >= 0)
        .collect();
    let hue_spread = {
        let mut max_gap = 0i32;
        for &a in &hues {
            for &b in &hues {
                let d = hue_distance(a, b);
                max_gap = max_gap.max(d);
            }
        }
        max_gap
    };

    let mut issues = Vec::new();
    let mut tips = Vec::new();
    if duplicates.len() > colors.len() / 10 && !duplicates.is_empty() {
        issues.push(format!("有 {} 组颜色几乎重合，占用调色板名额。", duplicates.len()));
        tips.push("删掉重复色，把名额留给中间调。".to_string());
    }
    if !muddy.is_empty() {
        issues.push(format!("{} 个颜色偏灰发脏（低饱和 + 中明度）。", muddy.len()));
        tips.push("脏色通常由补色互混产生，改成同色相压明度会干净很多。".to_string());
    }
    if value_spread < 120 {
        issues.push(format!("明度跨度只有 {value_spread}，画面容易糊成一片。"));
        tips.push("至少准备一深一浅两个极端值，拉开明度台阶。".to_string());
    }
    if colors.len() > 24 {
        issues.push(format!("{} 色偏多，小尺寸下很难控制。", colors.len()));
        tips.push("16–24 色是像素画比较舒服的区间。".to_string());
    }
    if colors.len() < 4 {
        issues.push("颜色少于 4 个，容易缺少层次。".to_string());
    }

    let mut score = 100i32;
    score -= (duplicates.len() as i32 * 4).min(20);
    score -= (muddy.len() as i32 * 5).min(20);
    if value_spread < 120 {
        score -= 20;
    }
    if colors.len() > 24 {
        score -= 10;
    }
    if colors.len() < 4 {
        score -= 10;
    }
    score = score.clamp(0, 100);

    let grade = match score {
        90..=100 => "A",
        75..=89 => "B",
        60..=74 => "C",
        40..=59 => "D",
        _ => "E",
    };

    if issues.is_empty() {
        tips.push("这份调色板结构健康，可以放心用。".into());
    }

    PaletteHealth {
        score,
        grade: grade.into(),
        count,
        unique,
        duplicate_pairs: duplicates,
        muddy_colors: muddy,
        value_spread,
        hue_spread,
        issues,
        tips,
    }
}

// ============================================================================
//  配色陷阱检测
// ============================================================================

#[derive(Clone, Debug, Serialize)]
pub struct ColorTrap {
    pub level: String,
    pub title: String,
    pub detail: String,
    pub colors: Vec<String>,
}

pub fn detect_traps(colors: &[Rgb]) -> Vec<ColorTrap> {
    let mut traps = Vec::new();

    // 1) 明度过于接近
    for i in 0..colors.len() {
        for j in (i + 1)..colors.len() {
            let dv = (colors[i].luminance() - colors[j].luminance()).abs() as i32;
            let dh = {
                let (a, b) = (colors[i].to_hsv(), colors[j].to_hsv());
                if a.h < 0 || b.h < 0 {
                    0
                } else {
                    hue_distance(a.h, b.h)
                }
            };
            if dh >= 40 && dv <= 12 {
                traps.push(ColorTrap {
                    level: "危险".into(),
                    title: "同明度对比色".into(),
                    detail: format!(
                        "两色色相相差 {dh}° 但明度只差 {dv}，缩到 16px 会糊成一块。建议把其中一个压暗 20 以上。"
                    ),
                    colors: vec![colors[i].hex(), colors[j].hex()],
                });
            }
            if dh <= 12 && dv <= 10 {
                traps.push(ColorTrap {
                    level: "注意".into(),
                    title: "同色相弱对比".into(),
                    detail: format!("色相和明度都接近（ΔH {dh}°，ΔV {dv}），几乎分不出层次。"),
                    colors: vec![colors[i].hex(), colors[j].hex()],
                });
            }
        }
    }

    // 2) 高饱和撞色
    let hot: Vec<&Rgb> = colors
        .iter()
        .filter(|c| {
            let h = c.to_hsv();
            h.s > 200 && h.v > 200
        })
        .collect();
    if hot.len() >= 3 {
        traps.push(ColorTrap {
            level: "注意".into(),
            title: "高饱和色过多".into(),
            detail: format!(
                "有 {} 个高饱和高亮色（S>200 且 V>200），同时出现会互相抢戏。留一个当主角即可。",
                hot.len()
            ),
            colors: hot.iter().map(|c| c.hex()).collect(),
        });
    }

    // 3) 纯黑纯白
    let has_pure_black = colors.iter().any(|c| c.r == 0 && c.g == 0 && c.b == 0);
    let has_pure_white = colors.iter().any(|c| c.r == 255 && c.g == 255 && c.b == 255);
    if has_pure_black || has_pure_white {
        traps.push(ColorTrap {
            level: "提示".into(),
            title: "纯黑 / 纯白".into(),
            detail: "纯黑纯白会吃掉色相，像素画里通常用带一点倾向的深色和浅色代替。".into(),
            colors: colors
                .iter()
                .filter(|c| (c.r == 0 && c.g == 0 && c.b == 0) || (c.r == 255 && c.g == 255 && c.b == 255))
                .map(|c| c.hex())
                .collect(),
        });
    }

    // 4) 色数过少
    if colors.len() < 4 {
        traps.push(ColorTrap {
            level: "注意".into(),
            title: "色数不足以表达层次".into(),
            detail: format!("当前只有 {} 色，暗部与高光很难同时交代。", colors.len()),
            colors: colors.iter().map(|c| c.hex()).collect(),
        });
    }

    traps
}
