#!/usr/bin/env bash
# 把 dist-out/ 里的安装包上传到 Gitee Release。
#
# 需要环境变量：
#   GITEE_TOKEN   必填，Gitee 私人令牌（需 projects 权限）
#   GITEE_OWNER   可选，默认从 git remote 解析
#   GITEE_REPO    可选，默认从 git remote 解析
#   GITEE_TAG     可选，默认 git describe --tags --exact-match
#   GITEE_PRERELEASE 可选，true 则标记为预发布
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

ROOT="$(repo_root)"
OUT_DIR="$ROOT/dist-out"
API="https://gitee.com/api/v5"

[[ -n "${GITEE_TOKEN:-}" ]] || die "缺少 GITEE_TOKEN（在 Gitee 流水线的环境变量里配置）"
[[ -d "$OUT_DIR" ]] || die "dist-out/ 不存在，先跑 build.sh"

# owner/repo：优先用显式变量，其次解析 origin 的 ssh / https 地址
resolve_slug() {
  if [[ -n "${GITEE_OWNER:-}" && -n "${GITEE_REPO:-}" ]]; then
    printf '%s/%s' "$GITEE_OWNER" "$GITEE_REPO"
    return
  fi
  local url
  url="$(git -C "$ROOT" remote get-url origin 2>/dev/null || true)"
  [[ -n "$url" ]] || die "无法确定仓库地址，请设置 GITEE_OWNER / GITEE_REPO"
  # git@gitee.com:owner/repo.git → owner/repo
  url="${url#*gitee.com[:/]}"
  url="${url%.git}"
  printf '%s' "$url"
}

SLUG="$(resolve_slug)"
TAG="${GITEE_TAG:-$(git -C "$ROOT" describe --tags --exact-match 2>/dev/null || true)}"
[[ -n "$TAG" ]] || die "无法确定 tag，请设置 GITEE_TAG"
VER="$(derive_version "$TAG")"

log "发布仓库 ${SLUG}，tag ${TAG}，版本 $VER"

api() {
  local method="$1"; shift
  curl -sS -X "$method" "$@" -H "Content-Type: application/json"
}

# 取 release id（按 tag 查），查不到返回空
find_release_id() {
  api GET "$API/repos/$SLUG/releases/tags/$TAG?access_token=$GITEE_TOKEN" \
    | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{const j=JSON.parse(s);process.stdout.write(j.id?String(j.id):"")}catch{process.stdout.write("")}})'
}

# 发布说明：有 RELEASE_NOTES.md 用它，否则自动生成
build_body() {
  if [[ -f "$ROOT/RELEASE_NOTES.md" ]]; then
    node -e 'const fs=require("fs");process.stdout.write(JSON.stringify(fs.readFileSync(process.argv[1],"utf8")))' "$ROOT/RELEASE_NOTES.md"
    return
  fi
  local list=""
  for f in "$OUT_DIR"/*; do
    [[ -f "$f" ]] && list+="- $(basename "$f")"$'\n'
  done
  node -e 'process.stdout.write(JSON.stringify(process.argv[1]))' \
"PixelPalette ${TAG} — Rust + Tauri 重写版。

本版本与原仓库 v1.8 保持一致，按平台提供安装包：

${list}
**安装说明**

- macOS：打开 dmg，把 PixelPalette 拖进「应用程序」。未做公证签名，首次打开若提示
  「无法验证开发者」，请在 Finder 里右键 → 打开，或执行
  \`xattr -dr com.apple.quarantine /Applications/PixelPalette.app\`。
- Windows：运行 setup .exe（需系统自带 WebView2，Win10 1803+ 一般已内置）。
- Linux：deb 用 \`sudo dpkg -i\` 安装；AppImage 加执行权限后直接运行。

> 原作者：[像素鸦（zjwnbdbx）](https://gitee.com/zjwnbdbx) ·
> [原项目 pixel-palette-1.8-open](https://gitee.com/zjwnbdbx/pixel-palette-1.8-open)。"
}

ensure_release() {
  local id body
  id="$(find_release_id)"
  if [[ -n "$id" ]]; then
    log "Release 已存在（id=${id}），直接上传附件"
    printf '%s' "$id"
    return
  fi

  body="$(build_body)"
  local prerelease="false"
  [[ "${GITEE_PRERELEASE:-}" == "true" ]] && prerelease="true"

  local resp
  resp="$(api POST "$API/repos/$SLUG/releases" \
    -d "{\"access_token\":\"$GITEE_TOKEN\",\"tag_name\":\"$TAG\",\"name\":\"PixelPalette $TAG\",\"body\":$body,\"target_commitish\":\"$(git -C "$ROOT" rev-parse HEAD)\",\"prerelease\":$prerelease}")"

  id="$(printf '%s' "$resp" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{const j=JSON.parse(s);process.stdout.write(j.id?String(j.id):"")}catch{process.stdout.write("")}})')"

  # 并发建 Release 时可能被别的平台抢先建好，回查一次
  if [[ -z "$id" ]]; then
    sleep 2
    id="$(find_release_id)"
    [[ -n "$id" ]] || {
      printf '%s' "$resp" >&2
      die "创建 Release 失败"
    }
    log "Release 已由其他平台创建（id=${id}）"
  else
    log "已创建 Release（id=${id}）"
  fi
  printf '%s' "$id"
}

RELEASE_ID="$(ensure_release)"
[[ -n "$RELEASE_ID" ]] || die "拿不到 release id"

# 已上传的附件名，避免重复上传报错
existing="$(api GET "$API/repos/$SLUG/releases/$RELEASE_ID/attach_files?access_token=$GITEE_TOKEN" \
  | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{JSON.parse(s).forEach(f=>console.log(f.name))}catch{}})')"

uploaded=0
for f in "$OUT_DIR"/*; do
  [[ -f "$f" ]] || continue
  name="$(basename "$f")"
  if printf '%s\n' "$existing" | grep -qxF "$name"; then
    log "跳过已存在附件：$name"
    continue
  fi
  log "上传 ${name}（$(du -h "$f" | cut -f1)）"
  resp="$(curl -sS -X POST "$API/repos/$SLUG/releases/$RELEASE_ID/attach_files" \
    -F "access_token=$GITEE_TOKEN" \
    -F "file=@$f" )"
  if printf '%s' "$resp" | grep -q '"browser_download_url"'; then
    uploaded=$((uploaded + 1))
  else
    printf '  上传失败：%s\n' "$resp" >&2
    exit 1
  fi
done

log "发布完成：共上传 $uploaded 个附件 → https://gitee.com/$SLUG/releases/tag/$TAG"
