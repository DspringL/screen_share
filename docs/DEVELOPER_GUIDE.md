# ScreenShare 开发者文档

## 目录

1. [架构设计](#架构设计)
2. [开发环境设置](#开发环境设置)
3. [模块说明](#模块说明)
4. [Tauri 命令 API](#tauri-命令-api)
5. [构建系统](#构建系统)
6. [测试指南](#测试指南)
7. [贡献指南](#贡献指南)

---

## 架构设计

### 整体架构

ScreenShare 采用 Tauri 2.0 框架，前端使用 React + TypeScript，后端使用 Rust。整体分为四层：

```
用户界面层（React）
  AgentPage | ControllerPage
       ↕ Tauri IPC（invoke / listen）
应用逻辑层（Rust）
  AgentManager | ControllerManager
  SessionManager | ConnectionManager
  CaptureManager | DisplayManager
                 | AuthManager / AliasManager
       ↕
传输 / 编解码层（Rust）
  NetworkProtocol（WebSocket + 二进制协议）
  VideoEncoder / VideoDecoder（H.264）
       ↕
平台抽象层（Rust）
  ScreenCapturer trait
  macOS: xcap + ScreenCaptureKit
  Windows: xcap + Windows.Graphics.Capture
```

### 技术栈

| 层次 | 技术 | 版本 |
|------|------|------|
| 前端框架 | React | 18.x |
| 前端语言 | TypeScript | 5.x |
| 样式框架 | TailwindCSS | 3.x |
| 状态管理 | Zustand | 4.x |
| 桌面框架 | Tauri | 2.0 |
| 后端语言 | Rust | 1.70+ |
| 异步运行时 | Tokio | 1.x |
| 网络通信 | tokio-tungstenite | 0.21 |
| 屏幕捕获 | xcap | 0.0.9 |
| 视频编解码 | openh264 | 0.5 |
| 序列化 | serde + bincode | 1.x |
| 日志 | tracing + tracing-subscriber | 0.1 / 0.3 |

### 网络协议格式

```
┌──────────┬──────────┬──────────────┬──────────────────┐
│ Magic 2B │ Type 1B  │ Length 4B    │ Payload N bytes  │
│  0x5353  │ 消息类型  │ Payload 长度  │ bincode 序列化   │
└──────────┴──────────┴──────────────┴──────────────────┘
```

---

## 开发环境设置

### macOS

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 安装 Node.js
brew install node

# 添加交叉编译目标（可选）
rustup target add aarch64-apple-darwin
rustup target add x86_64-apple-darwin

# 克隆项目并安装依赖
git clone https://github.com/your-org/screenshare.git
cd screenshare
npm install

# 启动开发模式
npm run tauri:dev
```

### Windows

```powershell
# 1. 安装 Visual Studio Build Tools（需要"使用 C++ 的桌面开发"工作负载）
#    下载：https://visualstudio.microsoft.com/visual-cpp-build-tools/

# 2. 安装 Rust：https://rustup.rs/

# 3. 安装 Node.js：https://nodejs.org/

# 4. 克隆项目并安装依赖
git clone https://github.com/your-org/screenshare.git
cd screenshare
npm install

# 5. 启动开发模式
npm run tauri:dev
```

### 调试日志

```bash
# 设置日志级别后启动
RUST_LOG=debug npm run tauri:dev

# 仅显示特定模块的日志
RUST_LOG=screenshare::network=debug npm run tauri:dev
```

---

## 模块说明

### 后端目录结构

```
src-tauri/src/
├── main.rs              # GUI 模式入口
├── lib.rs               # 共享库，注册 Tauri 命令
├── cli.rs               # CLI 模式入口
├── commands.rs          # Tauri 命令定义
├── error.rs             # 全局错误类型
├── logging.rs           # 日志配置
├── agent/               # 被控端管理器
├── capture/             # 屏幕捕获（macOS / Windows）
├── codec/               # H.264 编解码
├── controller/          # 主控端管理器
│   ├── connection_manager.rs
│   ├── display_manager.rs
│   ├── auth_manager.rs
│   └── alias_manager.rs
├── network/             # WebSocket 通信 + 协议定义
├── session/             # 会话历史管理
└── config/              # 配置持久化
```

### 关键 Trait

**`ScreenCapturer`** - 平台屏幕捕获抽象：

```rust
pub trait ScreenCapturer: Send {
    fn capture_frame(&mut self) -> Result<RawFrame>;
    fn get_display_info(&self) -> DisplayInfo;
}
```

**`VideoEncoder` / `VideoDecoder`** - 编解码抽象：

```rust
pub trait VideoEncoder: Send {
    fn encode(&mut self, frame: &RawFrame) -> Result<Vec<u8>>;
    fn set_quality(&mut self, level: QualityLevel);
}

pub trait VideoDecoder: Send {
    fn decode(&mut self, data: &[u8]) -> Result<RawFrame>;
}
```

### 核心数据结构

```rust
// 原始帧（RGBA 格式）
pub struct RawFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,   // 长度 = width * height * 4
    pub timestamp: u64,
}

// 画质级别
pub enum QualityLevel {
    Smooth,    // 1000 kbps, 15 fps, 0.5x 缩放
    Balanced,  // 2500 kbps, 24 fps, 0.75x 缩放
    Original,  // 5000 kbps, 30 fps, 1.0x 缩放
}
```

---

## Tauri 命令 API

前端通过 `invoke` 调用后端命令，通过 `listen` 接收后端事件。

### 被控端命令

```typescript
import { invoke } from '@tauri-apps/api/core';

// 连接到主控端
await invoke('connect', { address: '192.168.1.10:8888', password: null });

// 断开连接
await invoke('disconnect');

// 获取历史记录
const history = await invoke<SessionRecord[]>('get_session_history');

// 获取连接状态
const status = await invoke<string>('get_connection_status');
```

### 主控端命令

```typescript
// 启动服务器
await invoke('start_server', { port: 8888 });

// 停止服务器
await invoke('stop_server');

// 断开指定被控端
await invoke('disconnect_agent', { agentId: 'agent-uuid' });

// 设置画质级别
await invoke('set_quality_level', { level: 'Balanced' });

// 设置接受模式
await invoke('set_acceptance_mode', { mode: 'Automatic' });

// 设置密码
await invoke('set_password', { password: 'mypassword' });

// 设置被控端别名
await invoke('set_alias', { agentId: 'agent-uuid', alias: '办公室电脑' });
```

### 后端事件

```typescript
import { listen } from '@tauri-apps/api/event';

// 监听连接状态变化（被控端）
await listen('connection-status-changed', (event) => {
  console.log(event.payload); // { status: 'Connected' | 'Disconnected' | ... }
});

// 监听新被控端连接（主控端）
await listen('agent-connected', (event) => {
  console.log(event.payload); // AgentInfo
});

// 监听被控端断开（主控端）
await listen('agent-disconnected', (event) => {
  console.log(event.payload); // { agentId: string }
});

// 监听视频帧数据（主控端）
await listen('frame-received', (event) => {
  console.log(event.payload); // { agentId: string, frameData: number[] }
});
```

---

## 构建系统

### 开发构建

```bash
npm run tauri:dev
```

### 生产构建

```bash
# 构建当前平台
npm run tauri:build

# 构建 macOS Intel
npm run build:macos-intel

# 构建 macOS Apple Silicon
npm run build:macos-arm

# 构建 Windows
npm run build:windows
```

构建产物位于 `src-tauri/target/release/bundle/`：
- macOS：`*.dmg`（位于 `bundle/dmg/`）
- Windows：`*.msi`（位于 `bundle/msi/`）

### GitHub Actions CI/CD

项目配置了自动化构建流水线（`.github/workflows/`），在推送 `v*` 标签时触发：

- macOS Intel（`x86_64-apple-darwin`）
- macOS Apple Silicon（`aarch64-apple-darwin`）
- Windows（`x86_64-pc-windows-msvc`）

构建产物自动上传到 GitHub Releases。

---

## 测试指南

### 运行单元测试

```bash
# 运行所有 Rust 测试
cargo test --manifest-path src-tauri/Cargo.toml

# 运行特定模块测试
cargo test --manifest-path src-tauri/Cargo.toml -p screenshare capture

# 显示测试输出
cargo test --manifest-path src-tauri/Cargo.toml -- --nocapture
```

### 代码检查

```bash
# 前端
npm run lint
npm run format:check

# 后端
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
```

### 添加新测试

在 Rust 模块中添加单元测试：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_level_config() {
        let config = QualityLevel::Balanced.to_config();
        assert_eq!(config.bitrate, 2500);
        assert_eq!(config.framerate, 24);
    }
}
```

---

## 贡献指南

### 分支策略

- `main`：稳定版本，只接受 PR 合并
- `develop`：开发分支
- `feature/xxx`：功能分支
- `fix/xxx`：修复分支

### 提交规范

使用 [Conventional Commits](https://www.conventionalcommits.org/) 格式：

```
feat: 添加被控端别名管理功能
fix: 修复 macOS 屏幕捕获权限检查
docs: 更新 API 文档
refactor: 重构网络协议模块
test: 添加 SessionManager 单元测试
```

### PR 流程

1. 从 `develop` 创建功能分支：`git checkout -b feature/my-feature`
2. 编写代码和测试
3. 确保所有检查通过：
   ```bash
   npm run lint && npm run format:check
   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
   cargo test --manifest-path src-tauri/Cargo.toml
   ```
4. 提交并推送分支
5. 创建 PR，描述变更内容和测试方法

### 添加新平台支持

如需添加新平台的屏幕捕获支持：

1. 在 `src-tauri/src/capture/` 下创建新文件（如 `linux.rs`）
2. 实现 `ScreenCapturer` trait
3. 在 `capture/mod.rs` 中使用 `#[cfg(target_os = "...")]` 条件编译引入
4. 在 `Cargo.toml` 中添加平台特定依赖

```rust
// capture/mod.rs
#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::LinuxScreenCapturer as PlatformCapturer;
```
