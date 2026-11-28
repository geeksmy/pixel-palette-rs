// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 参考图库（对应 Qt 版 `core/referencelibrary.cpp`）。
//!
//! 双数据源：
//!   1. 内置库：编译期嵌入的 `ui/public/assets/learn/references/index.json`（48 张）；
//!   2. 用户库：`<data>/learn/references/`，可自由导入图片。
//!
//! 另带使用记录：每张图的最后使用时间与次数，随机抽题时避开最近用过的。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// 编译期嵌入的内置索引。
///
/// 不是直接嵌 `ui/public/assets/learn/references/index.json`——那份索引里
/// 有 38 条指向开源包中并未发布的图片目录。`build.rs` 会扫描实际存在的文件，
/// 过滤后写到 `OUT_DIR/builtin_references.json`，这里再把它编译进来。
const BUILTIN_INDEX: &str = include_str!(concat!(env!("OUT_DIR"), "/builtin_references.json"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    BuiltIn,
    User,
}

impl Default for Source {
    fn default() -> Self {
        Source::BuiltIn
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Reference {
    pub id: String,
    /// 相对路径（内置相对 assets，用户相对用户库目录）
    pub path: String,
    pub skill: String,
    pub difficulty: i32,
    pub width: u32,
    pub height: u32,
    pub name: String,
    pub source: Source,
    /// ISO8601，空 = 从未用过
    pub last_used: String,
    pub use_count: i32,
}

impl Reference {
    pub fn is_user(&self) -> bool {
        self.source == Source::User
    }
}

fn user_dir() -> PathBuf {
    super::paths::data_dir().join("learn").join("references")
}

fn usage_path() -> PathBuf {
    user_dir().join("reference_usage.json")
}

fn entries() -> &'static Mutex<Vec<Reference>> {
    static L: Mutex<Vec<Reference>> = Mutex::new(Vec::new());
    &L
}

fn lock() -> std::sync::MutexGuard<'static, Vec<Reference>> {
    entries().lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Deserialize, Default)]
struct IndexFile {
    #[serde(default)]
    references: Vec<RawEntry>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawEntry {
    id: String,
    path: String,
    skill: String,
    difficulty: i32,
    w: u32,
    h: u32,
    name: String,
}

pub fn init() {
    let mut list: Vec<Reference> = Vec::new();

    // ---- 内置 ----
    if let Ok(idx) = serde_json::from_str::<IndexFile>(BUILTIN_INDEX) {
        for r in idx.references {
            if r.id.is_empty() {
                continue;
            }
            list.push(Reference {
                id: r.id,
                path: r.path,
                skill: r.skill,
                difficulty: r.difficulty,
                width: r.w,
                height: r.h,
                name: r.name,
                source: Source::BuiltIn,
                last_used: String::new(),
                use_count: 0,
            });
        }
    }

    // ---- 用户库：先读 index.json，再扫目录补漏 ----
    let dir = user_dir();
    let _ = std::fs::create_dir_all(&dir);
    let mut indexed_paths: Vec<String> = Vec::new();
    if let Ok(text) = std::fs::read_to_string(dir.join("index.json")) {
        if let Ok(idx) = serde_json::from_str::<IndexFile>(&text) {
            for r in idx.references {
                if r.id.is_empty() {
                    continue;
                }
                indexed_paths.push(r.path.clone());
                list.push(Reference {
                    id: r.id,
                    path: r.path,
                    skill: r.skill,
                    difficulty: r.difficulty,
                    width: r.w,
                    height: r.h,
                    name: r.name,
                    source: Source::User,
                    last_used: String::new(),
                    use_count: 0,
                });
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut found: Vec<(String, String)> = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let fname = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if fname.eq_ignore_ascii_case("index.json")
                || fname.eq_ignore_ascii_case("reference_usage.json")
            {
                continue;
            }
            let ext = p
                .extension()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "bmp" | "webp" | "gif") {
                continue;
            }
            found.push((fname, p.to_string_lossy().to_string()));
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        for (fname, abs) in found {
            if indexed_paths.iter().any(|x| x == &fname || abs.ends_with(x)) {
                continue;
            }
            let stem = PathBuf::from(&fname)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| fname.clone());
            let mut id = format!("user_{stem}");
            let mut n = 1;
            while list.iter().any(|e| e.id == id) {
                id = format!("user_{stem}_{n}");
                n += 1;
            }
            let (w, h) = match super::image::Img::from_path(&abs) {
                Ok(img) => (img.width, img.height),
                Err(_) => (0, 0),
            };
            list.push(Reference {
                id,
                path: fname,
                skill: String::new(),
                difficulty: 1,
                width: w,
                height: h,
                name: stem,
                source: Source::User,
                last_used: String::new(),
                use_count: 0,
            });
        }
    }

    // ---- 合并使用记录 ----
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct UsageFile {
        usage: HashMap<String, String>,
        counts: HashMap<String, i32>,
    }
    if let Ok(text) = std::fs::read_to_string(usage_path()) {
        if let Ok(u) = serde_json::from_str::<UsageFile>(&text) {
            for e in list.iter_mut() {
                if let Some(t) = u.usage.get(&e.id) {
                    e.last_used = t.clone();
                }
                if let Some(c) = u.counts.get(&e.id) {
                    e.use_count = *c;
                }
            }
        }
    }

    *lock() = list;
}

fn persist_usage() {
    #[derive(Serialize)]
    struct UsageFile {
        usage: HashMap<String, String>,
        counts: HashMap<String, i32>,
    }
    let list = lock();
    let mut usage = HashMap::new();
    let mut counts = HashMap::new();
    for e in list.iter() {
        if !e.last_used.is_empty() {
            usage.insert(e.id.clone(), e.last_used.clone());
        }
        if e.use_count > 0 {
            counts.insert(e.id.clone(), e.use_count);
        }
    }
    let path = usage_path();
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(text) = serde_json::to_string_pretty(&UsageFile { usage, counts }) {
        let _ = std::fs::write(path, text);
    }
}

pub fn all() -> Vec<Reference> {
    lock().clone()
}

pub fn built_in() -> Vec<Reference> {
    lock().iter().filter(|e| !e.is_user()).cloned().collect()
}

pub fn user() -> Vec<Reference> {
    lock().iter().filter(|e| e.is_user()).cloned().collect()
}

pub fn by_skill(skill_id: &str) -> Vec<Reference> {
    if skill_id.is_empty() {
        return all();
    }
    lock().iter()
        .filter(|e| e.skill == skill_id)
        .cloned()
        .collect()
}

pub fn by_difficulty(level: i32) -> Vec<Reference> {
    lock().iter()
        .filter(|e| e.difficulty == level)
        .cloned()
        .collect()
}

pub fn by_id(id: &str) -> Option<Reference> {
    lock().iter().find(|e| e.id == id).cloned()
}

/// 最近用过的 N 张（按最后使用时间倒序）
pub fn recent_used(n: usize) -> Vec<Reference> {
    let mut v: Vec<Reference> = lock()
        .iter()
        .filter(|e| !e.last_used.is_empty())
        .cloned()
        .collect();
    v.sort_by(|a, b| b.last_used.cmp(&a.last_used));
    v.truncate(n);
    v
}

/// 纯随机（不避开最近用过的）
pub fn random_reference(skill_id: &str) -> Option<Reference> {
    random_avoid_recent(skill_id, 0)
}

/// 随机抽一张，避开最近 `avoid` 张用过的
pub fn random_avoid_recent(skill_id: &str, avoid: usize) -> Option<Reference> {
    let pool = by_skill(skill_id);
    if pool.is_empty() {
        return None;
    }
    let recent: Vec<String> = recent_used(avoid).into_iter().map(|e| e.id).collect();
    let mut filtered: Vec<Reference> = pool
        .iter()
        .filter(|e| !recent.contains(&e.id))
        .cloned()
        .collect();
    if filtered.is_empty() {
        filtered = pool;
    }
    let idx = pseudo_random(filtered.len());
    filtered.get(idx).cloned()
}

/// 用时间戳做种子，避免引入 rand 依赖；够随机且无状态
fn pseudo_random(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64 ^ d.as_secs())
        .unwrap_or(0);
    (nanos % n as u64) as usize
}

/// 标记一次使用
pub fn record_use(id: &str) {
    let mut list = lock();
    if let Some(e) = list.iter_mut().find(|e| e.id == id) {
        e.last_used = chrono::Local::now().to_rfc3339();
        e.use_count += 1;
    }
    drop(list);
    persist_usage();
}

/// 导入一张用户参考图，返回新条目
pub fn import_image(
    source_path: &str,
    skill_id: &str,
    difficulty: i32,
) -> Result<Reference, String> {
    let img = super::image::Img::from_path(source_path)?;
    let dir = user_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建目录失败：{e}"))?;

    let stem = PathBuf::from(source_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "reference".to_string());
    let mut fname = format!("{stem}.png");
    let mut n = 1;
    while dir.join(&fname).exists() && n < 1000 {
        fname = format!("{stem}_{n}.png");
        n += 1;
    }
    img.save_png(&dir.join(&fname).to_string_lossy())?;

    let mut list = lock();
    let mut id = format!("user_{stem}");
    let mut k = 1;
    while list.iter().any(|e| e.id == id) {
        id = format!("user_{stem}_{k}");
        k += 1;
    }
    let e = Reference {
        id,
        path: fname,
        skill: skill_id.to_string(),
        difficulty: difficulty.clamp(0, 2),
        width: img.width,
        height: img.height,
        name: stem,
        source: Source::User,
        last_used: String::new(),
        use_count: 0,
    };
    list.push(e.clone());
    drop(list);
    persist_index();
    Ok(e)
}

pub fn remove_user(id: &str) -> Result<(), String> {
    let mut list = lock();
    let Some(pos) = list.iter().position(|e| e.id == id && e.is_user()) else {
        return Err("找不到这张参考图，或它属于内置库".into());
    };
    let e = list.remove(pos);
    let abs = user_dir().join(&e.path);
    let _ = std::fs::remove_file(abs);
    drop(list);
    persist_index();
    Ok(())
}

/// 把用户库条目写回 `index.json`（Qt 版的行为一致：用户库也有自己的索引）
fn persist_index() {
    #[derive(Serialize)]
    struct Out<'a> {
        references: Vec<OutEntry<'a>>,
    }
    #[derive(Serialize)]
    struct OutEntry<'a> {
        id: &'a str,
        path: &'a str,
        skill: &'a str,
        difficulty: i32,
        w: u32,
        h: u32,
        name: &'a str,
    }
    let list = lock();
    let references: Vec<OutEntry> = list
        .iter()
        .filter(|e| e.is_user())
        .map(|e| OutEntry {
            id: &e.id,
            path: &e.path,
            skill: &e.skill,
            difficulty: e.difficulty,
            w: e.width,
            h: e.height,
            name: &e.name,
        })
        .collect();
    let dir = user_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(text) = serde_json::to_string_pretty(&Out { references }) {
        let _ = std::fs::write(dir.join("index.json"), text);
    }
}

/// 内置参考图的绝对路径（前端静态资源目录下的相对路径）
pub fn builtin_asset_dir() -> String {
    "assets/learn/references".to_string()
}

/// 用户参考图的绝对路径
pub fn user_reference_abs(path: &str) -> String {
    user_dir().join(path).to_string_lossy().to_string()
}

pub fn user_dir_string() -> String {
    user_dir().to_string_lossy().to_string()
}
