# 开发指南

## 项目结构

```
screenshare/
├── .kiro/                          # Kiro 规范文件
│   └── specs/
│       └── screen-sharing-system/
│           ├── requirements.md     # 需求文档
│           ├── design.md          # 设计文档
│           └── tasks.md           # 任务列表
├── src/                           # 前端源代码
│   ├── components/               # React 组件（待开发）
│   ├── pages/                    # 页面组件（待开发）
│   ├── App.tsx                   # 主应用组件
│   ├── main.tsx                  # 入口文件
│   └── index.css                 # 全局样式
├── src-tauri/                    # Tauri 后端源代码
│   ├── src/
│   │   ├── main.rs              # GUI 模式入口
│   │   ├── lib.rs               # 共享库
│   │   ├── cli.rs               # CLI 模式入口
│   │   ├── capture/             # 屏幕捕获模块
│   │   │   ├── mod.rs          # 模块定义
│   │   │   ├── macos.rs        # macOS 实现
│   │   │   ├── windows.rs      # Windows 实现
│   │   │   └── linux.rs        # Linux 实现（X11/Wayland）
│   │   ├── network/             # 网络通信模块
│   │   │   ├── mod.rs          # 模块定义
│   │   │   └── protocol.rs     # 协议定义
│   │   └── codec/               # 编解码模块
│   │       └── mod.rs          # 模块定义
│   ├── icons/                   # 应用图标
│   ├── Cargo.toml              # Rust 依赖配置
│   ├── tauri.conf.json         # Tauri 配置
│   └── build.rs                # 构建脚本
├── dist/                        # 前端构建输出
├── node_modules/                # Node.js 依赖
├── package.json                 # Node.js 项目配置
├── tsconfig.json               # TypeScript 配置
├── vite.config.ts              # Vite 配置
├── tailwind.config.js          # TailwindCSS 配置
├── .eslintrc.cjs               # ESLint 配置
├── .prettierrc                 # Prettier 配置
├── .gitignore                  # Git 忽略文件
├── README.md                   # 项目说明
└── DEVELOPMENT.md              # 开发指南（本文件）
```

## 开发环境设置

### 前置要求

- Node.js 18+
- Rust 1.70+
- npm 或 yarn

### 平台特定依赖

#### macOS
无需额外依赖，系统自带所需工具。

#### Windows
安装 Visual Studio Build Tools 或 Visual Studio。

#### Linux (Ubuntu/Debian)
```bash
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
```

#### Linux (Fedora/RHEL)
```bash
sudo dnf install -y \
  webkit2gtk4.1-devel \
  gtk3-devel \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  libX11-devel \
  libXrandr-devel \
  libxcb-devel \
  wayland-devel
```

### 安装依赖

```bash
# 安装前端依赖
npm install

# Rust 依赖会在构建时自动下载
```

## 开发工作流

### 启动开发服务器

```bash
# 启动 GUI 模式开发服务器（热重载）
npm run tauri:dev
```

这会同时启动：
- Vite 开发服务器（前端，端口 5173）
- Tauri 应用窗口（后端）

### 构建应用

```bash
# 构建当前平台
npm run tauri:build

# 构建所有平台（需要在对应平台上执行）
npm run build:all

# 单独构建特定平台
npm run build:macos-intel
npm run build:macos-arm
npm run build:windows
npm run build:linux
```

### CLI 模式开发

```bash
# 构建 CLI 工具
cargo build --manifest-path src-tauri/Cargo.toml --bin screenshare-agent-cli

# 运行 CLI 工具
./src-tauri/target/debug/screenshare-agent-cli --help

# 生成配置文件
./src-tauri/target/debug/screenshare-agent-cli generate-config > agent.toml

# 使用配置文件连接
./src-tauri/target/debug/screenshare-agent-cli --config agent.toml
```

### 代码检查和格式化

#### 前端

```bash
# ESLint 检查
npm run lint

# Prettier 格式化
npm run format

# Prettier 检查（不修改文件）
npm run format:check
```

#### 后端

```bash
# Clippy 检查
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features

# Rustfmt 格式化
cargo fmt --manifest-path src-tauri/Cargo.toml

# Rustfmt 检查（不修改文件）
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
```

## 模块开发指南

### 屏幕捕获模块 (capture)

位置：`src-tauri/src/capture/`

**职责**：
- 跨平台屏幕捕获抽象
- 平台特定实现（macOS、Windows、Linux）
- 帧率控制和画质管理

**关键文件**：
- `mod.rs`：模块定义和 `CaptureManager`
- `macos.rs`：macOS 实现（ScreenCaptureKit）
- `windows.rs`：Windows 实现（Graphics.Capture）
- `linux.rs`：Linux 实现（X11/Wayland 自动检测）

**开发要点**：
- 使用 `xcap` 库进行跨平台捕获
- Linux 需要运行时检测 X11 或 Wayland
- 实现 `ScreenCapturer` trait 以支持新平台

### 网络通信模块 (network)

位置：`src-tauri/src/network/`

**职责**：
- WebSocket 客户端和服务器
- 自定义二进制协议
- 连接管理和心跳

**关键文件**：
- `mod.rs`：`NetworkClient` 和 `NetworkServer`
- `protocol.rs`：消息类型定义

**开发要点**：
- 使用 `tokio-tungstenite` 进行 WebSocket 通信
- 协议格式：Magic (2B) + Type (1B) + Length (4B) + Payload
- 支持帧数据、控制命令、心跳等消息类型

### 编解码模块 (codec)

位置：`src-tauri/src/codec/`

**职责**：
- H.264 视频编码和解码
- 画质参数配置
- 编解码器抽象

**关键文件**：
- `mod.rs`：编解码器 trait 和实现

**开发要点**：
- 计划使用 `openh264` 库
- 支持动态调整比特率、帧率、缩放因子
- 实现 `VideoEncoder` 和 `VideoDecoder` trait

## 测试

### 单元测试

```bash
# 运行所有测试
cargo test --manifest-path src-tauri/Cargo.toml

# 运行特定模块测试
cargo test --manifest-path src-tauri/Cargo.toml capture::tests
```

### 集成测试

```bash
# 运行集成测试
cargo test --manifest-path src-tauri/Cargo.toml --test '*'
```

## 调试

### 前端调试

在开发模式下，打开浏览器开发者工具：
- macOS/Linux: `Cmd/Ctrl + Shift + I`
- Windows: `F12`

### 后端调试

使用 Rust 日志：

```rust
use tracing::{info, warn, error, debug};

info!("这是一条信息日志");
debug!("这是一条调试日志");
```

设置日志级别：
```bash
RUST_LOG=debug npm run tauri:dev
```

## 常见问题

### 1. Rust 编译错误

**问题**：`edition2024` 特性需要更新 Rust
**解决**：
```bash
rustup update
```

### 2. 前端构建失败

**问题**：`dist` 目录不存在
**解决**：
```bash
npm run build
```

### 3. Linux 屏幕捕获权限

**问题**：Wayland 环境下无法捕获屏幕
**解决**：确保安装了 `xdg-desktop-portal` 和 `pipewire`

### 4. macOS 屏幕录制权限

**问题**：应用无法捕获屏幕
**解决**：在"系统偏好设置 > 安全性与隐私 > 屏幕录制"中授予权限

## 贡献指南

1. 创建功能分支
2. 编写代码并添加测试
3. 运行代码检查和格式化
4. 提交 Pull Request

## 许可证

MIT License
