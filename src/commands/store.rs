// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 学习数据命令：技能树、练习记录、练习日志、番茄钟、作品仓库、使用习惯。

use serde_json::{json, Value};

use crate::core::store::{self, Artwork, DrawRecord, PracticeEntry, PomodoroSession};
use crate::core::{usage, watermark};

// ---------------------------------------------------------------- 技能树

#[tauri::command]
pub fn skills() -> Vec<store::SkillView> {
    store::skills_view()
}

#[tauri::command]
pub fn skill_update(skill_id: String, accuracy: f64) -> Result<store::SkillProgress, String> {
    store::update_skill_progress(&skill_id, accuracy.clamp(0.0, 1.0))
}

#[tauri::command]
pub fn skill_skip(skill_id: String) -> Result<(), String> {
    store::skip_skill(&skill_id)
}

#[tauri::command]
pub fn skill_reset() {
    store::reset_skills();
}

#[tauri::command]
pub fn difficulty_get() -> store::Difficulty {
    store::difficulty()
}

#[tauri::command]
pub fn difficulty_set(level: String) -> store::Difficulty {
    let d = match level.as_str() {
        "easy" => store::Difficulty::Easy,
        "strict" => store::Difficulty::Strict,
        _ => store::Difficulty::Normal,
    };
    store::set_difficulty(d);
    d
}

// ---------------------------------------------------------------- 练习记录

#[tauri::command]
pub fn records() -> Vec<DrawRecord> {
    store::load_records()
}

#[tauri::command]
pub fn record_add(record: DrawRecord) -> DrawRecord {
    store::add_record(record)
}

#[tauri::command]
pub fn record_delete(id: String) {
    store::delete_record(&id);
}

#[tauri::command]
pub fn records_clear() {
    store::clear_records();
}

/// 学习曲线：按日期聚合准确率（最近 N 条记录）
#[tauri::command]
pub fn learning_curve(days: usize) -> Value {
    let recs = store::load_records();
    let day = days.clamp(1, 365);
    let mut buckets: Vec<(String, f64, i32)> = Vec::new();
    for r in recs.iter().take(day) {
        let d = r.time.chars().take(10).collect::<String>();
        if let Some(slot) = buckets.iter_mut().find(|(k, _, _)| *k == d) {
            slot.1 += r.accuracy;
            slot.2 += 1;
        } else {
            buckets.push((d, r.accuracy, 1));
        }
    }
    let points: Vec<Value> = buckets
        .iter()
        .map(|(d, sum, n)| {
            json!({
                "date": d,
                "accuracy": if *n > 0 { sum / *n as f64 } else { 0.0 },
                "count": n,
            })
        })
        .collect();
    let avg = if recs.is_empty() {
        0.0
    } else {
        recs.iter().map(|r| r.accuracy).sum::<f64>() / recs.len() as f64
    };
    json!({
        "points": points,
        "total": recs.len(),
        "average": avg,
        "best": recs.iter().map(|r| r.accuracy).fold(0.0f64, f64::max),
    })
}

// ---------------------------------------------------------------- 练习日志

#[tauri::command]
pub fn practice_log() -> Vec<PracticeEntry> {
    store::load_practice()
}

#[tauri::command]
pub fn practice_add(entry: PracticeEntry) -> PracticeEntry {
    store::add_practice(entry)
}

#[tauri::command]
pub fn practice_remove(date: String) {
    store::remove_practice(&date);
}

#[tauri::command]
pub fn practice_clear() {
    store::clear_practice();
}

// ---------------------------------------------------------------- 番茄钟

#[tauri::command]
pub fn pomodoros() -> Vec<PomodoroSession> {
    store::load_pomodoros()
}

#[tauri::command]
pub fn pomodoro_add(session: PomodoroSession) -> PomodoroSession {
    store::add_pomodoro(session)
}

#[tauri::command]
pub fn pomodoro_clear() {
    store::clear_pomodoros();
}

#[tauri::command]
pub fn pomodoro_stats(days: usize) -> store::PomodoroStatsData {
    store::pomodoro_stats(days)
}

// ---------------------------------------------------------------- 作品仓库

#[tauri::command]
pub fn artworks() -> Vec<Artwork> {
    store::load_artworks()
}

#[tauri::command]
pub fn artwork_add(a: Artwork) -> Artwork {
    store::add_artwork(a)
}

#[tauri::command]
pub fn artwork_delete(id: String) {
    store::delete_artwork(&id);
}

// ---------------------------------------------------------------- 使用习惯

#[tauri::command]
pub fn usage_favorites() -> Vec<i32> {
    usage::favorites()
}

#[tauri::command]
pub fn usage_recent() -> Vec<i32> {
    usage::recent_used()
}

#[tauri::command]
pub fn usage_toggle_favorite(tab: i32) -> bool {
    usage::toggle_favorite(tab)
}

#[tauri::command]
pub fn usage_record(tab: i32) {
    usage::record_usage(tab);
}

#[tauri::command]
pub fn usage_clear() {
    usage::clear_favorites();
    usage::clear_recent();
}

// ---------------------------------------------------------------- 水印

#[tauri::command]
pub fn watermark_get() -> watermark::Watermark {
    watermark::get()
}

#[tauri::command]
pub fn watermark_set(w: watermark::Watermark) -> watermark::Watermark {
    watermark::set(w);
    watermark::get()
}

#[tauri::command]
pub fn watermark_reset() -> watermark::Watermark {
    watermark::reset_to_defaults();
    watermark::get()
}

// ---------------------------------------------------------------- 导出历史

#[tauri::command]
pub fn export_history() -> Vec<crate::core::export::ExportRecord> {
    crate::core::export::history()
}

#[tauri::command]
pub fn export_record(record: crate::core::export::ExportRecord) -> crate::core::export::ExportRecord {
    crate::core::export::record(record)
}

#[tauri::command]
pub fn export_clear() {
    crate::core::export::clear();
}

#[tauri::command]
pub fn export_remove(index: usize) {
    crate::core::export::remove_at(index);
}
