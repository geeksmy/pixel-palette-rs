// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 学习资源（对应 Qt 版 `core/learningresourcestore.cpp`）。
//!
//! 双数据源：
//!   • 内置：写死在代码里，19 条；
//!   • 用户：`<data>/learn/resources.json`，可增删改、可收藏。

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Resource {
    pub id: String,
    pub name: String,
    pub url: String,
    /// "教程" / "素材" / "工具" / "社区" / "其他"
    pub category: String,
    pub description: String,
    pub is_built_in: bool,
    pub is_favorite: bool,
    pub added_at: String,
}

fn file_path() -> PathBuf {
    super::paths::data_dir().join("learn").join("resources.json")
}

fn store() -> &'static Mutex<Vec<Resource>> {
    static S: Mutex<Vec<Resource>> = Mutex::new(Vec::new());
    &S
}

fn lock() -> std::sync::MutexGuard<'static, Vec<Resource>> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

/// 内置资源，逐条照搬 Qt 版
fn builtin() -> Vec<Resource> {
    fn r(id: &str, name: &str, url: &str, cat: &str, desc: &str) -> Resource {
        Resource {
            id: id.into(),
            name: name.into(),
            url: url.into(),
            category: cat.into(),
            description: desc.into(),
            is_built_in: true,
            is_favorite: false,
            added_at: String::new(),
        }
    }
    vec![
    r("builtin.srpgforge", "PixelSRPG-Forge", "https://github.com/Huu-Yuu/PixelSRPG-Forge", "素材", "免费的 SRPG 游戏像素素材大全，含角色、建筑、地形、特效、音效"),
    r("builtin.spritecook", "SpriteCook Free Game Assets", "https://github.com/cellinlab/spritecook-free-game-assets", "素材", "CC0 授权的免费游戏素材，含角色、图标、建筑、纹理"),
    r("builtin.kenney", "Kenney 素材库", "https://kenney.nl/assets", "素材", "游戏素材界的守护神，全部 CC0 授权，风格统一"),
    r("builtin.opengameart", "OpenGameArt", "https://opengameart.org/", "素材", "开源游戏素材社区，可按 CC0 / CC-BY 筛选"),
    r("builtin.itch", "Itch.io 素材区", "https://itch.io/game-assets/free/tag-pixel-art", "素材", "独立作者的免费/付费素材，支持 CC0 筛选"),
    r("builtin.lospec", "Lospec 调色板", "https://lospec.com/palette-list", "素材", "海量像素画调色板，可直接下载 .pal 或 .hex"),
    r("builtin.aseprite.docs", "Aseprite 官方文档", "https://www.aseprite.org/docs/", "教程", "Aseprite 官方使用手册，最权威的功能说明"),
    r("builtin.aseprite.forum", "Aseprite 官方社区", "https://community.aseprite.org/", "社区", "官方论坛，脚本、扩展、问题求助"),
    r("builtin.pixeljoint", "Pixel Joint", "https://pixeljoint.com/", "社区", "像素画社区，作品展示、评论、周赛"),
    r("builtin.pixelation", "Pixelation", "https://www.pixelation.org/", "社区", "老牌像素画论坛，有很多经典教程"),
    r("builtin.wayofthepixel", "像素画技巧合集（GitHub）", "https://github.com/guilhermebferreira/WayOfThePixel", "教程", "像素画学习资源汇总，含教程、书籍、视频链接"),
    r("builtin.saint11", "Saint11 像素画教程", "https://www.patreon.com/saint11", "教程", "《Celeste》画师的像素画教程合集，非常经典"),
    r("builtin.pixellog", "像素画学习路线", "https://github.com/kaeruct/pixel-art-tutorials", "教程", "GitHub 上的像素画教程索引，从零开始"),
    r("builtin.aseprite", "Aseprite 官网", "https://www.aseprite.org/", "工具", "像素画和动画制作工具，付费但开源可自编译"),
    r("builtin.libresprite", "LibreSprite", "https://libresprite.github.io/", "工具", "Aseprite 开源分支，完全免费"),
    r("builtin.piskel", "Piskel", "https://www.piskelapp.com/", "工具", "网页版像素画编辑器，无需安装"),
    r("builtin.pixilart", "Pixilart", "https://www.pixilart.com/", "工具", "在线像素画社区 + 编辑器"),
    r("builtin.lospec.editor", "Lospec Pixel Editor", "https://apps.lospec.com/pixel-editor/", "工具", "Lospec 出品的网页像素画编辑器"),
    r("builtin.photopea", "Photopea", "https://www.photopea.com/", "工具", "网页版 PS，支持 PSD 图层，转像素画神器"),
    ]
}

pub fn init() {
    let mut list = builtin();
    #[derive(Deserialize, Default)]
    struct Wrapper {
        #[serde(default)]
        resources: Vec<Resource>,
    }
    let user: Wrapper = std::fs::read_to_string(file_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    for mut r in user.resources {
        if r.id.is_empty() {
            continue;
        }
        r.is_built_in = false;
        list.push(r);
    }
    *lock() = list;
}

fn persist_user() {
    #[derive(Serialize)]
    struct Wrapper<'a> {
        resources: Vec<&'a Resource>,
    }
    let list = lock();
    let user: Vec<&Resource> = list.iter().filter(|r| !r.is_built_in).collect();
    let path = file_path();
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(text) = serde_json::to_string_pretty(&Wrapper { resources: user }) {
        let _ = std::fs::write(path, text);
    }
}

pub fn all() -> Vec<Resource> {
    lock().clone()
}

pub fn built_in() -> Vec<Resource> {
    lock().iter().filter(|r| r.is_built_in).cloned().collect()
}

pub fn user() -> Vec<Resource> {
    lock().iter().filter(|r| !r.is_built_in).cloned().collect()
}

/// 固定分类顺序
pub fn categories() -> Vec<String> {
    let order = ["教程", "素材", "工具", "社区", "其他"];
    let list = lock();
    let mut out: Vec<String> = Vec::new();
    for c in order {
        if list.iter().any(|r| r.category == c) {
            out.push(c.to_string());
        }
    }
    // 用户自定义分类追加在后面
    for r in list.iter() {
        if !r.category.is_empty() && !out.contains(&r.category) {
            out.push(r.category.clone());
        }
    }
    out
}

pub fn by_category(cat: &str) -> Vec<Resource> {
    if cat.is_empty() {
        return all();
    }
    lock().iter()
        .filter(|r| r.category == cat)
        .cloned()
        .collect()
}

pub fn search(keyword: &str) -> Vec<Resource> {
    let k = keyword.trim().to_lowercase();
    if k.is_empty() {
        return all();
    }
    lock().iter()
        .filter(|r| {
            r.name.to_lowercase().contains(&k)
                || r.description.to_lowercase().contains(&k)
                || r.url.to_lowercase().contains(&k)
                || r.category.to_lowercase().contains(&k)
        })
        .cloned()
        .collect()
}

pub fn by_id(id: &str) -> Option<Resource> {
    lock().iter().find(|r| r.id == id).cloned()
}

pub fn add_user(name: &str, url: &str, category: &str, description: &str) -> Result<Resource, String> {
    if name.trim().is_empty() {
        return Err("名字不能为空".into());
    }
    if url.trim().is_empty() {
        return Err("链接不能为空".into());
    }
    let r = Resource {
        id: format!("user.{}", uuid::Uuid::new_v4()),
        name: name.trim().to_string(),
        url: url.trim().to_string(),
        category: if category.trim().is_empty() {
            "其他".to_string()
        } else {
            category.trim().to_string()
        },
        description: description.trim().to_string(),
        is_built_in: false,
        is_favorite: false,
        added_at: chrono::Local::now().to_rfc3339(),
    };
    lock().push(r.clone());
    persist_user();
    Ok(r)
}

pub fn update_user(
    id: &str,
    name: &str,
    url: &str,
    category: &str,
    description: &str,
) -> Result<(), String> {
    let mut list = lock();
    let Some(r) = list.iter_mut().find(|r| r.id == id) else {
        return Err("找不到这条资源".into());
    };
    if r.is_built_in {
        return Err("内置资源不能修改".into());
    }
    r.name = name.trim().to_string();
    r.url = url.trim().to_string();
    r.category = if category.trim().is_empty() {
        "其他".to_string()
    } else {
        category.trim().to_string()
    };
    r.description = description.trim().to_string();
    drop(list);
    persist_user();
    Ok(())
}

pub fn remove_user(id: &str) -> Result<(), String> {
    let mut list = lock();
    let before = list.len();
    list.retain(|r| !(r.id == id && !r.is_built_in));
    if list.len() == before {
        return Err("找不到这条资源，或它不是用户添加的".into());
    }
    drop(list);
    persist_user();
    Ok(())
}

pub fn toggle_favorite(id: &str) -> Result<bool, String> {
    let mut list = lock();
    let Some(r) = list.iter_mut().find(|r| r.id == id) else {
        return Err("找不到这条资源".into());
    };
    r.is_favorite = !r.is_favorite;
    let v = r.is_favorite;
    drop(list);
    persist_user();
    Ok(v)
}

pub fn user_data_path() -> String {
    file_path().to_string_lossy().to_string()
}
