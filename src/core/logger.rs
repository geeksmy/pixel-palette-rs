// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 日志（对应 Qt 版 `core/logger.h/.cpp`）。
//!
//! 与 Qt 版的差异：Qt 用 `qInstallMessageHandler` 拦截全局消息，Rust 侧
//! 没有等价的全局钩子，所以这里实现为一个可 `log::Log` 后端 ——
//! 初始化后 `log::info!` 之类的宏会自动落盘，行为与 Qt 版对齐：
//!   * 文件 `<data>/logs/app_YYYYMMDD.log`
//!   * 单文件超过 10 MB 时滚动为 `.1`
//!   * 启动时清理 7 天前的旧日志
//!
//! 级别顺序 Debug < Info < Warn < Error < Fatal，与 Qt 版一致。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::Local;

/// 日志级别（数值越大越严重）
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
    Fatal = 4,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
            Level::Fatal => "FATAL",
        }
    }
}

const MAX_BYTES: u64 = 10 * 1024 * 1024;
const KEEP_DAYS: i64 = 7;

fn level() -> &'static Mutex<Level> {
    static L: Mutex<Level> = Mutex::new(Level::Info);
    &L
}

fn file_lock() -> &'static Mutex<()> {
    static L: Mutex<()> = Mutex::new(());
    &L
}

pub fn set_level(l: Level) {
    if let Ok(mut g) = level().lock() {
        *g = l;
    }
}

pub fn get_level() -> Level {
    level().lock().map(|g| *g).unwrap_or(Level::Info)
}

fn today_path() -> PathBuf {
    let d = Local::now().format("%Y%m%d").to_string();
    super::paths::logs_dir().join(format!("app_{d}.log"))
}

/// 删除 7 天前的日志文件
pub fn cleanup_old() {
    let dir = super::paths::logs_dir();
    let Ok(rd) = fs::read_dir(&dir) else {
        return;
    };
    let now = Local::now();
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) != Some("log") {
            continue;
        }
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        // app_20260101.log
        let stem = name.trim_start_matches("app_").trim_end_matches(".log");
        let Ok(d) = chrono::NaiveDate::parse_from_str(stem, "%Y%m%d") else {
            continue;
        };
        let days = (now.date_naive() - d).num_days();
        if days > KEEP_DAYS {
            let _ = fs::remove_file(&p);
        }
    }
}

fn rotate_if_needed(path: &PathBuf) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() < MAX_BYTES {
        return;
    }
    let mut bak = path.clone();
    bak.set_extension("log.1");
    let _ = fs::rename(path, bak);
}

/// 写一行日志
pub fn write(l: Level, category: &str, message: &str) {
    if l < get_level() {
        return;
    }
    let _g = file_lock().lock();
    let dir = super::paths::logs_dir();
    let _ = fs::create_dir_all(&dir);
    let path = today_path();
    rotate_if_needed(&path);

    let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    let cat = if category.is_empty() { "App" } else { category };
    let line = format!("{ts} [{}] [{cat}] {message}\n", l.label());
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// 便捷宏使用的函数式入口
pub fn debug(category: &str, message: &str) {
    write(Level::Debug, category, message);
}
pub fn info(category: &str, message: &str) {
    write(Level::Info, category, message);
}
pub fn warn(category: &str, message: &str) {
    write(Level::Warn, category, message);
}
pub fn error(category: &str, message: &str) {
    write(Level::Error, category, message);
}

/// 启动时调用：清理旧日志 + 写一条启动记录
pub fn init(l: Level) {
    set_level(l);
    cleanup_old();
    info("App", "PixelPalette 启动");
}

/// 读取今天的日志尾部（设置页的「查看日志」用）
pub fn tail(max_lines: usize) -> Vec<String> {
    let Ok(text) = fs::read_to_string(today_path()) else {
        return Vec::new();
    };
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(max_lines);
    all[start..].iter().map(|s| s.to_string()).collect()
}

pub fn log_file_path() -> String {
    today_path().to_string_lossy().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ordering() {
        assert!(Level::Debug < Level::Info);
        assert!(Level::Warn < Level::Error);
        assert_eq!(Level::Fatal.label(), "FATAL");
    }
}
