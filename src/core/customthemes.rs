// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 每日挑战的自定义主题与自定义附加条件
//! （对应 Qt 版 `core/customthemestore.cpp` + `core/customconditionstore.cpp`）。

use std::path::PathBuf;

use base64::Engine;
use serde::{Deserialize, Serialize};

use super::image::Img;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomTheme {
    /// emoji 图标
    pub icon: String,
    pub name: String,
    /// 0=简单 / 1=中等 / 2=困难
    pub difficulty: i32,
    /// 参考图（应用数据目录内的副本，空表示没有）
    pub image_path: String,
    /// 自定义图标图片（空表示用 emoji）
    pub icon_path: String,
    /// 自定义附加条件（空表示抽题时随机给系统条件）
    pub condition: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomCondition {
    pub text: String,
    /// 0=简单 / 1=中等 / 2=困难
    pub difficulty: i32,
}

fn themes_path() -> PathBuf {
    super::paths::data_dir().join("custom_themes.json")
}

fn conditions_path() -> PathBuf {
    super::paths::data_dir().join("custom_conditions.json")
}

pub fn images_dir() -> PathBuf {
    let dir = super::paths::data_dir().join("theme_images");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn read_list<T: for<'a> Deserialize<'a>>(path: &PathBuf) -> Vec<T> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn write_list<T: Serialize>(path: &PathBuf, list: &[T]) -> bool {
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    match serde_json::to_string_pretty(list) {
        Ok(text) => std::fs::write(path, text).is_ok(),
        Err(_) => false,
    }
}

// ---------------------------------------------------------------------------
//  自定义主题
// ---------------------------------------------------------------------------

pub fn load_themes() -> Vec<CustomTheme> {
    read_list(&themes_path())
}

pub fn save_themes(themes: &[CustomTheme]) -> bool {
    write_list(&themes_path(), themes)
}

/// 追加一条：同名同难度视为重复
pub fn add_theme(t: CustomTheme) -> bool {
    if t.name.trim().is_empty() {
        return false;
    }
    let mut all = load_themes();
    if all
        .iter()
        .any(|e| e.name == t.name && e.difficulty == t.difficulty)
    {
        return false;
    }
    all.push(t);
    save_themes(&all)
}

pub fn remove_theme(index: usize) -> bool {
    let mut all = load_themes();
    if index >= all.len() {
        return false;
    }
    all.remove(index);
    save_themes(&all)
}

pub fn clear_themes() -> bool {
    save_themes(&[])
}

pub fn filter_themes_by_difficulty(difficulty: i32) -> Vec<CustomTheme> {
    load_themes()
        .into_iter()
        .filter(|t| t.difficulty == difficulty)
        .collect()
}

/// 把用户选的图片复制进参考图目录，返回副本路径
pub fn import_image(src: &str, prefix: &str) -> Option<String> {
    let img = Img::from_path(src).ok()?;
    let prefix = if prefix.is_empty() { "theme" } else { prefix };
    let name = format!(
        "{}_{}.png",
        prefix,
        chrono::Local::now().format("%Y%m%d_%H%M%S%3f")
    );
    let dest = images_dir().join(name);
    img.save_png(&dest.to_string_lossy()).ok()?;
    Some(dest.to_string_lossy().to_string())
}

/// 把图片字节写入参考图目录（同名自动加序号），返回副本路径
pub fn import_image_bytes(bytes: &[u8], prefix: &str) -> Option<String> {
    let img = Img::from_bytes(bytes).ok()?;
    let prefix = if prefix.is_empty() { "theme" } else { prefix };
    let base = format!(
        "{}_{}",
        prefix,
        chrono::Local::now().format("%Y%m%d_%H%M%S%3f")
    );
    let dir = images_dir();
    let mut dest = dir.join(format!("{base}.png"));
    let mut n = 1;
    while dest.exists() && n < 1000 {
        dest = dir.join(format!("{base}_{n}.png"));
        n += 1;
    }
    img.save_png(&dest.to_string_lossy()).ok()?;
    Some(dest.to_string_lossy().to_string())
}

fn image_to_json(path: &str) -> Option<serde_json::Value> {
    if path.is_empty() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(serde_json::json!({
        "name": PathBuf::from(path)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
        "data": base64::engine::general_purpose::STANDARD.encode(&bytes),
    }))
}

/// 导出主题包（`.pptheme`，JSON 内含 base64 图片）
pub fn export_pack(path: &str) -> Result<usize, String> {
    let themes = load_themes();
    let conds = load_conditions();
    if themes.is_empty() && conds.is_empty() {
        return Err("还没有自定义主题或附加条件可以导出".into());
    }

    let mut arr = Vec::new();
    for t in &themes {
        let mut o = serde_json::Map::new();
        o.insert("name".into(), t.name.clone().into());
        o.insert("difficulty".into(), t.difficulty.into());
        if !t.icon.is_empty() {
            o.insert("icon".into(), t.icon.clone().into());
        }
        if !t.condition.is_empty() {
            o.insert("condition".into(), t.condition.clone().into());
        }
        if let Some(img) = image_to_json(&t.image_path) {
            o.insert("image".into(), img);
        }
        if let Some(img) = image_to_json(&t.icon_path) {
            o.insert("iconImage".into(), img);
        }
        arr.push(serde_json::Value::Object(o));
    }

    let cond_arr: Vec<serde_json::Value> = conds
        .iter()
        .map(|c| serde_json::json!({ "text": c.text, "difficulty": c.difficulty }))
        .collect();

    let root = serde_json::json!({
        "app": "PixelPalette",
        "type": "theme-pack",
        "version": 2,
        "themes": arr,
        "conditions": cond_arr,
    });

    let text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|_| "无法写入这个位置，换一个文件夹试试".to_string())?;
    Ok(themes.len())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ImportResult {
    pub themes_added: usize,
    pub themes_skipped: usize,
    pub conditions_added: usize,
}

/// 导入主题包
pub fn import_pack(path: &str) -> Result<ImportResult, String> {
    let text = std::fs::read_to_string(path).map_err(|_| "主题包文件打不开".to_string())?;
    let root: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| "主题包格式不对，不是有效的文件".to_string())?;
    if root.get("type").and_then(|v| v.as_str()) != Some("theme-pack") {
        return Err("这不是 PixelPalette 主题包".into());
    }
    let arr = root
        .get("themes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let cond_arr = root
        .get("conditions")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if arr.is_empty() && cond_arr.is_empty() {
        return Err("主题包里没有任何主题或附加条件".into());
    }

    let mut themes = load_themes();
    let (mut added, mut dup) = (0usize, 0usize);

    let decode_image = |v: Option<&serde_json::Value>, prefix: &str| -> String {
        let Some(obj) = v.and_then(|x| x.as_object()) else {
            return String::new();
        };
        let data = obj.get("data").and_then(|x| x.as_str()).unwrap_or("");
        if data.is_empty() {
            return String::new();
        }
        match base64::engine::general_purpose::STANDARD.decode(data) {
            Ok(bytes) => import_image_bytes(&bytes, prefix).unwrap_or_default(),
            Err(_) => String::new(),
        }
    };

    for v in &arr {
        let name = v
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() {
            dup += 1;
            continue;
        }
        let difficulty = v
            .get("difficulty")
            .and_then(|x| x.as_i64())
            .unwrap_or(0)
            .clamp(0, 2) as i32;
        if themes.iter().any(|e| e.name == name && e.difficulty == difficulty) {
            dup += 1;
            continue;
        }
        let t = CustomTheme {
            name,
            difficulty,
            icon: v
                .get("icon")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            condition: v
                .get("condition")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
            icon_path: decode_image(v.get("iconImage"), "icon"),
            image_path: decode_image(v.get("image"), "theme"),
        };
        themes.push(t);
        added += 1;
    }

    let mut conds = load_conditions();
    let mut cond_added = 0usize;
    for v in &cond_arr {
        let text = v
            .get("text")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if text.is_empty() {
            continue;
        }
        let difficulty = v
            .get("difficulty")
            .and_then(|x| x.as_i64())
            .unwrap_or(0)
            .clamp(0, 2) as i32;
        if conds.iter().any(|c| c.text == text && c.difficulty == difficulty) {
            continue;
        }
        conds.push(CustomCondition { text, difficulty });
        cond_added += 1;
    }
    if cond_added > 0 {
        save_conditions(&conds);
    }
    if added > 0 && !save_themes(&themes) {
        return Err("主题已解包，但写入本地失败".into());
    }

    Ok(ImportResult {
        themes_added: added,
        themes_skipped: dup,
        conditions_added: cond_added,
    })
}

// ---------------------------------------------------------------------------
//  自定义附加条件
// ---------------------------------------------------------------------------

pub fn load_conditions() -> Vec<CustomCondition> {
    read_list(&conditions_path())
}

pub fn save_conditions(list: &[CustomCondition]) -> bool {
    write_list(&conditions_path(), list)
}

pub fn add_condition(c: CustomCondition) -> bool {
    if c.text.trim().is_empty() {
        return false;
    }
    let mut all = load_conditions();
    if all
        .iter()
        .any(|e| e.text == c.text && e.difficulty == c.difficulty)
    {
        return false;
    }
    all.push(c);
    save_conditions(&all)
}

pub fn remove_condition(index: usize) -> bool {
    let mut all = load_conditions();
    if index >= all.len() {
        return false;
    }
    all.remove(index);
    save_conditions(&all)
}

pub fn clear_conditions() -> bool {
    save_conditions(&[])
}

pub fn filter_conditions_by_difficulty(difficulty: i32) -> Vec<CustomCondition> {
    load_conditions()
        .into_iter()
        .filter(|c| c.difficulty == difficulty)
        .collect()
}

/// 种子码里的自定义条件：`cc:<base64url(utf8)>`
pub fn encode_seed_id(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return String::new();
    }
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(t.as_bytes());
    format!("cc:{b64}")
}

pub fn decode_seed_id(id: &str) -> String {
    let Some(rest) = id.strip_prefix("cc:") else {
        return String::new();
    };
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(rest)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_default()
}

pub fn is_custom_seed_id(id: &str) -> bool {
    id.starts_with("cc:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_id_roundtrip() {
        let text = "不许用渐变";
        let id = encode_seed_id(text);
        assert!(is_custom_seed_id(&id));
        assert_eq!(decode_seed_id(&id), text);
    }

    #[test]
    fn seed_id_rejects_foreign() {
        assert_eq!(decode_seed_id("basic.solid"), "");
    }
}
