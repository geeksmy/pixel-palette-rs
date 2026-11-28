# Gitee Go 自动发版配置

推一个 `v` 开头的 tag，自动构建三平台安装包并创建 Release：

```bash
git tag v1.8
git push origin v1.8
```

流水线定义在 `.workflow/release.yml`，构建逻辑在 `scripts/ci/`。

## 为什么需要自建主机组

Gitee Go 的云端构建机只有 Linux（CentOS 7.6 系镜像），而本项目三平台都用 Tauri 2：

| 平台 | 为什么云端跑不了 |
| --- | --- |
| Linux | Tauri 2 依赖 `webkit2gtk-4.1`，Ubuntu 22.04 起才提供，CentOS 7.6 镜像装不上 |
| macOS | 需要在 macOS 上编译（Xcode + Apple SDK），云端没有 macOS 机器 |
| Windows | 需要 MSVC 工具链 + WebView2 出 NSIS/MSI，云端没有 Windows 机器 |

所以三个平台各要一台自己的机器，注册成 Gitee Go 主机组。

## 一次性准备

### 1. 开通 Gitee Go

仓库页 →「流水线」→ 开通。每个仓库赠 200 分钟免费构建时长，个人账号每月另有 500 分钟。
账号需绑定手机号才能开通。

### 2. 建三个主机组

「管理 → 功能设置 → 主机管理」新建主机组，**唯一标识**分别填：

- `linux-builders`
- `mac-builders`
- `win-builders`

标识不一样时，改 `.workflow/release.yml` 里对应 step 的 `hostGroupID`。

> 主机管理入口在企业版后台。个人仓库若看不到该入口，说明当前账号没有可用的主机组能力，
> 只能退回到「本地/自己的 CI 跑 `scripts/ci/build.sh`，再手动上传 Release」。

### 3. 在每台机器上装 Agent 并授权

主机组页面会给出安装命令，形如：

```bash
nohup java -jar agent.jar \
  -s https://server-agent.gitee.com/gitee_sa_server \
  -t <token> &
```

跑起来看到 `Agent started success!` 后，回页面勾选主机 →「添加主机」，
再在主机组里「关联仓库」选中本仓库。

Agent 需要 JDK 1.6+。

### 4. 机器上要有的东西

三台机器都需要 **Node 20+**（Vite 6 要求）。Rust 不用预装，`scripts/ci/lib.sh` 的
`ensure_toolchain` 会自动用 rustup 装（`--profile minimal`）。

| 平台 | 额外依赖 |
| --- | --- |
| Linux | `libwebkit2gtk-4.1-dev`、`build-essential`、`libssl-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`、`patchelf`、`rpm`、`libxdo-dev` |
| macOS | Xcode Command Line Tools（`xcode-select --install`） |
| Windows | MSVC Build Tools（含 Windows SDK）、WebView2 Runtime；脚本在 Git Bash 下跑 |

Linux 一条命令装齐：

```bash
sudo apt-get update && sudo apt-get install -y --no-install-recommends \
  libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf rpm
```

### 5. 不用配 `GITEE_TOKEN`

发布走官方 `release@gitee` 插件，凭据由平台代持。
`scripts/ci/publish.sh` 那条 OpenAPI 路径是给本地手动发版用的备选方案，
需要自己设 `GITEE_TOKEN`（`projects` 权限），流水线里不会用到。

## 产物命名

`release@gitee` 的 `assertFiles` 不支持通配符，所以产物名固定不带版本号
（版本号体现在 tag 与 Release 名称上）：

```
PixelPalette-linux-x64.deb
PixelPalette-linux-x64.AppImage
PixelPalette-macos-arm64.dmg
PixelPalette-macos-x64.dmg
PixelPalette-windows-x64-setup.exe
PixelPalette-windows-x64.msi
```

`scripts/ci/lib.sh` 的 `collect()` 负责改名，`stage_artifacts()` 负责把它们
复制到仓库根目录（`assertFiles` 以源码根为基准）。

## 本地验证

不用等流水线，直接在本机跑同一份脚本：

```bash
bash scripts/ci/build.sh macos-arm64    # 或 macos-x64 / linux-x64 / windows-x64
ls -lh dist-out
```

产物在 `dist-out/`，同时会在仓库根目录留一份副本（已 gitignore）。

## 常见问题

**macOS 上 `tauri build --bundles dmg` 卡住**
`bundle_dmg.sh` 用 AppleScript 驱动 Finder 排图标，无 GUI 会话下会挂死。
脚本已经改成只让 tauri 出 `.app`，dmg 自己用 `hdiutil create` 打。

**`BUNDLE_TARGETS: unbound variable`**
bash 里 `"$VAR"` 紧跟中文字符时，全角字符的 UTF-8 首字节会被当成变量名字符。
脚本里统一写成 `${VAR}`。

**Release 里少了某个平台的文件**
对应平台的 stage 大概率失败了。去流水线的构建历史看该 stage 的日志，
`dist-out` 里没有产物时 `assertFiles` 会报文件不存在。

**Gitee 云端的 `build@nodejs` 镜像版本很老**
官方文档列的是 8.16.2 ~ 15.12.0。本项目要求 Node 20+，
所以 Linux 也走 `shell@agent` 自建主机，不用云端的 nodejs 插件。
