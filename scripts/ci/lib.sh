#!/usr/bin/env bash
# 构建脚本共用的辅助函数（仅被 source，不单独执行）。
set -euo pipefail

log() { printf '\n\033[1;33m==> %s\033[0m\n' "$*"; }
die() { printf '\n\033[1;31m[x] %s\033[0m\n' "$*" >&2; exit 1; }

# 补齐构建工具链：缺 rustup/cargo 就装，缺 node 直接报错（node 由镜像或构建机提供）
ensure_toolchain() {
  if ! command -v cargo >/dev/null 2>&1; then
    log "未检测到 cargo，安装 Rust 工具链"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env"
  fi
  command -v cargo >/dev/null 2>&1 || die "cargo 安装失败"
  command -v node  >/dev/null 2>&1 || die "缺少 node（>= 20），请在构建机上安装 Node.js"

  local node_major
  node_major="$(node -p 'process.versions.node.split(".")[0]')"
  [[ "$node_major" -ge 20 ]] || die "Node 版本过低（当前 $(node -v)），Vite 6 需要 >= 20"

  log "cargo $(cargo --version | cut -d' ' -f2) / node $(node -v)"
}

# 解析当前构建对应的 tag：优先流水线变量，其次 git 精确 tag，最后回落到 "v<Cargo 版本>"
resolve_tag() {
  local t="${GITEE_TAG:-${GITEE_REF_NAME:-}}"
  if [[ -z "$t" ]]; then
    t="$(git describe --tags --exact-match 2>/dev/null || true)"
  fi
  if [[ -z "$t" ]]; then
    t="v$(grep -m1 '^version' "$(repo_root)/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')"
  fi
  printf '%s' "$t"
}

# 仓库根目录（本文件位于 <root>/scripts/ci/）
repo_root() {
  local d
  d="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
  printf '%s' "$d"
}

# 从 tag 推导版本号：v1.8.0 / 1.8.0 / v1.8 → 1.8.0 / 1.8.0 / 1.8.0
# 缺省回落到 Cargo.toml 里的版本。
derive_version() {
  local tag="${1:-}" ver
  ver="${tag#v}"
  ver="${ver#V}"
  if [[ -z "$ver" ]]; then
    ver="$(grep -m1 '^version' "$(repo_root)/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')"
  fi
  # 只保留 x.y.z 形态，缺位补 0（"1.8" → "1.8.0"）
  local major minor patch
  IFS='.' read -r major minor patch <<< "$ver"
  printf '%s.%s.%s' "${major:-1}" "${minor:-0}" "${patch:-0}"
}

# 把版本写进 Cargo.toml / tauri.conf.json / ui/package.json，保证三处一致。
apply_version() {
  local ver="$1" root
  root="$(repo_root)"
  command -v node >/dev/null 2>&1 || die "需要 node 来改写版本号"
  node "$root/scripts/ci/set-version.mjs" "$ver"
  log "版本号已设为 $ver"
}

# 前端依赖 + 构建
build_frontend() {
  local root
  root="$(repo_root)"
  log "安装前端依赖"
  if [[ -f "$root/ui/package-lock.json" ]]; then
    ( cd "$root/ui" && npm ci --no-audit --no-fund )
  else
    ( cd "$root/ui" && npm install --no-audit --no-fund )
  fi
  log "构建前端"
  ( cd "$root/ui" && npm run build )
}

# 把产物收集到 dist-out/，文件名带上平台标签
# 用法：collect <platform-label>   e.g. collect macos-arm64
collect() {
  local label="$1" root out
  root="$(repo_root)"
  out="$root/dist-out"
  mkdir -p "$out"

  # tauri 在 target/<triple>/release/bundle 或 target/release/bundle
  local bases=("$root/target/release/bundle")
  for d in "$root"/target/*/release/bundle; do
    [[ -d "$d" ]] && bases+=("$d")
  done

  local found=0
  for base in "${bases[@]}"; do
    [[ -d "$base" ]] || continue
    while IFS= read -r -d '' f; do
      local name
      name="$(basename "$f")"
      cp -f "$f" "$out/${name%.*}-${label}.${name##*.}"
      found=$((found + 1))
    done < <(find "$base" -type f \( -name '*.dmg' -o -name '*.app.tar.gz' -o -name '*.deb' -o -name '*.rpm' -o -name '*.AppImage' -o -name '*.msi' -o -name '*.exe' -o -name '*.nsis.zip' \) -print0)
  done

  [[ $found -gt 0 ]] || die "没有在 target/**/bundle 下找到任何安装包"
  log "已收集 $found 个产物到 dist-out/"
  ls -lh "$out"
}
