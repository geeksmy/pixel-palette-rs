// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 与 UI 无关的纯逻辑层。
//!
//! 对应 Qt 版的 `core/` 目录：颜色运算、图像效果、调色板、量化、
//! 以及后续的存储 / 设置 / 布局识别等模块。这里的所有函数都必须是
//! 可单独测试的纯函数或显式的文件操作，不允许出现任何 Tauri 依赖。

pub mod analyze;
pub mod backup;
pub mod color;
pub mod colorscheme;
pub mod colortemperature;
pub mod customthemes;
pub mod deconstruct;
pub mod effects;
pub mod erasefill;
pub mod export;
pub mod gif;
pub mod image;
pub mod logger;
pub mod palettes;
pub mod paletteio;
pub mod paths;
pub mod pixelops;
pub mod quantizer;
pub mod references;
pub mod resources;
pub mod settings;
pub mod spritesheet;
pub mod store;
pub mod usage;
pub mod watermark;
