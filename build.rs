// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 构建脚本。
//!
//! 除了 Tauri 自带的资源打包，这里还做一件额外的事：
//! 原版开源包里的 `resources/learn/references/index.json` 列了 48 张参考图，
//! 但实际只随包发布了 `level1_basic` 的 10 张，其余 38 条指向不存在的目录。
//! 直接把这 48 条塞给前端，学习中心会有 38 张缩略图加载失败。
//!
//! 所以这里在构建期扫描 `ui/public/assets/learn/references/` 下真实存在的文件，
//! 生成一份只含「确实有图」的索引到 `OUT_DIR/builtin_references.json`，
//! 再由 `core::references` 用 `include_str!` 编译进去。

use std::{env, fs, path::Path};

fn main() {
    generate_reference_index();
    tauri_build::build();
}

fn generate_reference_index() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let asset_dir = Path::new(&manifest).join("ui/public/assets/learn/references");
    let index_path = asset_dir.join("index.json");
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("builtin_references.json");

    // 索引文件本身变化时要重跑
    println!("cargo:rerun-if-changed={}", index_path.display());
    println!("cargo:rerun-if-changed={}", asset_dir.display());

    let raw = match fs::read_to_string(&index_path) {
        Ok(s) => s,
        Err(_) => {
            // 资源目录缺失（比如只 checkout 了 Rust 侧），写个空索引兜底
            let _ = fs::write(&out, "{\"references\":[]}");
            return;
        }
    };

    let parsed: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(_) => {
            let _ = fs::write(&out, "{\"references\":[]}");
            return;
        }
    };

    let empty = Vec::new();
    let entries = parsed
        .get("references")
        .and_then(|v| v.as_array())
        .unwrap_or(&empty);

    let kept: Vec<&serde_json::Value> = entries
        .iter()
        .filter(|e| {
            let rel = e.get("path").and_then(|v| v.as_str()).unwrap_or("");
            !rel.is_empty() && asset_dir.join(rel).is_file()
        })
        .collect();

    let total = entries.len();
    let missing = total - kept.len();
    if missing > 0 {
        println!(
            "cargo:warning=参考图索引有 {missing} 条指向不存在的文件，已从内置库中剔除（保留 {} / {total}）",
            kept.len()
        );
    }

    let json = serde_json::json!({ "references": kept });
    let _ = fs::write(&out, serde_json::to_string(&json).unwrap_or_else(|_| "{\"references\":[]}".into()));
}
