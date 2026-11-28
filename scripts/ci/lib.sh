#!/usr/bin/env bash
# 构建脚本共用的辅助函数（仅被 source，不单独执行）。
set -euo pipefail

log() { printf '\n\033[1;33m==> %s\033[0m\n' "$*"; }
die() { printf '\n\033[1;31m[x] %s\033[0m\n' "$*" >&2; exit 1; }

# 补齐构建工具链：缺 rustup/cargo 就装，缺 node 直接报错（node 由镜像或构建机提供）
ensure_toolchain() {
  # cargo 装在 ~/.cargo/bin，非交互 shell / CI 里常常还不在 PATH 上，先补上再判断
  if [[ -d "$HOME/.cargo/bin" ]]; then
    case ":$PATH:" in
      *":$HOME/.cargo/bin:"*) ;;
      *) export PATH="$HOME/.cargo/bin:$PATH" ;;
    esac
  fi

  if ! command -v cargo >/dev/null 2>&1; then
    log "未检测到 cargo，安装 Rust 工具链"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
  command -v cargo >/dev/null 2>&1 || die "cargo 安装失败"
  command -v node  >/dev/null 2>&1 || die "缺少 node（>= 20），请在构建机上安装 Node.js"

  local node_major
  node_major="$(node -p 'process.versions.node.split(".")[0]')"
  [[ "$node_major" -ge 20 ]] || die "Node 版本过低（当前 $(node -v)），Vite 6 需要 >= 20"

  log "cargo $(cargo --version | cut -d' ' -f2) / node $(node -v)"
}

# 解析当前构建对应的 tag：优先显式传入，其次各 CI 平台的变量，最后 git 精确 tag
# 回落到 "v<Cargo 版本>"。
#   RELEASE_TAG      我们自己在 workflow 里显式传的
#   GITHUB_REF_NAME  GitHub Actions 在 tag 触发时给的就是 tag 名
#   GITEE_BRANCH     Gitee Go 在 tag 触发时把 tag 名放在这里（没有 GITEE_REF_NAME）
resolve_tag() {
  local t="${RELEASE_TAG:-${GITEE_TAG:-${GITEE_REF_NAME:-${GITHUB_REF_NAME:-${GITEE_BRANCH:-}}}}}"
  # 分支触发的 GITEE_BRANCH 是 main/master 之类，不是 tag
  if [[ -n "$t" && ! "$t" =~ ^v?[0-9]+\.[0-9]+ ]]; then
    t=""
  fi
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

# 用 hdiutil 打 dmg。
# 不用 tauri 自带的 bundle_dmg.sh：它靠 AppleScript 让 Finder 排图标，
# 在无 GUI 会话（CI、ssh、无人值守构建机）上会卡住或直接失败。
# 用法：make_dmg <macos-arm64|macos-x64>
make_dmg() {
  local platform="$1" root app dmg_dir triple arch stage
  root="$(repo_root)"

  case "$platform" in
    macos-arm64) triple="aarch64-apple-darwin"; arch="aarch64" ;;
    macos-x64)   triple="x86_64-apple-darwin";  arch="x64" ;;
    *) die "make_dmg 不支持的平台: $platform" ;;
  esac

  app="$root/target/$triple/release/bundle/macos/PixelPalette.app"
  [[ -d "$app" ]] || die "找不到 $app"

  local ver
  ver="$(grep -m1 '^version' "$root/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')"
  dmg_dir="$root/target/$triple/release/bundle/dmg"
  stage="$root/target/dmgstage-$arch"

  log "打包 dmg（${arch}）"
  rm -rf "$stage"
  mkdir -p "$stage" "$dmg_dir"
  cp -R "$app" "$stage/"
  ln -s /Applications "$stage/Applications"

  rm -f "$dmg_dir/PixelPalette_${ver}_${arch}.dmg"
  hdiutil create -volname "PixelPalette" \
    -srcfolder "$stage" \
    -ov -format UDZO \
    "$dmg_dir/PixelPalette_${ver}_${arch}.dmg" >/dev/null

  rm -rf "$stage"
  log "dmg 已生成：$dmg_dir/PixelPalette_${ver}_${arch}.dmg"
}

# 把产物收集到 dist-out/，文件名换成稳定的规范名（不含版本号）。
# 用法：collect <platform-label>   e.g. collect macos-arm64
#
# 为什么用稳定名：Gitee Go 的 release@gitee 插件要求 assertFiles 写死相对路径，
# 不支持通配符，文件名里带版本号就没法在 yml 里静态写出来。
# 版本号体现在 Release 名称与 tag 上，不体现在文件名上。
collect() {
  local label="$1" root out triple base
  root="$(repo_root)"
  out="$root/dist-out"
  mkdir -p "$out"

  case "$label" in
    macos-arm64) triple="aarch64-apple-darwin" ;;
    macos-x64)   triple="x86_64-apple-darwin" ;;
    linux-x64)   triple="x86_64-unknown-linux-gnu" ;;
    windows-x64) triple="x86_64-pc-windows-msvc" ;;
    *)           triple="" ;;
  esac

  if [[ -n "$triple" && -d "$root/target/$triple/release/bundle" ]]; then
    base="$root/target/$triple/release/bundle"
  else
    base="$root/target/release/bundle"
  fi
  [[ -d "$base" ]] || die "找不到 bundle 目录：$base"

  # 规范名映射：源文件后缀 → 目标名
  canonical_name() {
    local file="$1" name ext
    name="$(basename "$file")"
    case "$name" in
      *.AppImage)   ext="AppImage" ;;
      *.app.tar.gz) ext="app.tar.gz" ;;
      *)            ext="${name##*.}" ;;
    esac
    case "$ext" in
      dmg)      printf 'PixelPalette-%s.dmg' "$label" ;;
      app.tar.gz) printf 'PixelPalette-%s.app.tar.gz' "$label" ;;
      deb)      printf 'PixelPalette-%s.deb' "$label" ;;
      rpm)      printf 'PixelPalette-%s.rpm' "$label" ;;
      AppImage) printf 'PixelPalette-%s.AppImage' "$label" ;;
      msi)      printf 'PixelPalette-%s.msi' "$label" ;;
      exe)      printf 'PixelPalette-%s-setup.exe' "$label" ;;
      zip)      printf 'PixelPalette-%s.nsis.zip' "$label" ;;
      *)        printf 'PixelPalette-%s.%s' "$label" "$ext" ;;
    esac
  }

  local found=0
  while IFS= read -r -d '' f; do
    local name dest
    name="$(basename "$f")"
    # hdiutil 的中间文件（rw.NNNN.xxx.dmg）不是最终产物，跳过
    case "$name" in rw.*) continue ;; esac
    dest="$(canonical_name "$f")"
    cp -f "$f" "$out/$dest"
    found=$((found + 1))
  done < <(find "$base" -type f \( -name '*.dmg' -o -name '*.app.tar.gz' -o -name '*.deb' -o -name '*.rpm' -o -name '*.AppImage' -o -name '*.msi' -o -name '*.exe' -o -name '*.nsis.zip' \) -print0)

  [[ $found -gt 0 ]] || die "没有在 $base 下找到任何安装包"
  log "已收集 $found 个产物到 dist-out/"
  ls -lh "$out"
}

# 把 dist-out/ 里的产物复制一份到仓库根目录。
# Gitee Go 的 release@gitee 插件按「源码根目录的相对路径」找附件，
# 根目录文件在阶段之间传递最稳（参考 Gitee 官方示例的做法）。
stage_artifacts() {
  local root f
  root="$(repo_root)"
  [[ -d "$root/dist-out" ]] || die "dist-out/ 不存在，先跑 build.sh"
  for f in "$root"/dist-out/*; do
    [[ -f "$f" ]] || continue
    cp -f "$f" "$root/"
  done
  log "产物已复制到仓库根目录（供 release@gitee 上传）"
  ls -lh "$root"/PixelPalette-* 2>/dev/null || true
}
