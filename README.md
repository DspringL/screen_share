# ScreenShare - 跨平台屏幕共享系统

一个基于 Tauri 2.0 的跨平台屏幕共享应用程序，支持主控端和被控端模式。

## 功能特性

- 🖥️ **跨平台支持**：macOS (Intel/Apple Silicon)、Windows、Linux
- 🎯 **双模式运行**：图形界面 (GUI) 和命令行 (CLI) 模式
- 🔒 **安全认证**：支持密码保护和连接授权
- 📊 **多画质选择**：流畅、平衡、原始三种画质级别
- 🔄 **自动重连**：网络中断后自动恢复连接
- 📝 **会话历史**：保存常用连接地址

## 技术栈

### 前端
- React 18
- TypeScript
- TailwindCSS
- Zustand (状态管理)

### 后端
- Rust
- Tauri 2.0
- Tokio (异步运行时)
- xcap (屏幕捕获)
- WebSocket (网络通信)

## 开发环境要求

- Node.js 18+
- Rust 1.70+
- npm 或 yarn

### 平台特定依赖

#### Linux
```bash
# Debian/Ubuntu
sudo apt-get update
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libx11-dev \
  libxrandr-dev \
  libxcb1-dev \
  libxcb-shm0-dev \
  libwayland-dev

# CentOS（或 RHEL、Fedora)
sudo yum install -y \
  webkit2gtk41-devel \
  gtk3-devel \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  libX11-devel \
  libXrandr-devel \
  libxcb-devel \
  libxcb-util-devel \
  wayland-devel
```

## 快速开始

### 安装依赖

```bash
npm install
```

### 开发模式

```bash
npm run tauri:dev
```

### 构建应用

```bash
# 构建当前平台
npm run tauri:build

# 构建所有平台
npm run build:all
```

### CLI 模式

```bash
# 构建 CLI 工具
cargo build --release --bin screenshare-agent-cli

# 运行 CLI 工具
./src-tauri/target/release/screenshare-agent-cli --help
```

## 项目结构

```
screenshare/
├── src/                      # 前端代码
│   ├── components/          # React 组件
│   ├── pages/               # 页面
│   └── main.tsx             # 入口文件
├── src-tauri/               # Tauri 后端
│   ├── src/
│   │   ├── main.rs         # GUI 模式入口
│   │   ├── cli.rs          # CLI 模式入口
│   │   ├── capture/        # 屏幕捕获模块
│   │   ├── network/        # 网络通信模块
│   │   └── codec/          # 编解码模块
│   └── Cargo.toml
├── package.json
└── README.md
```

## 代码规范

### 前端

```bash
# 代码检查
npm run lint

# 代码格式化
npm run format

# 格式检查
npm run format:check
```

### 后端

```bash
# Clippy 检查
cargo clippy --all-targets --all-features

# 代码格式化
cargo fmt

# 格式检查
cargo fmt -- --check
```

## 许可证

MIT License
