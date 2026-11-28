// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 配色规则（色相环）与冷暖色阶生成。
//! 算法与 Qt 版 `core/colorschememanager.cpp` 保持一致。

use serde::{Deserialize, Serialize};

use super::color::{Hsv, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HarmonyRule {
    Complementary,
    Triadic,
    Analogous,
    SplitComplementary,
    Tetradic,
    Monochromatic,
    Rectangle,
    DoubleSplit,
}

impl HarmonyRule {
    /// 全部规则，顺序与 Qt 版下拉框一致
    pub const ALL: &'static [HarmonyRule] = &[
        HarmonyRule::Complementary,
        HarmonyRule::Triadic,
        HarmonyRule::Analogous,
        HarmonyRule::SplitComplementary,
        HarmonyRule::Tetradic,
        HarmonyRule::Monochromatic,
        HarmonyRule::Rectangle,
        HarmonyRule::DoubleSplit,
    ];

    /// 稳定的字符串 id（前后端 + 落盘共用）
    pub fn as_str(&self) -> &'static str {
        match self {
            HarmonyRule::Complementary => "complementary",
            HarmonyRule::Triadic => "triadic",
            HarmonyRule::Analogous => "analogous",
            HarmonyRule::SplitComplementary => "split_complementary",
            HarmonyRule::Tetradic => "tetradic",
            HarmonyRule::Monochromatic => "monochromatic",
            HarmonyRule::Rectangle => "rectangle",
            HarmonyRule::DoubleSplit => "double_split",
        }
    }

    pub fn from_str(s: &str) -> HarmonyRule {
        match s {
            "triadic" => HarmonyRule::Triadic,
            "analogous" => HarmonyRule::Analogous,
            "split_complementary" => HarmonyRule::SplitComplementary,
            "tetradic" => HarmonyRule::Tetradic,
            "monochromatic" => HarmonyRule::Monochromatic,
            "rectangle" => HarmonyRule::Rectangle,
            "double_split" => HarmonyRule::DoubleSplit,
            _ => HarmonyRule::Complementary,
        }
    }

    fn angles(&self) -> &'static [i32] {
        match self {
            HarmonyRule::Complementary => &[0, 180],
            HarmonyRule::Triadic => &[0, 120, 240],
            HarmonyRule::Analogous => &[0, 30, 330],
            HarmonyRule::SplitComplementary => &[0, 150, 210],
            HarmonyRule::Tetradic => &[0, 90, 180, 270],
            HarmonyRule::Monochromatic => &[0, 0, 0, 0, 0],
            HarmonyRule::Rectangle => &[0, 60, 180, 240],
            HarmonyRule::DoubleSplit => &[0, 30, 180, 210],
        }
    }

    pub fn labels(&self) -> &'static [&'static str] {
        match self {
            HarmonyRule::Complementary => &["Base Color", "Complement"],
            HarmonyRule::Triadic => &["Base Color", "Triad 2", "Triad 3"],
            HarmonyRule::Analogous => &["Base Color", "Light Neighbor", "Dark Neighbor"],
            HarmonyRule::SplitComplementary => &["Base Color", "Split A", "Split B"],
            HarmonyRule::Tetradic => &["Base Color", "Square 2", "Complement", "Square 4"],
            HarmonyRule::Rectangle => &["Base Color", "Rect 2", "Complement", "Rect 4"],
            HarmonyRule::DoubleSplit => &["Base Color", "Neighbor A", "Complement", "Neighbor B"],
            HarmonyRule::Monochromatic => &[
                "Base Color",
                "Shadow 2",
                "Shadow 1",
                "Highlight 1",
                "Highlight 2",
            ],
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            HarmonyRule::Complementary => "互补色",
            HarmonyRule::Triadic => "三色",
            HarmonyRule::Analogous => "邻近色",
            HarmonyRule::SplitComplementary => "分裂互补",
            HarmonyRule::Tetradic => "四色",
            HarmonyRule::Monochromatic => "单色",
            HarmonyRule::Rectangle => "矩形四色",
            HarmonyRule::DoubleSplit => "双重分裂互补",
        }
    }

    pub fn note(&self) -> &'static str {
        match self {
            HarmonyRule::Complementary => "180° 对位，对比最强；主色定调，互补色只做点缀。",
            HarmonyRule::Triadic => "120° 等距，三个颜色轮流当主角，画面最平衡。",
            HarmonyRule::Analogous => "±30° 邻近色，柔和统一，适合氛围与渐变。",
            HarmonyRule::SplitComplementary => "150°/210°，保留对比又比纯互补温和。",
            HarmonyRule::Tetradic => "90° 等距，颜色最多，必须靠明暗拉开主次。",
            HarmonyRule::Monochromatic => "同一色相，只靠明度 / 饱和度分层——像素画最稳的阴影方案。",
            HarmonyRule::Rectangle => "60°/180°/240°，响亮又有秩序，适合角色配色。",
            HarmonyRule::DoubleSplit => "30°/180°/210°，两组邻近色夹一个互补色。",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Swatch {
    pub label: String,
    pub hex: String,
}

pub fn generate_palette(base: &Rgb, rule: HarmonyRule) -> Vec<Swatch> {
    let labels = rule.labels();
    let hsv = base.to_hsv();

    if rule == HarmonyRule::Monochromatic {
        let mut out = vec![Swatch {
            label: labels[0].to_string(),
            hex: base.hex(),
        }];
        // (vOffset, sOffset)
        let steps = [(-90, -25), (-45, -10), (45, 8), (85, 15)];
        for (i, (dv, ds)) in steps.iter().enumerate() {
            let c = Hsv::from_hsv(hsv.h, hsv.s + ds, hsv.v + dv).to_rgb();
            out.push(Swatch {
                label: labels.get(i + 1).unwrap_or(&"Variation").to_string(),
                hex: c.hex(),
            });
        }
        return out;
    }

    let mut out = vec![Swatch {
        label: labels[0].to_string(),
        hex: base.hex(),
    }];

    for (i, angle) in rule.angles().iter().enumerate().skip(1) {
        let mut s = hsv.s;
        let mut v = hsv.v;
        match *angle {
            330 | 210 => {
                s = (s - 30).max(0);
                v = (v - 30).max(0);
            }
            30 | 150 => {
                v = (v + 30).min(255);
            }
            _ => {}
        }
        let h = if hsv.h < 0 { 0 } else { hsv.h };
        let c = Hsv::from_hsv(h + angle, s, v).to_rgb();
        out.push(Swatch {
            label: labels.get(i).unwrap_or(&"Variation").to_string(),
            hex: c.hex(),
        });
    }
    out
}

#[derive(Clone, Debug, Serialize)]
pub struct ShadingStop {
    pub label: String,
    pub hex: String,
    pub v: i32,
}

/// 冷暖色阶：`end_color` 为 None 时是单色冷暖模式，否则是 HSV 线性渐变。
pub fn generate_shading_ramp(
    base: &Rgb,
    steps: i32,
    end_color: Option<Rgb>,
    strength: f64,
) -> Vec<ShadingStop> {
    let mut steps = steps.max(3);
    if steps % 2 == 0 {
        steps += 1;
    }
    let strength = strength.clamp(0.0, 1.0);
    let hsv = base.to_hsv();
    let (h, s, v) = (if hsv.h < 0 { 0 } else { hsv.h }, hsv.s, hsv.v);
    let mut out = Vec::with_capacity(steps as usize);

    if let Some(end) = end_color {
        let e = end.to_hsv();
        let eh = if e.h < 0 { h } else { e.h };
        let mut dh = eh - h;
        if dh > 180 {
            dh -= 360;
        }
        if dh < -180 {
            dh += 360;
        }
        for i in 0..steps {
            let t = if steps == 1 {
                0.0
            } else {
                i as f64 / (steps - 1) as f64
            };
            let tt = t * strength;
            let ch = (((h as f64 + tt * dh as f64).round() as i32) % 360 + 360) % 360;
            let cs = (s as f64 + tt * (e.s - s) as f64).round() as i32;
            let cv = (v as f64 + tt * (e.v - v) as f64).round() as i32;
            out.push(ShadingStop {
                label: format!("Step {}", i + 1),
                hex: Hsv::from_hsv(ch, cs.clamp(0, 255), cv.clamp(0, 255))
                    .to_rgb()
                    .hex(),
                v: cv.clamp(0, 255),
            });
        }
        return out;
    }

    let half = steps / 2;
    let v_low_base = 10.max(v - 80.max(v * 60 / 100));
    let v_high_base = 255.min(v + 80.max((255 - v) * 70 / 100));
    let v_low = v + (strength * (v_low_base - v) as f64).round() as i32;
    let v_high = v + (strength * (v_high_base - v) as f64).round() as i32;

    for i in 0..steps {
        let (new_h, new_s, new_v, label);
        if i == half {
            new_h = h;
            new_s = s;
            new_v = v;
            label = "Midtone".to_string();
        } else if i < half {
            let dt = (half - i) as f64 / half as f64;
            new_v = v - (dt * (v - v_low) as f64).round() as i32;
            new_h = ((h - (dt * 20.0 * strength).round() as i32) + 360) % 360;
            new_s = (s - (dt * 30.0 * strength).round() as i32).max(0);
            label = format!("Shadow {}", half - i);
        } else {
            let dt = (i - half) as f64 / half as f64;
            new_v = v + (dt * (v_high - v) as f64).round() as i32;
            new_h = (h + (dt * 20.0 * strength).round() as i32) % 360;
            new_s = (s + (dt * 20.0 * strength).round() as i32).min(255);
            label = format!("Highlight {}", i - half);
        }
        out.push(ShadingStop {
            label,
            hex: Hsv::from_hsv(new_h, new_s, new_v).to_rgb().hex(),
            v: new_v,
        });
    }
    out
}

/// 明度差（灰度差，0..=255）
pub fn value_delta(a: &Rgb, b: &Rgb) -> i32 {
    (a.luminance() - b.luminance()).abs().round() as i32
}
