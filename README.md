# CClock

![build](https://github.com/sdkahal/CClock/actions/workflows/build.yml/badge.svg)
![license](https://img.shields.io/badge/license-MIT-blue.svg)

> 为 Windows 10 / 11 打造的极简时钟与番茄钟。

CClock 是一个原生绘制的桌面时钟，同时内置完整的番茄工作法计时器。整个程序不依赖 WebView，不使用浏览器内核，编译后是一个几 MB 的单文件可执行程序，配置保存在同目录的文本文件中，拷贝整个文件夹即可迁移。

### 特性

- **三种表盘**：数字、模拟（指针）、拟真翻页，可随时切换
- **拟真翻牌**：整分时卡片带立体感翻转，非静态贴图
- **番茄钟**：专注 / 短休息 / 长休息时长可调，支持长休息节奏与自动续段
- **到点提醒**：目标显示器上弹出半透明呼吸遮罩，配合提示音，支持自定义 WAV
- **主题系统**：5 套内置主题，背景、文字、强调色、字体、圆角、透明度均可调整
- **多显示器**：无边框铺满指定屏幕，适合副屏常驻
- **系统集成**：托盘图标与菜单、开机自启、全局快捷键（可自定义）
- **绿色免安装**：不写注册表（开机自启除外），删除文件夹即完成卸载

### 技术栈

| 组件 | 用途 |
| --- | --- |
| `eframe` / `egui` | 窗口与界面绘制 |
| `glow` | OpenGL 渲染后端 |
| `winit` | 窗口与显示器信息 |
| `windows` | Windows 系统接口（多屏定位、托盘、自启、热键） |
| `rodio` | WAV 音频播放 |
| `serde` / `toml` | 配置文件读写 |

### 构建

需要 Rust stable 工具链：

```bash
cargo build --release
```

产物位于 `target/release/cclock.exe`。

仓库同时提供 GitHub Actions 工作流：`build.yml` 在每次推送到 `main` 时编译并上传构建产物，`release.yml` 在推送 `v*` 标签时自动创建 Release。

### 配置

设置项保存为可执行文件同目录的 `CClock.toml`，采用原子写入，损坏时删除该文件即可恢复默认。程序不联网、不收集任何数据。

### 许可

[MIT](LICENSE)
