// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 按 HSV 色相划冷暖（像素画常用的简化口径）。
//! 与 Qt 版 `core/colortemperature.cpp` 的判定、文案、徽章色完全一致。

use serde::Serialize;

use super::color::{Rgb, Hsv};

#[derive(Clone, Debug, Serialize)]
pub struct ColorTemperature {
    pub name: String,
    pub short_label: String,
    pub badge_text: String,
    pub badge_color: String,
    pub hint: String,
    pub hue: i32,
    pub achromatic: bool,
}

pub fn temperature_of(c: &Rgb) -> ColorTemperature {
    let Hsv { h, s, v } = c.to_hsv();
    let achromatic = s < 26 || v < 26;

    if achromatic || h < 0 {
        return ColorTemperature {
            name: "中性色".into(),
            short_label: "中性".into(),
            badge_text: "中性色".into(),
            badge_color: "#8A8A8A".into(),
            hint: "黑 / 白 / 灰本身没有色温，最适合当过渡色；想定调子，就在旁边加一点暖色或冷色点缀。"
                .into(),
            hue: 0,
            achromatic: true,
        };
    }

    let (name, short, badge, hint) = if h < 60 {
        (
            "暖色",
            "暖",
            "#F4511E",
            "暖色有「前进感」，适合做主体与高光。阴影往蓝紫偏一点，画面会更透气。",
        )
    } else if h < 90 {
        (
            "中性偏暖",
            "偏暖",
            "#D4A017",
            "黄绿夹在冷暖之间，是最百搭的过渡色：配暖色更热烈，配冷色更清爽。",
        )
    } else if h < 150 {
        (
            "冷色",
            "冷",
            "#2E9E5B",
            "绿色偏冷，常用来表现自然与安全；加一点黄会变暖，加一点蓝会更冷。",
        )
    } else if h < 270 {
        (
            "冷色",
            "冷",
            "#1E88E5",
            "冷色有「后退感」，适合背景、阴影与远景。主体只要加一点暖色高光就会立刻跳出来。",
        )
    } else if h < 330 {
        (
            "中性偏冷",
            "偏冷",
            "#7E57C2",
            "蓝紫是冷暖的中间地带：往红偏就暖，往蓝偏就冷，很适合当调和色。",
        )
    } else {
        (
            "暖色",
            "暖",
            "#D81B60",
            "偏红的品红属于暖侧，适合当点缀色，用量控制在 10%-20% 最出效果。",
        )
    };

    ColorTemperature {
        name: name.into(),
        short_label: short.into(),
        badge_text: format!("{} · {}°", name, h),
        badge_color: badge.into(),
        hint: hint.into(),
        hue: h,
        achromatic: false,
    }
}
