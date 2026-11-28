PixelPalette v1.8 — Rust + Tauri 重写版

本版本与原仓库 v1.8 保持一致，用 Rust 重写并改用 Tauri 2 作为桌面壳、Vue 3 作为前端，
功能清单、界面结构与交互设计均沿用原作者的作品。

**下载**

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| macOS（Apple Silicon） | `PixelPalette-macos-arm64.dmg` | M1 / M2 / M3 / M4 |
| macOS（Intel） | `PixelPalette-macos-x64.dmg` | x86_64 |
| Windows | `PixelPalette-windows-x64-setup.exe` | NSIS 安装包，需要 WebView2（Win10 1803+ 一般已内置） |
| Windows | `PixelPalette-windows-x64.msi` | MSI 安装包，适合域环境批量部署 |
| Linux | `PixelPalette-linux-x64.deb` | Debian / Ubuntu，`sudo dpkg -i` |
| Linux | `PixelPalette-linux-x64.AppImage` | 加执行权限后直接运行 |

**安装说明**

- **macOS**：打开 dmg，把 PixelPalette 拖进「应用程序」。未做公证签名，首次打开若提示
  「无法验证开发者」，请在 Finder 里右键 → 打开，或执行
  `xattr -dr com.apple.quarantine /Applications/PixelPalette.app`。
- **Windows**：运行 setup exe 或 msi。若提示缺少 WebView2，装一下微软的
  [Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。
- **Linux**：deb 用 `sudo dpkg -i` 安装（缺依赖时 `sudo apt-get -f install`）；
  AppImage 先 `chmod +x` 再直接运行。需要系统里有 `webkit2gtk-4.1`。

**这个版本做了什么**

- 桌面壳从 Qt Widgets 换成 Tauri 2（macOS 用系统原生标题栏，Windows / Linux 用自绘标题栏）
- 前端从 QSS + Qt 控件换成 Vue 3 + CSS 变量主题
- 数据存储从 SQLite 换成纯 JSON 文件
- 71 个功能页面全部重写，保留原版的懒加载与冷 Tab 回收机制
- 算法层（中位切分量化、色温判定、精灵表检测、调色板文件读写等）按原实现语义复刻

> **原作者**：[像素鸦（zjwnbdbx）](https://gitee.com/zjwnbdbx) ·
> **原项目**：[pixel-palette-1.8-open](https://gitee.com/zjwnbdbx/pixel-palette-1.8-open)
