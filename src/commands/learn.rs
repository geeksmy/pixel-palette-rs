// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 学习中心命令：参考图库、每日练习、教程资源、自定义主题包。

use chrono::Datelike;
use serde_json::{json, Value};

use crate::core::customthemes::{self, CustomCondition, CustomTheme};
use crate::core::store;
use crate::core::references::{self, Reference};
use crate::core::resources::{self, Resource};

// ---------------------------------------------------------------- 参考图库

fn enrich(r: Reference) -> Value {
    let src = match r.source {
        references::Source::BuiltIn => format!("{}/{}", references::builtin_asset_dir(), r.path),
        references::Source::User => references::user_reference_abs(&r.path),
    };
    json!({
        "id": r.id,
        "path": r.path,
        "skill": r.skill,
        "difficulty": r.difficulty,
        "width": r.width,
        "height": r.height,
        "name": r.name,
        "source": r.source,
        "lastUsed": r.last_used,
        "useCount": r.use_count,
        "url": src,
    })
}

#[tauri::command]
pub fn refs_all() -> Vec<Value> {
    references::all().into_iter().map(enrich).collect()
}

#[tauri::command]
pub fn refs_builtin() -> Vec<Value> {
    references::built_in().into_iter().map(enrich).collect()
}

#[tauri::command]
pub fn refs_user() -> Vec<Value> {
    references::user().into_iter().map(enrich).collect()
}

#[tauri::command]
pub fn refs_by_skill(skill: String) -> Vec<Value> {
    references::by_skill(&skill).into_iter().map(enrich).collect()
}

#[tauri::command]
pub fn refs_recent(count: usize) -> Vec<Value> {
    references::recent_used(count.clamp(1, 50))
        .into_iter()
        .map(enrich)
        .collect()
}

#[tauri::command]
pub fn refs_random(skill: String, avoid: usize) -> Option<Value> {
    references::random_avoid_recent(&skill, avoid).map(enrich)
}

#[tauri::command]
pub fn refs_get(id: String) -> Option<Value> {
    references::by_id(&id).map(enrich)
}

#[tauri::command]
pub fn refs_use(id: String) {
    references::record_use(&id);
}

#[tauri::command]
pub fn refs_import(source_path: String, skill: String, difficulty: i32) -> Result<Value, String> {
    references::import_image(&source_path, &skill, difficulty).map(enrich)
}

#[tauri::command]
pub fn refs_remove(id: String) -> Result<(), String> {
    references::remove_user(&id)
}

#[tauri::command]
pub fn refs_user_dir() -> String {
    references::user_dir_string()
}

// ---------------------------------------------------------------- 教程资源

#[tauri::command]
pub fn resources_all() -> Vec<Resource> {
    resources::all()
}

#[tauri::command]
pub fn resources_builtin() -> Vec<Resource> {
    resources::built_in()
}

#[tauri::command]
pub fn resources_user() -> Vec<Resource> {
    resources::user()
}

#[tauri::command]
pub fn resources_categories() -> Vec<String> {
    resources::categories()
}

#[tauri::command]
pub fn resources_filter(category: String, keyword: String) -> Vec<Resource> {
    let list = if keyword.trim().is_empty() {
        resources::by_category(&category)
    } else {
        let hit = resources::search(&keyword);
        if category.is_empty() || category == "全部" {
            hit
        } else {
            hit.into_iter().filter(|r| r.category == category).collect()
        }
    };
    list
}

#[tauri::command]
pub fn resource_add(
    name: String,
    url: String,
    category: String,
    description: String,
) -> Result<Resource, String> {
    resources::add_user(&name, &url, &category, &description)
}

#[tauri::command]
pub fn resource_update(
    id: String,
    name: String,
    url: String,
    category: String,
    description: String,
) -> Result<(), String> {
    resources::update_user(&id, &name, &url, &category, &description)
}

#[tauri::command]
pub fn resource_remove(id: String) -> Result<(), String> {
    resources::remove_user(&id)
}

#[tauri::command]
pub fn resource_favorite(id: String) -> Result<bool, String> {
    resources::toggle_favorite(&id)
}

// ---------------------------------------------------------------- 自定义主题

#[tauri::command]
pub fn custom_themes() -> Vec<CustomTheme> {
    customthemes::load_themes()
}

#[tauri::command]
pub fn custom_theme_add(theme: CustomTheme) -> bool {
    customthemes::add_theme(theme)
}

#[tauri::command]
pub fn custom_theme_remove(index: usize) -> bool {
    customthemes::remove_theme(index)
}

#[tauri::command]
pub fn custom_theme_clear() -> bool {
    customthemes::clear_themes()
}

#[tauri::command]
pub fn custom_theme_import_image(path: String) -> Option<String> {
    customthemes::import_image(&path, "theme")
}

#[tauri::command]
pub fn custom_conditions() -> Vec<CustomCondition> {
    customthemes::load_conditions()
}

#[tauri::command]
pub fn custom_condition_add(c: CustomCondition) -> bool {
    customthemes::add_condition(c)
}

#[tauri::command]
pub fn custom_condition_remove(index: usize) -> bool {
    customthemes::remove_condition(index)
}

#[tauri::command]
pub fn custom_theme_export(path: String) -> Result<usize, String> {
    customthemes::export_pack(&path)
}

#[tauri::command]
pub fn custom_theme_import(path: String) -> Result<customthemes::ImportResult, String> {
    customthemes::import_pack(&path)
}

/// 种子码：把一段文字编进可分享的 id
#[tauri::command]
pub fn seed_encode(text: String) -> String {
    customthemes::encode_seed_id(&text)
}

#[tauri::command]
pub fn seed_decode(id: String) -> String {
    customthemes::decode_seed_id(&id)
}

// ---------------------------------------------------------------- 每日练习 / 每周复盘

/// 每日一练：按日期做种，同一天拿到同一张参考图
#[tauri::command]
pub fn daily_challenge(skill: String) -> Option<Value> {
    let list = references::by_skill(&skill);
    if list.is_empty() {
        return None;
    }
    // 用「年内第几天」做索引，保证同一天稳定
    let ordinal = chrono::Local::now().ordinal();
    let idx = (ordinal as usize) % list.len();
    let r = list[idx].clone();
    let mut v = enrich(r);
    if let Value::Object(ref mut m) = v {
        m.insert("ordinal".into(), json!(ordinal));
    }
    Some(v)
}

/// 每周复盘：最近 7 天的练习统计
#[tauri::command]
pub fn weekly_review() -> Value {
    let recs = store::load_records();
    let today = chrono::Local::now().date_naive();
    let mut days: Vec<Value> = Vec::new();
    for i in 0..7 {
        let d = today - chrono::Duration::days(6 - i);
        let key = d.format("%Y-%m-%d").to_string();
        let todays: Vec<&store::DrawRecord> = recs
            .iter()
            .filter(|r| r.time.starts_with(&key))
            .collect();
        let avg = if todays.is_empty() {
            0.0
        } else {
            todays.iter().map(|r| r.accuracy).sum::<f64>() / todays.len() as f64
        };
        days.push(json!({
            "date": key,
            "count": todays.len(),
            "accuracy": avg,
        }));
    }
    let total: usize = recs.len();
    json!({
        "days": days,
        "totalRecords": total,
        "average": if total == 0 { 0.0 } else { recs.iter().map(|r| r.accuracy).sum::<f64>() / total as f64 },
    })
}

