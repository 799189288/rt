# 划词翻译

一款轻量的桌面划词翻译工具。选中文本后按下全局快捷键，应用会自动复制选区、识别中英文，并在鼠标附近显示翻译结果。

<p align="center">
  <img src="assets/app-icon.png" alt="划词翻译图标" width="96" />
</p>

## 下载

前往 [Releases](https://github.com/799189288/rt/releases/latest) 下载最新的 Windows 版本。下载后解压并运行 `rt.exe`，无需安装。

## 功能

- `Alt + Q` 唤起翻译窗口并翻译当前选中的文本
- 根据原文自动选择中译英或英译中
- 支持手动切换目标语言、编辑原文并重新翻译
- 一键复制翻译结果
- 翻译窗口自动显示在鼠标附近，并避免超出屏幕边界
- Windows 系统托盘常驻，可重新显示主界面或退出程序
- 深色、紧凑的浮窗界面

## 使用方法

1. 启动应用，并让它在后台运行。
2. 在浏览器、编辑器或其他应用中选中一段文字。
3. 按 `Alt + Q`，等待翻译窗口出现在鼠标附近。
4. 如有需要，可修改原文、切换目标语言或复制译文。

其他快捷键：

| 快捷键 | 操作 |
| --- | --- |
| `Alt + Q` | 翻译当前选中的文本 |
| `Ctrl + Enter` | 重新翻译 |
| `Esc` | 关闭翻译窗口，应用仍在托盘运行 |
| `Ctrl + Q` | 退出应用 |

> 应用通过模拟 `Ctrl + C` 获取选中的文本，因此会更新系统剪贴板。

## 环境要求

- Windows 10/11
- Rust 1.85 或更高版本（项目使用 Rust 2024 Edition）
- 可访问互联网的网络环境
- Windows C++ 构建工具；如编译原生依赖时报错，请安装 Visual Studio Build Tools，并勾选“使用 C++ 的桌面开发”

## 本地运行

安装 [Rust](https://www.rust-lang.org/tools/install) 后，在项目根目录执行：

```powershell
cargo run
```

首次构建需要下载并编译依赖，耗时可能较长。

## 构建发布版本

```powershell
cargo build --release
```

构建产物位于：

```text
target/release/rt.exe
```

Windows 可执行文件会自动嵌入 `assets/app-icon.ico` 图标。

## 测试

```powershell
cargo test
```

## 翻译服务与隐私

项目使用 [MyMemory Translation API](https://mymemory.translated.net/doc/spec.php) 完成在线翻译，无需配置 API Key。待翻译文本会发送到 MyMemory 服务，请勿提交密码、密钥或其他敏感内容。服务的可用性、速率限制及翻译质量取决于第三方平台。

## 技术栈

- [Rust](https://www.rust-lang.org/)
- [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) 与 `gpui-component`
- `rdev`：监听全局快捷键和模拟复制操作
- `tray-icon`：Windows 系统托盘
- `reqwest` / `tokio`：异步请求翻译服务

## 项目结构

```text
.
├── assets/             # 应用图标
├── src/
│   ├── app.rs          # 翻译窗口与交互
│   ├── hotkey.rs       # 全局快捷键和选区读取
│   ├── main.rs         # 应用入口与窗口管理
│   ├── translation.rs  # 语言判断与翻译请求
│   └── tray.rs         # Windows 系统托盘
├── build.rs            # Windows 资源嵌入
└── Cargo.toml
```

## 注意事项

- 当前主要面向 Windows；其他平台尚未提供完整的托盘与发布支持。
- 某些以管理员身份运行的程序可能会阻止普通权限进程读取选区，此时请让两者以相同权限级别运行。
- 如果 `Alt + Q` 已被其他程序占用，需要先关闭冲突程序或修改 `src/hotkey.rs` 中的快捷键。
