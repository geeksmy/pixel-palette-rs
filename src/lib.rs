// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! PixelPalette —— 像素画辅助工具（Rust + Tauri 重写版）。
//!
//! 启动顺序对齐 Qt 版 `main.cpp`：
//!   1. 解析数据目录 / 图片目录并注入 `core::paths`；
//!   2. 初始化日志，记录启动；
//!   3. 读设置；
//!   4. 依次初始化各数据存储（技能树 / 练习记录 / 参考图库 / 资源 / 水印 …）；
//!   5. 建窗、跑事件循环。

pub mod commands;
pub mod core;

use tauri::Manager;

use core::{customthemes, export, logger, paths, references, resources, settings, store, usage, watermark};

/// 解析各平台的数据目录，语义对齐 `QStandardPaths::AppDataLocation`
fn resolve_dirs(app: &tauri::AppHandle) -> (std::path::PathBuf, std::path::PathBuf) {
    // Tauri 给的是 <data>/<identifier>，Qt 是 <data>/PixelPalette/PixelPalette，
    // 这里统一收敛成 <data>/PixelPalette，避免出现双层同名目录。
    // 直接用 `<data>/PixelPalette`，不跟随 bundle identifier：
    // identifier 一旦改动，用户数据不会跟着漂移。
    let data = app
        .path()
        .data_dir()
        .map(|p| p.join("PixelPalette"))
        .unwrap_or_else(|_| std::env::temp_dir().join("PixelPalette"));
    let pictures = app
        .path()
        .picture_dir()
        .unwrap_or_else(|_| data.clone());
    (data, pictures)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let (data_dir, pictures_dir) = resolve_dirs(app.handle());
            let _ = std::fs::create_dir_all(&data_dir);
            paths::init(data_dir.clone(), pictures_dir);

            logger::init(if cfg!(debug_assertions) {
                logger::Level::Debug
            } else {
                logger::Level::Info
            });

            settings::init();
            store::init_skills();
            references::init();
            resources::init();
            usage::init();
            watermark::init();
            export::init();

            logger::info("App", &format!("数据目录：{}", data_dir.display()));

            // 无边框窗口在 macOS 上偶尔会被系统摆到屏幕外（记忆的位置越界），
            // 这里统一居中对齐一次，保证首屏一定可见。
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.center();
                let _ = win.set_focus();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // ---- 应用 / 窗口 ----
            commands::app::app_info,
            commands::app::get_settings,
            commands::app::save_settings,
            commands::app::set_theme,
            commands::app::set_last_tab,
            commands::app::reset_settings,
            commands::app::window_minimize,
            commands::app::window_toggle_maximize,
            commands::app::window_close,
            commands::app::window_is_maximized,
            commands::app::window_start_drag,
            commands::app::log_tail,
            commands::app::log_write,
            commands::app::open_data_dir,
            commands::app::open_path,
            commands::app::backup_files,
            commands::app::backup_export,
            commands::app::backup_import,
            commands::app::backup_clear,
            commands::app::default_export_dir,
            commands::app::save_png_b64,
            commands::app::save_text_file,
            // ---- 颜色 ----
            commands::color::color_info,
            commands::color::color_from_hsv,
            commands::color::color_from_rgb,
            commands::color::harmony_rules,
            commands::color::harmony_palette,
            commands::color::shading_ramp,
            commands::color::value_delta,
            commands::color::color_temperature,
            commands::color::value_reading,
            commands::color::contrast_score,
            commands::color::color_relation,
            commands::color::color_wheel_probe,
            commands::color::image_value_histogram,
            // ---- 效果 ----
            commands::effects::dither_pattern,
            commands::effects::dither_preview,
            commands::effects::dither_multi,
            commands::effects::color_blind_types,
            commands::effects::simulate_colors,
            commands::effects::simulate_image,
            commands::effects::posterize,
            commands::effects::extract_outline,
            commands::effects::make_silhouette,
            commands::effects::simplify_image,
            commands::effects::image_histogram,
            commands::effects::value_readings,
            // ---- 图像 ----
            commands::image::load_image,
            commands::image::load_image_png,
            commands::image::load_images,
            commands::image::save_image,
            commands::image::export_image,
            commands::image::gif_load,
            commands::image::gif_save,
            commands::image::sprite_frames,
            commands::image::sprite_detect,
            commands::image::palette_strip,
            commands::image::concat_horizontal,
            commands::image::unique_path,
            // ---- 调色板 ----
            commands::palette::palette_categories,
            commands::palette::palette_all,
            commands::palette::palette_filter,
            commands::palette::palette_get,
            commands::palette::palette_swatches,
            commands::palette::palette_export_gpl,
            commands::palette::palette_aseprite_hex,
            commands::palette::palette_aseprite_rgb,
            commands::palette::palette_text,
            commands::palette::snapshot_save,
            commands::palette::snapshot_list,
            commands::palette::snapshot_load,
            commands::palette::snapshot_delete,
            commands::palette::palette_health,
            commands::palette::palette_traps,
            commands::palette::vault_list,
            commands::palette::vault_add,
            commands::palette::vault_remove,
            commands::palette::vault_clear,
            commands::palette::palette_self_check,
            // ---- 像素操作 ----
            commands::ops::quantize,
            commands::ops::apply_palette,
            commands::ops::extract_colors,
            commands::ops::deconstruct_image,
            commands::ops::compare_draw,
            commands::ops::scale_image,
            commands::ops::resize_image,
            commands::ops::mirror_image,
            commands::ops::symmetry_check,
            commands::ops::generate_shape,
            commands::ops::grid_overlay,
            commands::ops::grid_analysis,
            commands::ops::heatmap,
            commands::ops::replace_colors,
            commands::ops::make_bead_pattern,
            commands::ops::erase_modes,
            commands::ops::erase_fill,
            commands::ops::erase_mask_empty,
            commands::ops::erase_auto_mask,
            // ---- 学习数据 ----
            commands::store::skills,
            commands::store::skill_update,
            commands::store::skill_skip,
            commands::store::skill_reset,
            commands::store::difficulty_get,
            commands::store::difficulty_set,
            commands::store::records,
            commands::store::record_add,
            commands::store::record_delete,
            commands::store::records_clear,
            commands::store::learning_curve,
            commands::store::practice_log,
            commands::store::practice_add,
            commands::store::practice_remove,
            commands::store::practice_clear,
            commands::store::pomodoros,
            commands::store::pomodoro_add,
            commands::store::pomodoro_clear,
            commands::store::pomodoro_stats,
            commands::store::artworks,
            commands::store::artwork_add,
            commands::store::artwork_delete,
            commands::store::usage_favorites,
            commands::store::usage_recent,
            commands::store::usage_toggle_favorite,
            commands::store::usage_record,
            commands::store::usage_clear,
            commands::store::watermark_get,
            commands::store::watermark_set,
            commands::store::watermark_reset,
            commands::store::export_history,
            commands::store::export_record,
            commands::store::export_clear,
            commands::store::export_remove,
            // ---- 学习中心 ----
            commands::learn::refs_all,
            commands::learn::refs_builtin,
            commands::learn::refs_user,
            commands::learn::refs_by_skill,
            commands::learn::refs_recent,
            commands::learn::refs_random,
            commands::learn::refs_get,
            commands::learn::refs_use,
            commands::learn::refs_import,
            commands::learn::refs_remove,
            commands::learn::refs_user_dir,
            commands::learn::resources_all,
            commands::learn::resources_builtin,
            commands::learn::resources_user,
            commands::learn::resources_categories,
            commands::learn::resources_filter,
            commands::learn::resource_add,
            commands::learn::resource_update,
            commands::learn::resource_remove,
            commands::learn::resource_favorite,
            commands::learn::custom_themes,
            commands::learn::custom_theme_add,
            commands::learn::custom_theme_remove,
            commands::learn::custom_theme_clear,
            commands::learn::custom_theme_import_image,
            commands::learn::custom_conditions,
            commands::learn::custom_condition_add,
            commands::learn::custom_condition_remove,
            commands::learn::custom_theme_export,
            commands::learn::custom_theme_import,
            commands::learn::seed_encode,
            commands::learn::seed_decode,
            commands::learn::daily_challenge,
            commands::learn::weekly_review,
        ])
        .run(tauri::generate_context!())
        .expect("PixelPalette 启动失败");
}

/// 单元测试直接调 core，不启动窗口时也能用
#[allow(dead_code)]
fn _ensure_modules_linked() {
    let _ = customthemes::images_dir();
}
