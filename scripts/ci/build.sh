#!/usr/bin/env bash
# 单平台构建入口。用法：bash scripts/ci/build.sh <platform>
#   macos-arm64 | macos-x64 | linux-x64 | windows-x64
#
# 由 .github/workflows/release.yml 调用；本地也可直接跑（需已装 Rust / Node）。
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

PLATFORM="${1:-}"
[[ -n "$PLATFORM" ]] || die "用法: build.sh <macos-arm64|macos-x64|linux-x64|windows-x64>"

ROOT="$(repo_root)"
cd "$ROOT"

log "构建平台：$PLATFORM"
# 云端镜像通常没有 Rust；ensure_toolchain 会按需安装并校验 node
ensure_toolchain

# tag 触发时用 tag 名定版本，否则沿用仓库里的版本
# 用 resolve_tag 而不是直接读 GITHUB_REF_NAME：本地手动跑时没有这个变量，
# resolve_tag 会回落到 git describe 或 Cargo 版本。
apply_version "$(derive_version "$(resolve_tag)")"

build_frontend

# 各平台的 rust target 与 tauri bundle 目标
TAURI_TARGET_ARGS=()
BUNDLE_TARGETS=""
case "$PLATFORM" in
  macos-arm64)
    rustup target add aarch64-apple-darwin
    TAURI_TARGET_ARGS=(--target aarch64-apple-darwin)
    # 只让 tauri 出 .app；dmg 自己用 hdiutil 打（tauri 的 bundle_dmg.sh 依赖
    # AppleScript 驱动 Finder，CI / 无 GUI 会话下会卡死或失败）
    BUNDLE_TARGETS="app"
    ;;
  macos-x64)
    rustup target add x86_64-apple-darwin
    TAURI_TARGET_ARGS=(--target x86_64-apple-darwin)
    BUNDLE_TARGETS="app"
    ;;
  linux-x64)
    rustup target add x86_64-unknown-linux-gnu
    TAURI_TARGET_ARGS=(--target x86_64-unknown-linux-gnu)
    BUNDLE_TARGETS="deb,appimage"
    ;;
  windows-x64)
    rustup target add x86_64-pc-windows-msvc
    TAURI_TARGET_ARGS=(--target x86_64-pc-windows-msvc)
    BUNDLE_TARGETS="nsis,msi"
    ;;
  *)
    die "未知平台: $PLATFORM"
    ;;
esac

# macOS 未提供正式签名时用 ad-hoc 签名，保证本机/CI 产物能直接打开
if [[ "$PLATFORM" == macos-* && -z "${APPLE_SIGNING_IDENTITY:-}" ]]; then
  export APPLE_SIGNING_IDENTITY="-"
  log "未配置 APPLE_SIGNING_IDENTITY，使用 ad-hoc 签名"
fi

log "开始 tauri build（bundle: ${BUNDLE_TARGETS}）"
# tauri CLI 从仓库根运行：Cargo.toml 在根，前端在 ui/（tauri.conf.json 的 frontendDist 指向 ui/dist）
TAURI_BIN="$ROOT/ui/node_modules/.bin/tauri"
if [[ ! -x "$TAURI_BIN" ]]; then
  # Windows 上 npm 只保证生成 tauri.cmd，没有可直接执行的 shell 垫片
  if [[ -f "$TAURI_BIN.cmd" ]]; then
    TAURI_BIN="$TAURI_BIN.cmd"
  else
    die "找不到 tauri CLI（ui/node_modules/.bin/tauri），请先执行 npm ci"
  fi
fi
"$TAURI_BIN" build "${TAURI_TARGET_ARGS[@]}" --bundles "$BUNDLE_TARGETS"

# macOS 额外用 hdiutil 打 dmg：放进 .app 和 /Applications 软链，用户拖拽安装
if [[ "$PLATFORM" == macos-* ]]; then
  make_dmg "$PLATFORM"
fi

collect "$PLATFORM"

log "构建完成：$PLATFORM"
