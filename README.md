# iChun - 跨平台屏幕共享系统

> 基于 Tauri 2.0 + React + Rust 构建的高性能跨平台屏幕共享应用，支持主控端和被控端双模式运行。

## 功能特性

- 🖥️ **跨平台支持**：macOS（Intel / Apple Silicon）、Windows
- 📊 **多画质选择**：流畅、平衡、原画三种画质级别，可动态切换
- 🔒 **安全认证**：支持密码保护和手动/自动连接授权
- 👥 **多端监控**：主控端可同时查看最多 4 个被控端画面（网格视图）
- 🔍 **全屏模式**：单独全屏查看任意被控端画面
- 📝 **会话历史**：自动保存最近 10 条连接记录，快速重连
- 🏷️ **别名管理**：为被控端设置自定义名称，持久化保存

## 系统要求

### macOS
| 项目 | 要求 |
|------|------|
| 系统版本 | macOS 12.3（Monterey）或更高 |
| 架构 | Intel x86_64 或 Apple Silicon（M1/M2/M3） |
| 权限 | 需要授予"屏幕录制"权限（被控端） |

### Windows
| 项目 | 要求 |
|------|------|
| 系统版本 | Windows 10（1903）或更高 |
| 架构 | x86_64 |
| 运行库 | Microsoft Visual C++ Redistributable 2019+ |

## 安装说明

### macOS

1. 从 [Releases](https://github.com/your-org/ichun/releases) 下载对应架构的 `.dmg` 文件：
   - Intel Mac：`ichun.x.x_x64.dmg`
   - Apple Silicon Mac：`ichun.x.x_aarch64.dmg`

2. 打开 `.dmg` 文件，将 `ichun.app` 拖入 `Applications` 文件夹

3. 首次启动时，如果提示"无法验证开发者"，请前往：
   **系统设置 → 隐私与安全性 → 安全性** → 点击"仍要打开"

4. 被控端首次运行时，系统会请求"屏幕录制"权限，请在弹窗中点击"好"，然后前往：
   **系统设置 → 隐私与安全性 → 屏幕录制** → 开启 ichun 的权限

### Windows

1. 从 [Releases](https://github.com/your-org/ichun/releases) 下载 `.msi` 安装包：
   - `ichun.x.x_x64_en-US.msi`

2. 双击运行安装包，按照向导完成安装

3. 安装完成后，可从开始菜单或桌面快捷方式启动应用

## 快速开始

### 主控端（接收屏幕）

1. 启动应用，在欢迎界面选择 **"主控端模式"**
2. 点击 **"启动服务器"** 按钮，服务器默认监听 `8888` 端口
3. 查看界面顶部显示的 **IP 地址和端口**，将其告知被控端用户
4. 等待被控端连接，连接成功后画面将自动显示在网格视图中

### 被控端（共享屏幕）

1. 启动应用，在欢迎界面选择 **"被控端模式"**
2. 在地址输入框中输入主控端的 **IP:端口**（例如：`192.168.1.10:8888`）
3. 如果主控端设置了密码，在密码框中输入密码
4. 点击 **"连接"** 按钮，连接成功后屏幕共享将自动开始

## 开发环境设置

### 前置要求

| 工具 | 版本要求 |
|------|---------|
| Node.js | 18.0+ |
| Rust | 1.70+ |
| npm | 9.0+ |

### macOS 开发环境

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Node.js（推荐使用 nvm）
brew install nvm
nvm install 18

# 克隆项目
git clone https://github.com/your-org/ichun.git
cd ichun

# 安装前端依赖
npm install

# 启动开发模式
npm run tauri:dev
```

### Windows 开发环境

```powershell
# 安装 Visual Studio Build Tools（需要 C++ 工作负载）
# 下载地址：https://visualstudio.microsoft.com/visual-cpp-build-tools/

# 安装 Rust
# 下载地址：https://rustup.rs/

# 安装 Node.js
# 下载地址：https://nodejs.org/

# 克隆项目
git clone https://github.com/your-org/ichun.git
cd ichun

# 安装前端依赖
npm install

# 启动开发模式
npm run tauri:dev
```

### 构建应用

```bash
# 构建当前平台
npm run tauri:build

# 构建 macOS Intel 版本
npm run build:macos-intel

# 构建 macOS Apple Silicon 版本
npm run build:macos-arm

# 构建 Windows 版本
npm run build:windows
```

构建产物位于 `src-tauri/target/release/bundle/` 目录下。

## 项目结构

```
ichun/
├── src/                          # 前端代码（React + TypeScript）
│   ├── components/
│   │   ├── agent/               # 被控端组件
│   │   └── controller/          # 主控端组件
│   ├── pages/                   # 页面组件
│   └── types/                   # TypeScript 类型定义
├── src-tauri/                    # Tauri 后端（Rust）
│   ├── src/
│   │   ├── agent/               # 被控端管理器
│   │   ├── capture/             # 屏幕捕获模块
│   │   ├── codec/               # H.264 编解码模块
│   │   ├── controller/          # 主控端管理器
│   │   ├── network/             # 网络通信模块
│   │   └── session/             # 会话管理模块
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
├── README.md
├── DEVELOPMENT.md               # 开发者指南
└── docs/
    └── USER_MANUAL.md           # 用户手册
```

## 代码规范

```bash
# 前端代码检查
npm run lint

# 前端代码格式化
npm run format

# Rust 代码检查
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets

# Rust 代码格式化
cargo fmt --manifest-path src-tauri/Cargo.toml
```

## 发布流程

### 配置推送仓库

将 GitHub 仓库追加为 origin 的推送地址（只推不拉）：

```bash
git remote set-url --add --push origin git@github.com:DspringL/screen_share.git
```

配置后 `git push origin` 会同时推送到 GitLab 和 GitHub，`git pull` 仍只从 GitLab 拉取。

### 发布新版本

打 tag 并推送，自动触发 GitHub Actions 构建所有平台二进制并发布到 Releases：

```bash
git tag v1.0.0
git push origin v1.0.0
```

### 删除 tag

```bash
# 删除本地 tag
git tag -d v1.0.0

# 删除远程 tag
git push origin :refs/tags/v1.0.0
```


## 许可证

[MIT License](LICENSE)
