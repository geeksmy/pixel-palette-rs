// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 学习相关的持久化存储。
//!
//! Qt 版用 SQLite（`learning_center.db` / `practice_log.db`）。重写版改用 JSON 文件，
//! 数据量很小（几千条以内），换来零原生依赖与可读性。字段名保持与 Qt 版一一对应。

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

fn lock<T>(m: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn read_json<T: for<'a> Deserialize<'a> + Default>(path: &PathBuf) -> T {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn write_json<T: Serialize>(path: &PathBuf, value: &T) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let _ = std::fs::write(path, text);
    }
}

// ============================================================================
//  技能树
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub category: String,
    pub level: i32,
    pub prereq: Vec<String>,
    pub pass_threshold: f64,
    pub hint: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillProgress {
    pub id: String,
    pub best_accuracy: f64,
    pub last_accuracy: f64,
    pub recent_accuracy: f64,
    pub attempt_count: i32,
    pub pass_count: i32,
    pub passed: bool,
    pub unlocked_at: String,
    pub passed_at: String,
    /// 手动跳过（passed = true 但 attempt_count = 0）
    pub skipped: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SkillView {
    #[serde(flatten)]
    pub skill: Skill,
    pub progress: SkillProgress,
    pub unlocked: bool,
    pub is_skipped: bool,
    pub requirement: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    Normal,
    Strict,
}

impl Default for Difficulty {
    fn default() -> Self {
        Difficulty::Normal
    }
}

impl Difficulty {
    pub fn name(&self) -> &'static str {
        match self {
            Difficulty::Easy => "简单",
            Difficulty::Normal => "普通",
            Difficulty::Strict => "严格",
        }
    }
    /// 系数：Easy 0.5 / Normal 1.0 / Strict 2.0
    pub fn factor(&self) -> f64 {
        match self {
            Difficulty::Easy => 0.5,
            Difficulty::Normal => 1.0,
            Difficulty::Strict => 2.0,
        }
    }
}

/// 技能定义，逐条照搬 Qt 版 `SkillTree::seedSkills()`
pub fn all_skills() -> Vec<Skill> {
    fn s(
        id: &str,
        name: &str,
        cat: &str,
        level: i32,
        prereq: &str,
        th: f64,
        hint: &str,
    ) -> Skill {
        Skill {
            id: id.into(),
            name: name.into(),
            category: cat.into(),
            level,
            prereq: prereq
                .split(',')
                .map(|x| x.trim())
                .filter(|x| !x.is_empty())
                .map(|x| x.to_string())
                .collect(),
            pass_threshold: th,
            hint: hint.into(),
        }
    }
    vec![
        s("basic.solid", "纯色填充", "基础", 1, "", 0.85, "画一个 16×16 的纯色方块"),
        s("basic.line", "直线", "基础", 1, "basic.solid", 0.85, "画水平、垂直、45° 直线各一条"),
        s("basic.circle", "圆形", "基础", 1, "basic.line", 0.82, "画 8×8、16×16 圆各一个"),
        s("basic.rect", "矩形与方框", "基础", 1, "basic.line", 0.85, "画空心和实心矩形"),
        s("outline.basic", "基础轮廓", "轮廓", 2, "basic.circle", 0.82, "临摹简单的物体轮廓"),
        s("outline.closed", "封闭轮廓", "轮廓", 2, "outline.basic", 0.82, "确保轮廓无缺口"),
        s("outline.1px", "1像素描边", "轮廓", 2, "outline.closed", 0.80, "给图形加 1 像素描边"),
        s("value.2step", "2 阶明暗", "明暗", 2, "basic.solid", 0.82, "用亮+暗两色表现简单物体"),
        s("value.3step", "3 阶明暗", "明暗", 2, "value.2step", 0.80, "用亮+中+暗三色表现立体感"),
        s("value.lightsrc", "单方向光", "明暗", 2, "value.3step", 0.78, "指定光源方向画明暗"),
        s("color.hue", "色相基础", "颜色", 3, "basic.solid", 0.82, "理解色相环"),
        s("color.saturate", "饱和度", "颜色", 3, "color.hue", 0.80, "调整画面饱和度"),
        s("color.temp", "冷暖对比", "颜色", 3, "color.saturate", 0.78, "用冷暖表现氛围"),
        s("color.harmony", "配色和谐", "颜色", 3, "color.temp", 0.76, "应用互补/类似配色"),
        s("detail.highlight", "高光", "细节", 3, "value.3step", 0.80, "加 1-2 像素高光"),
        s("detail.shadow", "阴影", "细节", 3, "value.3step", 0.80, "画投影和接触阴影"),
        s("detail.texture", "基础纹理", "细节", 3, "detail.highlight", 0.78, "用抖动表现材质"),
        s("scene.simple", "简单场景", "场景", 4, "color.harmony,detail.shadow", 0.75, "画 32×32 小场景"),
        s("scene.depth", "景深", "场景", 4, "scene.simple", 0.73, "用明度/饱和度表现远近"),
        s("scene.atmos", "氛围", "场景", 4, "scene.depth", 0.72, "用色调统一画面"),
        s("anim.bounce", "弹跳", "动画", 4, "detail.highlight", 0.78, "4 帧弹跳循环"),
        s("anim.walk", "走路循环", "动画", 4, "anim.bounce", 0.75, "4-6 帧走路"),
        s("anim.squash", "挤压拉伸", "动画", 4, "anim.bounce", 0.76, "表现重量感"),
        s("adv.character", "原创角色", "进阶", 5, "scene.atmos,anim.walk", 0.70, "原创 32×32 角色"),
        s("adv.expression", "表情", "进阶", 5, "adv.character", 0.72, "4 种表情"),
        s("adv.effect", "特效", "进阶", 5, "detail.texture", 0.72, "火焰/水/魔法"),
        s("adv.lighting", "复杂光照", "进阶", 5, "scene.atmos", 0.70, "多点光源"),
        s("adv.tilemap", "平铺地图", "进阶", 5, "scene.depth", 0.72, "可无缝平铺的地图"),
        s("adv.pixelperfect", "像素完美", "进阶", 5, "adv.lighting", 0.75, "无碎线、无断线"),
    ]
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillState {
    pub difficulty: Difficulty,
    pub progress: Vec<SkillProgress>,
}

fn skill_file() -> PathBuf {
    super::paths::data_dir().join("skill_progress.json")
}

fn skill_state() -> &'static Mutex<SkillState> {
    static S: Mutex<SkillState> = Mutex::new(SkillState {
        difficulty: Difficulty::Normal,
        progress: Vec::new(),
    });
    // Difficulty 没有 const Default，这里用显式初始化绕开
    &S
}

pub fn init_skills() {
    let loaded: SkillState = read_json(&skill_file());
    *lock(skill_state()) = loaded;
}

pub fn skills_view() -> Vec<SkillView> {
    let state = lock(skill_state()).clone();
    let all = all_skills();
    // 先算出每个技能的进度，再判定解锁（解锁依赖前置技能的进度）
    let find = |id: &str| -> SkillProgress {
        state
            .progress
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .unwrap_or_default()
    };

    let factor = state.difficulty.factor();
    let req_attempts = |level: i32| -> i32 {
        let base = match level {
            2 => 2,
            3 => 3,
            4 => 3,
            5 => 4,
            _ => 0,
        };
        ((base as f64) * factor).ceil() as i32
    };

    all.iter()
        .map(|sk| {
            let p = find(&sk.id);
            let unlocked = if sk.level <= 1 {
                true
            } else {
                sk.prereq.iter().all(|pre| {
                    let pp = find(pre);
                    match sk.level {
                        2 => pp.attempt_count >= req_attempts(2),
                        3 => {
                            pp.attempt_count >= req_attempts(3)
                                && pp.passed
                        }
                        4 => {
                            pp.attempt_count >= req_attempts(4)
                                && pp.passed
                                && pp.best_accuracy >= sk.pass_threshold - 0.05
                        }
                        _ => {
                            pp.attempt_count >= req_attempts(5)
                                && pp.passed
                                && pp.pass_count >= 2
                        }
                    }
                })
            };
            let requirement = if sk.level <= 1 {
                "无前置，永远解锁".to_string()
            } else if unlocked {
                "已解锁".to_string()
            } else {
                format!(
                    "需要先练：{}",
                    sk.prereq
                        .iter()
                        .map(|id| all
                            .iter()
                            .find(|x| &x.id == id)
                            .map(|x| x.name.clone())
                            .unwrap_or_else(|| id.clone()))
                        .collect::<Vec<_>>()
                        .join("、")
                )
            };
            SkillView {
                skill: sk.clone(),
                progress: p.clone(),
                unlocked,
                is_skipped: p.passed && p.attempt_count == 0,
                requirement,
            }
        })
        .collect()
}

pub fn update_skill_progress(skill_id: &str, accuracy: f64) -> Result<SkillProgress, String> {
    let skills = all_skills();
    let Some(skill) = skills.iter().find(|s| s.id == skill_id) else {
        return Err(format!("技能不存在：{skill_id}"));
    };
    let mut state = lock(skill_state());
    if let Some(p) = state.progress.iter_mut().find(|p| p.id == skill_id) {
        p.last_accuracy = accuracy;
        p.recent_accuracy = accuracy;
        p.attempt_count += 1;
        if accuracy > p.best_accuracy {
            p.best_accuracy = accuracy;
        }
        if accuracy >= skill.pass_threshold && !p.passed {
            p.passed = true;
            p.pass_count += 1;
            p.passed_at = chrono::Local::now().to_rfc3339();
        } else if accuracy >= skill.pass_threshold {
            p.pass_count += 1;
        }
        let out = p.clone();
        write_json(&skill_file(), &*state);
        return Ok(out);
    }
    let p = SkillProgress {
        id: skill_id.to_string(),
        best_accuracy: accuracy,
        last_accuracy: accuracy,
        recent_accuracy: accuracy,
        attempt_count: 1,
        pass_count: if accuracy >= skill.pass_threshold { 1 } else { 0 },
        passed: accuracy >= skill.pass_threshold,
        unlocked_at: chrono::Local::now().to_rfc3339(),
        passed_at: if accuracy >= skill.pass_threshold {
            chrono::Local::now().to_rfc3339()
        } else {
            String::new()
        },
        skipped: false,
    };
    state.progress.push(p.clone());
    write_json(&skill_file(), &*state);
    Ok(p)
}

pub fn skip_skill(skill_id: &str) -> Result<(), String> {
    let mut state = lock(skill_state());
    if !state.progress.iter().any(|p| p.id == skill_id) {
        state.progress.push(SkillProgress {
            id: skill_id.to_string(),
            passed: true,
            skipped: true,
            ..Default::default()
        });
    } else if let Some(p) = state.progress.iter_mut().find(|p| p.id == skill_id) {
        p.passed = true;
        p.skipped = true;
        p.attempt_count = 0;
    }
    write_json(&skill_file(), &*state);
    Ok(())
}

pub fn set_difficulty(d: Difficulty) {
    let mut state = lock(skill_state());
    state.difficulty = d;
    write_json(&skill_file(), &*state);
}

pub fn difficulty() -> Difficulty {
    lock(skill_state()).difficulty
}

pub fn reset_skills() {
    let mut state = lock(skill_state());
    state.progress.clear();
    write_json(&skill_file(), &*state);
}

// ============================================================================
//  练习记录（DrawRecordStore）
// ============================================================================

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DrawRecord {
    pub id: String,
    /// ISO8601
    pub time: String,
    pub reference_id: String,
    pub reference_path: String,
    pub user_path: String,
    pub canvas_w: i32,
    pub canvas_h: i32,
    pub accuracy: f64,
    pub same_count: i32,
    pub extra_count: i32,
    pub missing_count: i32,
    pub color_err_count: i32,
    pub offset_x: f64,
    pub offset_y: f64,
    pub value_diff: f64,
    pub ref_avg_value: f64,
    pub usr_avg_value: f64,
    pub skill_id: String,
    pub duration_sec: i32,
    pub stars: i32,
    pub note: String,
}

fn records_file() -> PathBuf {
    super::paths::data_dir().join("draw_records.json")
}

pub fn load_records() -> Vec<DrawRecord> {
    let mut v: Vec<DrawRecord> = read_json(&records_file());
    v.sort_by(|a, b| b.time.cmp(&a.time));
    v
}

pub fn add_record(mut r: DrawRecord) -> DrawRecord {
    let mut all = load_records();
    if r.id.is_empty() {
        r.id = uuid::Uuid::new_v4().to_string();
    }
    if r.time.is_empty() {
        r.time = chrono::Local::now().to_rfc3339();
    }
    all.push(r.clone());
    write_json(&records_file(), &all);
    r
}

pub fn delete_record(id: &str) {
    let mut all = load_records();
    all.retain(|r| r.id != id);
    write_json(&records_file(), &all);
}

pub fn clear_records() {
    write_json(&records_file(), &Vec::<DrawRecord>::new());
}

// ============================================================================
//  练习日志（PracticeLog）
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PracticeEntry {
    /// "2026-09-11"
    pub date: String,
    pub duration_min: i32,
    pub width: i32,
    pub height: i32,
    pub color_count: i32,
    pub rating: i32,
    pub note: String,
}

impl Default for PracticeEntry {
    fn default() -> Self {
        PracticeEntry {
            date: String::new(),
            duration_min: 0,
            width: 0,
            height: 0,
            color_count: 0,
            rating: 3,
            note: String::new(),
        }
    }
}

fn practice_file() -> PathBuf {
    super::paths::data_dir().join("practice_log.json")
}

pub fn load_practice() -> Vec<PracticeEntry> {
    let mut v: Vec<PracticeEntry> = read_json(&practice_file());
    v.sort_by(|a, b| b.date.cmp(&a.date));
    v
}

pub fn add_practice(mut e: PracticeEntry) -> PracticeEntry {
    if e.date.is_empty() {
        e.date = chrono::Local::now().format("%Y-%m-%d").to_string();
    }
    let mut all = load_practice();
    all.push(e.clone());
    write_json(&practice_file(), &all);
    e
}

pub fn remove_practice(date: &str) {
    let mut all = load_practice();
    all.retain(|e| e.date != date);
    write_json(&practice_file(), &all);
}

pub fn clear_practice() {
    write_json(&practice_file(), &Vec::<PracticeEntry>::new());
}

// ============================================================================
//  番茄钟统计
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PomodoroSession {
    pub id: String,
    /// ISO8601
    pub started_at: String,
    pub minutes: i32,
    pub task: String,
    pub completed: bool,
}

impl Default for PomodoroSession {
    fn default() -> Self {
        PomodoroSession {
            id: String::new(),
            started_at: String::new(),
            minutes: 25,
            task: String::new(),
            completed: false,
        }
    }
}

fn pomodoro_file() -> PathBuf {
    super::paths::data_dir().join("pomodoro_sessions.json")
}

pub fn load_pomodoros() -> Vec<PomodoroSession> {
    read_json(&pomodoro_file())
}

pub fn add_pomodoro(mut p: PomodoroSession) -> PomodoroSession {
    if p.id.is_empty() {
        p.id = uuid::Uuid::new_v4().to_string();
    }
    if p.started_at.is_empty() {
        p.started_at = chrono::Local::now().to_rfc3339();
    }
    let mut all = load_pomodoros();
    all.push(p.clone());
    write_json(&pomodoro_file(), &all);
    p
}

pub fn clear_pomodoros() {
    write_json(&pomodoro_file(), &Vec::<PomodoroSession>::new());
}

#[derive(Clone, Debug, Serialize)]
pub struct PomodoroStatsData {
    pub daily_minutes: Vec<i32>,
    pub daily_pomodoros: Vec<i32>,
    pub labels: Vec<String>,
    pub total_minutes: i32,
    pub total_pomodoros: i32,
    pub streak: i32,
    pub by_task: Vec<(String, i32)>,
}

pub fn pomodoro_stats(days: usize) -> PomodoroStatsData {
    let days = days.clamp(1, 365);
    let sessions = load_pomodoros();
    let today = chrono::Local::now().date_naive();
    let mut daily_minutes = vec![0i32; days];
    let mut daily_pomodoros = vec![0i32; days];
    let mut labels = Vec::with_capacity(days);
    let mut by_task: std::collections::HashMap<String, i32> = Default::default();

    for i in 0..days {
        let d = today - chrono::Duration::days((days - 1 - i) as i64);
        labels.push(d.format("%m-%d").to_string());
    }

    for s in &sessions {
        if !s.completed {
            continue;
        }
        let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s.started_at) else {
            continue;
        };
        let d = dt.with_timezone(&chrono::Local).date_naive();
        let diff = (today - d).num_days();
        if diff >= 0 && (diff as usize) < days {
            let idx = days - 1 - diff as usize;
            daily_minutes[idx] += s.minutes;
            daily_pomodoros[idx] += 1;
        }
        let key = if s.task.trim().is_empty() {
            "未命名任务".to_string()
        } else {
            s.task.clone()
        };
        *by_task.entry(key).or_insert(0) += s.minutes;
    }

    let total_minutes = daily_minutes.iter().sum();
    let total_pomodoros = daily_pomodoros.iter().sum();
    // 连续打卡：从今天回溯，遇到 0 分钟即停止
    let mut streak = 0;
    for i in (0..days).rev() {
        if daily_minutes[i] > 0 {
            streak += 1;
        } else {
            break;
        }
    }

    let mut by_task: Vec<(String, i32)> = by_task.into_iter().collect();
    by_task.sort_by(|a, b| b.1.cmp(&a.1));

    PomodoroStatsData {
        daily_minutes,
        daily_pomodoros,
        labels,
        total_minutes,
        total_pomodoros,
        streak,
        by_task,
    }
}

// ============================================================================
//  我的调色板（PaletteVault）
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct VaultPalette {
    pub name: String,
    pub source: String,
    pub note: String,
    pub colors: Vec<String>,
    pub created_at: String,
}

impl Default for VaultPalette {
    fn default() -> Self {
        VaultPalette {
            name: String::new(),
            source: String::new(),
            note: String::new(),
            colors: Vec::new(),
            created_at: String::new(),
        }
    }
}

fn vault_file() -> PathBuf {
    super::paths::data_dir().join("my_palettes.json")
}

pub fn load_vault() -> Vec<VaultPalette> {
    read_json(&vault_file())
}

pub fn add_vault(mut p: VaultPalette) -> Result<VaultPalette, String> {
    if p.colors.is_empty() {
        return Err("调色板不能为空".into());
    }
    let mut all = load_vault();
    if all
        .iter()
        .any(|x| x.source == p.source && x.colors == p.colors)
    {
        return Err("这份调色板已经收藏过了".into());
    }
    if p.name.trim().is_empty() {
        p.name = format!("{} · {}", p.source, p.colors.join(" "));
    }
    if p.created_at.is_empty() {
        p.created_at = chrono::Local::now().to_rfc3339();
    }
    all.push(p.clone());
    write_json(&vault_file(), &all);
    Ok(p)
}

pub fn remove_vault(index: usize) -> Result<(), String> {
    let mut all = load_vault();
    if index >= all.len() {
        return Err("索引超出范围".into());
    }
    all.remove(index);
    write_json(&vault_file(), &all);
    Ok(())
}

pub fn clear_vault() {
    write_json(&vault_file(), &Vec::<VaultPalette>::new());
}

// ============================================================================
//  作品仓库（ArtworkStore）
// ============================================================================

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Artwork {
    pub id: String,
    pub time: String,
    pub image_path: String,
    pub thumbnail_path: String,
    pub title: String,
    pub note: String,
    pub width: i32,
    pub height: i32,
    pub color_count: i32,
    /// "correction" / "import" / "original"
    pub source: String,
    pub reference_id: String,
    pub skill_id: String,
    pub accuracy: f64,
    /// 1–6，0 = 未指定
    pub stage_index: i32,
}

fn artwork_file() -> PathBuf {
    super::paths::data_dir().join("artworks.json")
}

pub fn load_artworks() -> Vec<Artwork> {
    let mut v: Vec<Artwork> = read_json(&artwork_file());
    v.sort_by(|a, b| b.time.cmp(&a.time));
    v
}

pub fn add_artwork(mut a: Artwork) -> Artwork {
    if a.id.is_empty() {
        a.id = uuid::Uuid::new_v4().to_string();
    }
    if a.time.is_empty() {
        a.time = chrono::Local::now().to_rfc3339();
    }
    let mut all = load_artworks();
    all.push(a.clone());
    write_json(&artwork_file(), &all);
    a
}

pub fn delete_artwork(id: &str) {
    let mut all = load_artworks();
    all.retain(|a| a.id != id);
    write_json(&artwork_file(), &all);
}
