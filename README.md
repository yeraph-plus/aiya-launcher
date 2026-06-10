# Aiya Launcher

Aiya Launcher 是一个面向 Windows 的桌面快速启动器，使用 `Tauri 2 + Svelte 5 + TypeScript` 构建。

它提供一个轻量、可自定义的悬浮启动窗口，用于集中管理常用程序、网址、系统工具、Shell 命令、独立 WebView 页面，以及文件或文件夹入口。

## 功能特性

- 全局快捷键呼出或隐藏启动器
- 系统托盘常驻，支持显示、打开设置、退出
- 支持开机自启、窗口置顶、失焦自动隐藏
- 支持浅色 / 深色 / 跟随系统主题
- 支持界面语言切换，目前包含中文和英文
- 支持调整主窗口透明度和主题强调色
- 分组管理启动项，可单独禁用分组而不删除内容
- 支持以下启动类型：
  - `Program`：启动 `.exe` 程序
  - `Url`：打开网站
  - `SystemApp`：启动系统应用
  - `Shell`：执行 Shell 命令
  - `Webview`：在独立窗口中打开隔离的 WebView
  - `Explore`：打开文件或文件夹
- 支持自动提取程序图标、获取网站标题与站点图标
- 支持部分启动项以管理员身份运行

## 技术栈

- 前端：`Svelte 5`、`TypeScript`、`Vite`
- 桌面框架：`Tauri 2`
- 后端：`Rust`
- UI / 工具库：`Tailwind CSS 4`、`bits-ui`、`lucide-svelte`
- 国际化：`inlang/paraglide`

## 运行环境

当前项目主要面向 `Windows` 平台开发和打包。

建议环境：

- `Node.js 22`
- `npm 10+`
- `Rust stable`
- Windows 下可用的 Tauri 构建环境

如果你是第一次配置 Tauri 开发环境，建议先参考：

- [Tauri Prerequisites](https://tauri.app/start/prerequisites/)

## 快速开始

### 安装依赖

```bash
npm ci
```

### 启动前端开发环境

```bash
npm run dev
```

### 启动桌面应用开发模式

```bash
npm run tauri dev
```

### 类型检查

```bash
npm run check
```

### 构建前端静态资源

```bash
npm run build
```

### 构建桌面安装包

```bash
npm run tauri build
```

## 打包产物

在 Windows 上执行 `npm run tauri build` 后，Tauri 会在 `src-tauri/target/release/bundle` 下生成安装包相关产物。

当前仓库已配置 GitHub Actions 自动发布流程：

- 工作流文件：`.github/workflows/release-windows.yml`
- 触发方式：
  - 推送形如 `v0.1.0` 的 Git Tag
  - 在 GitHub Actions 页面手动执行
- 产物内容：
  - `NSIS` 安装包
  - `MSI` 安装包
  - `Portable zip` 免安装版

## 使用说明

### 主窗口

- 主窗口仅显示已启用的分组
- 可以通过全局快捷键快速显示或隐藏
- 若启用了失焦自动隐藏，窗口失去焦点后会自动关闭

### 设置页

设置页可配置以下内容：

- 全局快捷键
- 是否启用快捷键
- 开机自启
- 主题
- 语言
- 窗口置顶
- 失焦自动隐藏
- 主窗口透明度
- 强调色
- 分组与启动项管理

### 启动项类型说明

| 类型 | 说明 |
| --- | --- |
| `Program` | 启动本地可执行程序，可附带参数 |
| `Url` | 通过系统浏览器打开网址 |
| `SystemApp` | 快速打开计算器、记事本、任务管理器等系统应用 |
| `Shell` | 在指定目录执行命令行 |
| `Webview` | 在独立窗口打开网页，且与系统浏览器隔离 |
| `Explore` | 打开文件或文件夹 |

## 配置文件

应用运行时会将配置保存到 Tauri 的应用配置目录中，主要包括：

- `config.json`：应用设置
- `groups.json`：分组和启动项

程序对配置写入做了备份和恢复处理，在异常中断时会尽量保留旧数据和临时恢复文件。

## 项目结构

```text
。
├─ src/                     # Svelte 前端
│  ├─ views/                # 主界面与设置界面
│  ├─ lib/                  # 前端 API、主题、国际化等
│  └─ types.ts              # 前端配置与数据类型
├─ src-tauri/               # Tauri / Rust 后端
│  ├─ src/commands/         # Tauri 命令实现
│  ├─ src/config_manager.rs # 配置读写与恢复
│  └─ tauri.conf.json       # Tauri 打包与窗口配置
├─ messages/                # 多语言文案
└─ .github/workflows/       # CI / Release 工作流
```

## 开发说明

### 版本信息

当前项目版本主要定义在以下位置，发布前建议保持一致：

- `package.json`
- `src-tauri/tauri.conf.json`
- `src-tauri/Cargo.toml`

### 代码检查建议

提交前建议至少执行：

```bash
npm run check
```

如需验证桌面端构建，再执行：

```bash
npm run tauri build
```
