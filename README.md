# PixelPalette（Rust + Tauri 重写版）

> **原作者**：[像素鸦（zjwnbdbx）](https://gitee.com/zjwnbdbx)
>
> **原项目**：[pixel-palette-1.8-open](https://gitee.com/zjwnbdbx/pixel-palette-1.8-open) — PixelPalette v1.8.0 开源版，Apache-2.0
>
> 本项目是对该原项目的 Rust + Tauri 重写：功能清单、界面结构与交互设计均来自原作者。

像素画辅助工具 PixelPalette 的 Rust 重写版：桌面壳从 Qt Widgets 换成 **Tauri 2**，
界面从 QSS + QWidget 换成 **Vue 3 + Vite**，算法与数据层全部用 Rust 重新实现。

## 技术栈

| 层 | 选型 |
| --- | --- |
| 桌面壳 | Tauri 2（macOS 用系统原生标题栏；Windows / Linux 用自绘标题栏） |
| 后端 | Rust 2021，核心算法无 GUI 依赖 |
| 前端 | Vue 3 + Vite 6（`<script setup>`） |
| 图像 | `image` 0.25（png / jpeg / gif / bmp / webp） |
| 存储 | 纯 JSON 文件（原版用 SQLite） |
| 图标 / 资源 | `ui/public/assets/`（icons / learn / guide / sprites，均随本仓库提供） |

## 目录

```
pixel-palette-rs/
├── src/
│   ├── lib.rs            启动流程 + 166 个 Tauri 命令注册
│   ├── main.rs           入口（调用 pixel_palette_lib::run）
│   ├── core/             26 个算法与存储模块（无 UI 依赖）
│   └── commands/         9 组 Tauri 命令（app/color/effects/image/
│                         palette/ops/store/learn/mod）
├── ui/                   Vue 前端
│   ├── src/tabs/         71 个页面（与 ui/src/lib/tabs.js 一一对应）
│   ├── src/components/   外壳与可复用控件
│   ├── src/lib/          api.js（166 个别名）/ state.js / tabs.js / util.js / useImage.js
│   ├── src/styles/       theme.css（亮暗 CSS 变量）+ components.css
│   └── public/assets/    icons / learn / guide / sprites
├── capabilities/         Tauri 2 权限清单
├── docs/                 前端实现约定
├── icons/                应用图标（RGBA PNG）
└── tauri.conf.json
```

## 架构要点

### 三层结构

```
Vue 页面  ──invoke──▶  commands/*.rs  ──▶  core/*.rs
（只管渲染）          （参数编解码）      （算法与文件读写）
```

`core/` 完全不认识 Tauri，只用 `Img`（自带 RGBA 缓冲）、`Rgb`、`Hsv` 这些自有类型，
所以算法可以直接 `cargo test`。命令层统一做 base64 PNG ↔ `Img` 的转换。

### 前端懒加载与冷 Tab 回收（对齐原版）

- `ui/src/lib/tabs.js` 里的 71 条 `TABS` 是唯一的路由表，`loadTab(key)` 用
  `import.meta.glob('../tabs/*.vue')` 按需拉 chunk。
- `components/TabHost.vue` 记录每个 Tab 的 `lastVisit`，每 30 秒回收一次：
  超过 `cold_tab_threshold_sec`（默认 300 秒）且数量超过 `max_cold_tabs`（默认 5）
  的冷 Tab 会被卸载。这两个阈值来自设置页，和原版 `cleanupColdTabs()` 语义一致。

### 主题

`ui/src/styles/theme.css` 用 CSS 变量定义亮/暗两套令牌，`state.applyTheme()`
只切换 `<html data-theme>` 和 `--font-size`。品牌橙 `#FF8C00` 两个主题共用。
页面里不写死颜色，一律走 `var(--xxx)`。

### 数据目录

统一在 `<系统 data 目录>/PixelPalette/`（macOS 是
`~/Library/Application Support/PixelPalette/`）：

```
settings.json          主题 / 字号 / 上次 Tab / 冷 Tab 阈值
skill_progress.json    29 个技能的解锁与通过情况
draw_records.json      练习记录（准确率、偏移、明暗差 …）
practice_log.json      练习日志
pomodoro_sessions.json 番茄钟会话
my_palettes.json       我的调色板
artworks.json          作品集
usage.json             最近使用 / 收藏
watermark.json         水印设置
export_history.json    导出历史
custom_themes.json     自定义主题与附加条件
learn/references/      用户参考图库
logs/app_YYYYMMDD.log  日志（10MB 滚动，保留 7 天）
snapshots/             调色板快照
```

原版的 `.pxbackup` 备份格式（magic `PXBK` + 版本号 + 逐文件长度前缀）原样保留，
可以和新版互相导入导出。

## 开发

```bash
cd pixel-palette-rs

# 前端依赖（只需一次）
cd ui && npm install && cd ..

# 开发：两个终端，或直接用 tauri dev
npm --prefix ui run dev          # 终端 1：Vite @ 1420
cargo run                        # 终端 2：Tauri 连 devUrl，热更新
# 或者一条命令：
./ui/node_modules/.bin/tauri dev
```

> **注意**：`cargo run` 的 debug 构建**不内嵌前端**，必须同时跑 Vite，否则是空白窗口。

## 构建

```bash
# 打包 .app + .dmg（frontendDist 会被内嵌进二进制）
./ui/node_modules/.bin/tauri build
```

产物：

```
target/release/bundle/macos/PixelPalette.app
target/release/bundle/dmg/PixelPalette_1.8.0_aarch64.dmg
```

`tauri build` 会自动带上 `custom-protocol` feature，把 `ui/dist` 压进二进制。
手动构建时别忘了：

```bash
cargo build --release --features custom-protocol
```

## 测试

```bash
cargo test        # 10 个单测：颜色往返、擦除填充、备份编解码、日志、自定义主题
cd ui && npx vite build   # 前端类型/模板与打包校验
```

## 自动发版

推一个 `v` 开头的 tag，GitHub Actions 会自动在托管的 macOS / Windows 机器上
构建安装包并创建 Release：

```bash
git tag v1.8
git push github v1.8
```

流水线定义在 `.github/workflows/release.yml`：

| job | 运行环境 | 产物 |
| --- | --- | --- |
| `macos` | `macos-latest`（arm64） | `PixelPalette-macos-arm64.dmg`、`PixelPalette-macos-x64.dmg` |
| `windows` | `windows-latest` | `PixelPalette-windows-x64-setup.exe`、`PixelPalette-windows-x64.msi` |
| `linux` | `ubuntu-22.04` | `PixelPalette-linux-x64.deb`、`PixelPalette-linux-x64.AppImage` |
| `release` | `ubuntu-latest` | 汇总三个 job 的产物，`gh release create` 建 Release |

macOS 的 Intel 包由 arm64 机器交叉编译（`rustup target add x86_64-apple-darwin`）。
Windows 上 `scripts/ci/build.sh` 用 Git Bash 跑，和本地是同一份脚本。
Linux 选 `ubuntu-22.04` 是因为 `webkit2gtk-4.1` 从这个版本起才进官方源。

也可以在 Actions 页面手动触发（`workflow_dispatch`），填 `tag` 指定要发布的版本。

> Gitee 镜像仓库已不再维护。`.workflow/release.yml` 与
> [GITEE_SETUP.md](GITEE_SETUP.md) 保留在仓库里，需要时可以在 Gitee 重新建仓库并用
> Gitee Go 发版；但 Gitee Go 的云端构建机只有 Linux，macOS / Windows 得自建主机组，
> 所以默认用 GitHub Actions。

本地想验证某个平台的构建，直接跑脚本（和流水线里跑的是同一份）：

```bash
bash scripts/ci/build.sh macos-arm64   # 或 macos-x64 / windows-x64 / linux-x64
```

## 与原版的功能对照

71 个 Tab 全部实现，索引与标题（含 emoji）和原版 `ui/TabIndex.h` 完全一致。
跨页联动通过 `sessionStorage` 还原：调色板库 → 调色轮 / 调色板挑战，
抖动图案库 → 抖动预览，参考图简化 → 抖动预览，人体比例 → 尺寸计算器，
每日挑战 → 学习中心。

有意的偏离（都是为了更适合 Tauri 环境）：

| 原版 | 重写版 | 原因 |
| --- | --- | --- |
| QSS 静态拼接 + 两层缓存 | CSS 变量 + `data-theme` | 浏览器原生，切换零重排 |
| SQLite（3 个 .db） | JSON 文件 | 无 native 依赖，便于备份与查看 |
| QImage 全功能缩放 | 只有最近邻 | 像素画不该被双线性糊掉 |
| 预乘 ARGB 求均值 | 直通 RGBA 按 alpha 加权 | 像素画 alpha 基本只有 0/255 两档，结果等价 |
| Qt 整数 HSV | 整数 HSV | 保留 ±1 的量化误差，往返测试已放宽 |

## 许可

本重写版以 Apache-2.0 发布（见 `LICENSE`），与原版一致。

使用到的名称、图标、界面设计与功能清单均源自原作者，著作权归原作者所有。
第三方组件的来源与许可见 `THIRD_PARTY_LICENSES.md`。
