# 设计文档

## 概述

屏幕共享系统是一个跨平台的实时屏幕共享应用程序，采用客户端-服务器架构。系统由两个主要组件构成：

- **主控端（Controller）**：作为服务器运行，接收并显示来自多个被控端的屏幕流。提供网格视图和全屏模式，支持连接管理、画质选择、认证授权和别名管理等功能。
- **被控端（Agent）**：作为客户端运行，捕获本地屏幕并通过网络传输到主控端。支持连接历史记录和自动重连功能。

系统支持 macOS（Intel 和 Apple Silicon）、Windows 和 Linux 平台，提供原生安装包分发。被控端支持图形界面（GUI）和命令行界面（CLI）两种运行模式，适用于桌面环境和无图形化的服务器环境。

### 设计目标

1. **低延迟**：屏幕流从捕获到显示的端到端延迟控制在 500ms 以内
2. **高性能**：支持同时显示至少 4 个被控端画面，保持 15+ FPS
3. **跨平台**：统一代码库支持 macOS、Windows 和 Linux，最小化平台特定代码
4. **易用性**：简洁直观的用户界面，支持快速连接和会话管理
5. **灵活部署**：支持 GUI 和 CLI 两种模式，适应不同使用场景
6. **可扩展性**：模块化架构便于未来添加新功能（如录制、远程控制等）

## 架构

### 整体架构

系统采用分层架构设计，从下到上分为：

```
┌─────────────────────────────────────────────────────────────┐
│                      用户界面层 (UI Layer)                    │
│  ┌──────────────────┐              ┌──────────────────┐     │
│  │  Controller UI   │              │    Agent UI      │     │
│  │  (Tauri + React) │              │  (Tauri + React) │     │
│  └──────────────────┘              └──────────────────┘     │
│                                     ┌──────────────────┐     │
│                                     │   Agent CLI      │     │
│                                     │  (纯命令行模式)   │     │
│                                     └──────────────────┘     │
└─────────────────────────────────────────────────────────────┘
                         │                        │
┌─────────────────────────────────────────────────────────────┐
│                    应用逻辑层 (Application Layer)             │
│  ┌──────────────────┐              ┌──────────────────┐     │
│  │ Connection Mgr   │              │  Capture Manager │     │
│  │ Display Manager  │              │  Session Manager │     │
│  │ Auth Manager     │              │  CLI Manager     │     │
│  │ Alias Manager    │              │                  │     │
│  └──────────────────┘              └──────────────────┘     │
└─────────────────────────────────────────────────────────────┘
                         │                        │
┌─────────────────────────────────────────────────────────────┐
│                    传输层 (Transport Layer)                   │
│              ┌────────────────────────────┐                  │
│              │   Network Protocol Handler  │                 │
│              │   (WebSocket + Binary)      │                 │
│              └────────────────────────────┘                  │
└─────────────────────────────────────────────────────────────┘
                         │                        │
┌─────────────────────────────────────────────────────────────┐
│                  编解码层 (Codec Layer)                       │
│  ┌──────────────────┐              ┌──────────────────┐     │
│  │  Video Decoder   │              │  Video Encoder   │     │
│  │  (H.264/VP8)     │              │  (H.264/VP8)     │     │
│  └──────────────────┘              └──────────────────┘     │
└─────────────────────────────────────────────────────────────┘
                                                │
                        ┌───────────────────────────────────┐
                        │    平台抽象层 (Platform Layer)     │
                        │  ┌─────────────────────────────┐  │
                        │  │  Screen Capture API         │  │
                        │  │  - macOS: ScreenCaptureKit  │  │
                        │  │  - Windows: Graphics.Capture│  │
                        │  │  - Linux: X11/Wayland       │  │
                        │  └─────────────────────────────┘  │
                        └───────────────────────────────────┘
```

**注意**：
- 主控端仅支持 GUI 模式（需要显示多个屏幕流）
- 被控端支持 GUI 和 CLI 两种模式
- CLI 模式完全独立于 Tauri，可在无图形环境运行

### 技术栈选择

#### GUI 框架：Tauri 2.0

**选择理由**：
- **轻量级**：应用体积小（<10MB），内存占用低（~30-40MB 空闲）
- **性能优异**：使用系统原生 WebView，避免打包完整浏览器引擎
- **安全性**：Rust 后端提供内存安全保证，减少安全漏洞
- **跨平台**：统一代码库支持 macOS、Windows 和 Linux
- **现代化**：支持 React/Vue 等前端框架，开发体验良好

**前端技术栈**：
- React 18：UI 组件库
- TypeScript：类型安全
- TailwindCSS：样式框架
- Zustand：状态管理

#### 屏幕捕获：xcap + 平台特定实现

**选择理由**：
- 跨平台支持 macOS（Intel/Apple Silicon）、Windows 和 Linux
- 提供高性能屏幕捕获 API
- 支持多显示器和窗口捕获
- 活跃维护，社区支持良好

**平台特定实现**：

**macOS**：
- 使用 `ScreenCaptureKit` API（macOS 12.3+）
- 通过 xcap 库封装

**Windows**：
- 使用 `Windows.Graphics.Capture` API（Windows 10+）
- 通过 xcap 库封装

**Linux**：
- **X11 环境**：使用 `XShm` 扩展进行高性能屏幕捕获
- **Wayland 环境**：使用 `PipeWire` + `xdg-desktop-portal` 进行屏幕捕获
- 运行时检测显示服务器类型并选择相应实现
- 通过 xcap 库提供统一接口

**备选方案**：scap（如果 xcap 遇到兼容性问题）

#### 视频编解码：H.264

**选择理由**：
- **广泛支持**：所有平台都有硬件加速支持
- **低延迟**：适合实时流媒体传输
- **成熟稳定**：编解码库（如 openh264）经过充分验证
- **质量平衡**：在压缩率和画质之间取得良好平衡

**编解码库**：
- 编码：openh264（Cisco 开源，无专利费）
- 解码：系统原生解码器或 openh264

#### 网络传输：WebSocket + 自定义二进制协议

**选择理由**：
- **WebSocket**：提供全双工通信，支持二进制数据传输
- **自定义协议**：针对屏幕共享场景优化，减少协议开销
- **简单可靠**：基于 TCP，保证数据可靠传输
- **易于实现**：相比 WebRTC 更简单，满足局域网场景需求

**网络库**：
- Rust：tokio + tokio-tungstenite（异步 WebSocket）
- 支持 TLS 加密（可选）

### 数据流

#### 被控端到主控端的屏幕流

```
┌─────────────┐
│ Screen      │
│ Capture     │ 15-30 FPS
└──────┬──────┘
       │ Raw Frame (RGBA)
       ▼
┌─────────────┐
│ Video       │
│ Encoder     │ H.264
└──────┬──────┘
       │ Compressed Frame
       ▼
┌─────────────┐
│ Frame       │
│ Packager    │ Add metadata
└──────┬──────┘
       │ Protocol Packet
       ▼
┌─────────────┐
│ WebSocket   │
│ Transport   │ Network
└──────┬──────┘
       │
       ▼
┌─────────────┐
│ WebSocket   │
│ Receiver    │ Controller
└──────┬──────┘
       │ Protocol Packet
       ▼
┌─────────────┐
│ Frame       │
│ Parser      │ Extract metadata
└──────┬──────┘
       │ Compressed Frame
       ▼
┌─────────────┐
│ Video       │
│ Decoder     │ H.264
└──────┬──────┘
       │ Raw Frame (RGBA)
       ▼
┌─────────────┐
│ Display     │
│ Renderer    │ UI
└─────────────┘
```

## 组件和接口

### 主控端组件

#### 1. ConnectionManager

**职责**：管理与被控端的网络连接

**接口**：
```rust
pub struct ConnectionManager {
    connections: HashMap<AgentId, Connection>,
    auth_config: AuthConfig,
}

impl ConnectionManager {
    /// 启动服务器监听
    pub async fn start_server(&mut self, port: u16) -> Result<()>;
    
    /// 停止服务器
    pub async fn stop_server(&mut self) -> Result<()>;
    
    /// 断开指定被控端
    pub async fn disconnect_agent(&mut self, agent_id: &AgentId) -> Result<()>;
    
    /// 获取所有连接的被控端
    pub fn get_connected_agents(&self) -> Vec<AgentInfo>;
    
    /// 处理新连接请求
    async fn handle_connection_request(&mut self, request: ConnectionRequest) -> Result<()>;
    
    /// 验证连接密码
    fn verify_password(&self, password: &str) -> bool;
}
```

**状态管理**：
- 维护活跃连接列表
- 跟踪每个连接的状态（连接中、已连接、断开中）
- 管理认证配置（自动接受/手动确认、密码保护）

#### 2. DisplayManager

**职责**：管理屏幕流的显示和渲染

**接口**：
```rust
pub struct DisplayManager {
    streams: HashMap<AgentId, VideoStream>,
    layout: DisplayLayout,
    quality_level: QualityLevel,
}

impl DisplayManager {
    /// 添加新的视频流
    pub fn add_stream(&mut self, agent_id: AgentId, stream: VideoStream);
    
    /// 移除视频流
    pub fn remove_stream(&mut self, agent_id: &AgentId);
    
    /// 切换显示布局（网格/全屏）
    pub fn set_layout(&mut self, layout: DisplayLayout);
    
    /// 设置画质级别
    pub fn set_quality_level(&mut self, level: QualityLevel);
    
    /// 获取指定被控端的当前帧
    pub fn get_frame(&self, agent_id: &AgentId) -> Option<&Frame>;
    
    /// 解码并缓存新帧
    async fn decode_frame(&mut self, agent_id: &AgentId, data: Vec<u8>) -> Result<()>;
}

pub enum DisplayLayout {
    Grid,
    Fullscreen(AgentId),
}

pub enum QualityLevel {
    Smooth,    // 低带宽优化
    Balanced,  // 平衡模式
    Original,  // 原始质量
}
```

#### 3. AuthManager

**职责**：处理连接认证和授权

**接口**：
```rust
pub struct AuthManager {
    mode: AcceptanceMode,
    password: Option<String>,
    pending_requests: Vec<ConnectionRequest>,
}

impl AuthManager {
    /// 设置接受模式
    pub fn set_acceptance_mode(&mut self, mode: AcceptanceMode);
    
    /// 设置密码保护
    pub fn set_password(&mut self, password: Option<String>);
    
    /// 验证连接请求
    pub async fn verify_request(&mut self, request: &ConnectionRequest) -> AuthResult;
    
    /// 批准待处理的请求
    pub fn approve_request(&mut self, request_id: &str) -> Result<()>;
    
    /// 拒绝待处理的请求
    pub fn reject_request(&mut self, request_id: &str) -> Result<()>;
}

pub enum AcceptanceMode {
    Automatic,  // 自动接受
    Manual,     // 手动确认
}

pub enum AuthResult {
    Approved,
    Rejected(String),
    PendingConfirmation,
}
```

#### 4. AliasManager

**职责**：管理被控端别名和历史记录

**接口**：
```rust
pub struct AliasManager {
    alias_history: HashMap<AgentIdentity, String>,
    storage: Box<dyn Storage>,
}

impl AliasManager {
    /// 设置被控端别名
    pub async fn set_alias(&mut self, identity: AgentIdentity, alias: String) -> Result<()>;
    
    /// 获取被控端别名
    pub fn get_alias(&self, identity: &AgentIdentity) -> Option<&str>;
    
    /// 获取显示名称（别名或标识）
    pub fn get_display_name(&self, identity: &AgentIdentity) -> String;
    
    /// 加载历史记录
    pub async fn load_history(&mut self) -> Result<()>;
    
    /// 保存历史记录
    pub async fn save_history(&self) -> Result<()>;
}
```

### 被控端组件

#### 1. CaptureManager

**职责**：捕获屏幕并编码

**接口**：
```rust
pub struct CaptureManager {
    capturer: Box<dyn ScreenCapturer>,
    encoder: VideoEncoder,
    capture_rate: u32,
    quality_level: QualityLevel,
}

impl CaptureManager {
    /// 开始屏幕捕获
    pub async fn start_capture(&mut self) -> Result<()>;
    
    /// 停止屏幕捕获
    pub async fn stop_capture(&mut self) -> Result<()>;
    
    /// 设置捕获帧率
    pub fn set_capture_rate(&mut self, fps: u32);
    
    /// 设置画质级别
    pub fn set_quality_level(&mut self, level: QualityLevel);
    
    /// 获取下一个编码帧
    pub async fn get_next_frame(&mut self) -> Result<EncodedFrame>;
    
    /// 捕获循环
    async fn capture_loop(&mut self) -> Result<()>;
}

/// 平台抽象的屏幕捕获接口
pub trait ScreenCapturer: Send {
    fn capture_frame(&mut self) -> Result<RawFrame>;
    fn get_display_info(&self) -> DisplayInfo;
}

/// Linux 平台屏幕捕获实现
#[cfg(target_os = "linux")]
pub struct LinuxScreenCapturer {
    backend: LinuxCaptureBackend,
}

#[cfg(target_os = "linux")]
enum LinuxCaptureBackend {
    X11(X11Capturer),
    Wayland(WaylandCapturer),
}

#[cfg(target_os = "linux")]
impl LinuxScreenCapturer {
    pub fn new() -> Result<Self> {
        // 运行时检测显示服务器类型
        let backend = if Self::is_wayland() {
            LinuxCaptureBackend::Wayland(WaylandCapturer::new()?)
        } else {
            LinuxCaptureBackend::X11(X11Capturer::new()?)
        };
        Ok(Self { backend })
    }
    
    fn is_wayland() -> bool {
        std::env::var("WAYLAND_DISPLAY").is_ok()
    }
}
```

#### 2. SessionManager

**职责**：管理连接会话和历史记录

**接口**：
```rust
pub struct SessionManager {
    current_session: Option<Session>,
    session_history: Vec<SessionRecord>,
    storage: Box<dyn Storage>,
}

impl SessionManager {
    /// 连接到主控端
    pub async fn connect(&mut self, address: String, password: Option<String>) -> Result<()>;
    
    /// 断开当前连接
    pub async fn disconnect(&mut self) -> Result<()>;
    
    /// 获取会话历史
    pub fn get_session_history(&self) -> &[SessionRecord];
    
    /// 保存会话到历史
    pub async fn save_session(&mut self, address: String) -> Result<()>;
    
    /// 加载历史记录
    pub async fn load_history(&mut self) -> Result<()>;
}

pub struct SessionRecord {
    pub address: String,
    pub last_connected: DateTime<Utc>,
}
```

#### 3. CLIManager（CLI 模式专用）

**职责**：管理命令行模式的运行和输出

**接口**：
```rust
pub struct CLIManager {
    config: CLIConfig,
    output_mode: OutputMode,
    status_monitor: StatusMonitor,
}

impl CLIManager {
    /// 从命令行参数创建
    pub fn from_args(args: CLIArgs) -> Result<Self>;
    
    /// 从配置文件加载
    pub fn from_config_file(path: &Path) -> Result<Self>;
    
    /// 启动 CLI 模式
    pub async fn run(&mut self) -> Result<()>;
    
    /// 输出状态信息
    pub fn print_status(&self, status: &ConnectionStatus);
    
    /// 输出错误信息
    pub fn print_error(&self, error: &Error);
    
    /// 处理中断信号
    pub async fn handle_shutdown(&mut self) -> Result<()>;
    
    /// 生成示例配置文件
    pub fn generate_sample_config(path: &Path) -> Result<()>;
}

/// CLI 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CLIConfig {
    pub controller_address: String,
    pub password: Option<String>,
    pub quality_level: QualityLevel,
    pub auto_reconnect: bool,
    pub log_level: LogLevel,
}

/// 输出模式
pub enum OutputMode {
    Normal,   // 正常输出
    Verbose,  // 详细日志
    Quiet,    // 静默模式（仅错误）
    Json,     // JSON 格式输出
}

/// 状态监控器
pub struct StatusMonitor {
    connected_at: Option<DateTime<Utc>>,
    frames_sent: u64,
    bytes_sent: u64,
    current_fps: f32,
}

impl StatusMonitor {
    pub fn get_connection_duration(&self) -> Option<Duration>;
    pub fn get_statistics(&self) -> ConnectionStatistics;
}
```

### 共享组件

#### 1. NetworkProtocol

**职责**：定义网络通信协议

**消息类型**：
```rust
pub enum Message {
    // 连接管理
    ConnectionRequest {
        agent_id: String,
        password: Option<String>,
    },
    ConnectionResponse {
        accepted: bool,
        reason: Option<String>,
    },
    Disconnect {
        reason: String,
    },
    
    // 屏幕流
    FrameData {
        agent_id: String,
        sequence: u64,
        timestamp: u64,
        data: Vec<u8>,
    },
    
    // 控制命令
    SetQualityLevel {
        level: QualityLevel,
    },
    
    // 心跳
    Ping,
    Pong,
}
```

**协议格式**（二进制）：
```
┌────────────┬────────────┬────────────┬────────────────┐
│ Magic (2B) │ Type (1B)  │ Length (4B)│ Payload (N)    │
└────────────┴────────────┴────────────┴────────────────┘

Magic: 0x5353 ("SS" for Screen Sharing)
Type: 消息类型枚举值
Length: Payload 长度（大端序）
Payload: 消息内容（使用 bincode 序列化）
```

#### 2. VideoCodec

**职责**：视频编解码抽象

**接口**：
```rust
pub trait VideoEncoder: Send {
    fn encode(&mut self, frame: &RawFrame) -> Result<Vec<u8>>;
    fn set_quality(&mut self, level: QualityLevel);
}

pub trait VideoDecoder: Send {
    fn decode(&mut self, data: &[u8]) -> Result<RawFrame>;
}

pub struct H264Encoder {
    encoder: openh264::encoder::Encoder,
    config: EncoderConfig,
}

pub struct H264Decoder {
    decoder: openh264::decoder::Decoder,
}
```

## 数据模型

### Linux 和 CLI 模式关键设计决策

#### Linux 平台支持

1. **显示服务器兼容性**
   - 运行时检测 X11 或 Wayland 环境
   - X11：使用 XShm 扩展进行高性能捕获
   - Wayland：使用 PipeWire + xdg-desktop-portal
   - 统一的 `ScreenCapturer` trait 抽象平台差异

2. **安装包策略**
   - AppImage：跨发行版兼容，无需安装
   - DEB：Debian/Ubuntu 系列
   - RPM：RedHat/Fedora 系列
   - 优先推荐 AppImage 以简化分发

3. **依赖管理**
   - 最小化运行时依赖
   - 静态链接非系统库
   - 明确声明系统库依赖（GTK、WebKit 等）

#### CLI 模式设计

1. **架构独立性**
   - CLI 模式编译为独立二进制（`screenshare-agent-cli`）
   - 不依赖 Tauri 或 WebView
   - 共享核心逻辑模块（capture、network、codec）

2. **配置管理**
   - 支持命令行参数、配置文件、环境变量
   - 优先级：命令行 > 环境变量 > 配置文件 > 默认值
   - TOML 格式配置文件，易于人工编辑

3. **输出和日志**
   - 正常模式：人类可读的文本输出
   - JSON 模式：机器可解析的结构化输出
   - 详细模式：包含调试信息
   - 支持输出到 stdout/stderr 或文件

4. **服务集成**
   - 提供 systemd 服务单元文件
   - 支持优雅关闭（SIGINT、SIGTERM）
   - 自动重连机制
   - 健康检查和状态监控

5. **安全性**
   - 配置文件权限检查（密码保护）
   - 支持从环境变量读取敏感信息
   - 日志中不记录密码等敏感数据

## 核心数据模型

### 核心数据结构

```rust
/// 被控端标识（基于 IP 地址）
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentIdentity {
    pub ip_address: String,
}

/// 被控端 ID（运行时唯一标识）
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentId(pub String);

/// 被控端信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    pub id: AgentId,
    pub identity: AgentIdentity,
    pub alias: Option<String>,
    pub connected_at: DateTime<Utc>,
    pub status: ConnectionStatus,
}

/// 连接状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ConnectionStatus {
    Connecting,
    Connected,
    Disconnecting,
    Disconnected,
}

/// 原始帧数据
#[derive(Debug, Clone)]
pub struct RawFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,  // RGBA 格式
    pub timestamp: u64,
}

/// 编码帧数据
#[derive(Debug, Clone)]
pub struct EncodedFrame {
    pub data: Vec<u8>,
    pub timestamp: u64,
    pub is_keyframe: bool,
}

/// 认证配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub acceptance_mode: AcceptanceMode,
    pub password: Option<String>,
}

/// 画质级别配置
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct QualityConfig {
    pub bitrate: u32,      // kbps
    pub framerate: u32,    // fps
    pub scale_factor: f32, // 缩放比例
}

impl QualityLevel {
    pub fn to_config(&self) -> QualityConfig {
        match self {
            QualityLevel::Smooth => QualityConfig {
                bitrate: 1000,
                framerate: 15,
                scale_factor: 0.5,
            },
            QualityLevel::Balanced => QualityConfig {
                bitrate: 2500,
                framerate: 24,
                scale_factor: 0.75,
            },
            QualityLevel::Original => QualityConfig {
                bitrate: 5000,
                framerate: 30,
                scale_factor: 1.0,
            },
        }
    }
}
```

### 持久化数据

#### 主控端配置文件（controller_config.json）

```json
{
  "server_port": 8888,
  "auth_config": {
    "acceptance_mode": "Automatic",
    "password": null
  },
  "quality_level": "Balanced",
  "alias_history": {
    "192.168.1.100": "办公室电脑",
    "192.168.1.101": "测试机器"
  }
}
```

#### 被控端配置文件（agent_config.json）

```json
{
  "session_history": [
    {
      "address": "192.168.1.10:8888",
      "last_connected": "2025-01-15T10:30:00Z"
    },
    {
      "address": "192.168.1.20:8888",
      "last_connected": "2025-01-14T15:20:00Z"
    }
  ],
  "max_history_size": 10
}
```

#### CLI 模式配置文件（agent_cli_config.toml）

```toml
# 主控端地址
controller_address = "192.168.1.10:8888"

# 连接密码（可选）
password = "your_password_here"

# 画质级别：Smooth, Balanced, Original
quality_level = "Balanced"

# 自动重连
auto_reconnect = true

# 日志级别：Error, Warn, Info, Debug, Trace
log_level = "Info"

# 日志文件路径（可选）
log_file = "/var/log/screensh are-agent.log"

# 状态输出间隔（秒）
status_interval = 30
```

## 网络协议设计

### CLI 模式架构

CLI 模式是被控端的无图形界面运行模式，专为服务器环境设计。

#### 架构特点

1. **无 GUI 依赖**：完全独立于 Tauri 和 WebView，可在无图形环境运行
2. **独立二进制**：编译为独立的命令行工具（`screenshare-agent-cli`）
3. **配置驱动**：支持命令行参数和配置文件两种配置方式
4. **信号处理**：优雅处理 SIGINT、SIGTERM 等系统信号
5. **日志输出**：结构化日志输出到 stdout/stderr 或文件

#### CLI 模式组件架构

```
┌─────────────────────────────────────────────────────────┐
│                    CLI Entry Point                       │
│              (main.rs - CLI binary)                      │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                  Argument Parser                         │
│              (clap - 命令行参数解析)                      │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                  Config Loader                           │
│         (加载配置文件或使用命令行参数)                     │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                  CLIManager                              │
│         (协调各组件，管理生命周期)                         │
└────────────────────┬────────────────────────────────────┘
                     │
        ┌────────────┼────────────┐
        ▼            ▼            ▼
┌──────────┐  ┌──────────┐  ┌──────────┐
│ Capture  │  │ Network  │  │ Status   │
│ Manager  │  │ Client   │  │ Monitor  │
└──────────┘  └──────────┘  └──────────┘
```

#### CLI 命令行接口设计

```bash
# 基本用法
screenshare-agent-cli --address <CONTROLLER_ADDRESS> [OPTIONS]

# 选项
OPTIONS:
    -a, --address <ADDRESS>      主控端地址 (格式: IP:PORT 或 HOST:PORT)
    -p, --password <PASSWORD>    连接密码
    -q, --quality <LEVEL>        画质级别 [可选值: smooth, balanced, original]
    -c, --config <FILE>          配置文件路径
    -l, --log-level <LEVEL>      日志级别 [可选值: error, warn, info, debug, trace]
    -f, --log-file <FILE>        日志文件路径
    -v, --verbose                详细输出模式
    -j, --json                   JSON 格式输出
    -h, --help                   显示帮助信息
    -V, --version                显示版本信息

# 子命令
SUBCOMMANDS:
    connect         连接到主控端
    disconnect      断开连接
    status          显示当前状态
    generate-config 生成示例配置文件
    help            显示帮助信息
```

#### CLI 使用示例

```bash
# 1. 直接连接（使用命令行参数）
screenshare-agent-cli --address 192.168.1.10:8888 --password mypass

# 2. 使用配置文件
screenshare-agent-cli --config /etc/screenshare/agent.toml

# 3. 生成示例配置文件
screenshare-agent-cli generate-config > agent.toml

# 4. 详细日志模式
screenshare-agent-cli --address 192.168.1.10:8888 --verbose

# 5. JSON 输出模式（便于脚本解析）
screenshare-agent-cli --address 192.168.1.10:8888 --json

# 6. 后台运行（使用 systemd 或 nohup）
nohup screenshare-agent-cli --config /etc/screenshare/agent.toml \
  --log-file /var/log/screenshare.log &

# 7. 查看状态
screenshare-agent-cli status --json
```

#### CLI 输出格式

**正常模式输出**：
```
[2025-01-15 10:30:00] INFO: Starting ScreenShare Agent CLI v1.0.0
[2025-01-15 10:30:00] INFO: Connecting to 192.168.1.10:8888...
[2025-01-15 10:30:01] INFO: Connected successfully
[2025-01-15 10:30:01] INFO: Screen capture started (1920x1080 @ 24fps)
[2025-01-15 10:30:01] INFO: Quality level: Balanced
[2025-01-15 10:30:31] INFO: Status - Duration: 30s, Frames: 720, FPS: 24.0
[2025-01-15 10:31:01] INFO: Status - Duration: 60s, Frames: 1440, FPS: 24.0
```

**JSON 模式输出**：
```json
{
  "timestamp": "2025-01-15T10:30:00Z",
  "level": "info",
  "message": "Connected successfully",
  "status": {
    "connected": true,
    "controller_address": "192.168.1.10:8888",
    "connection_duration_secs": 30,
    "frames_sent": 720,
    "bytes_sent": 15728640,
    "current_fps": 24.0,
    "quality_level": "Balanced"
  }
}
```

**错误输出**：
```
[2025-01-15 10:30:00] ERROR: Failed to connect to 192.168.1.10:8888
[2025-01-15 10:30:00] ERROR: Connection refused (os error 111)
[2025-01-15 10:30:00] INFO: Retrying in 5 seconds...
```

#### 信号处理

CLI 模式需要优雅处理系统信号：

```rust
use tokio::signal;

pub struct SignalHandler {
    shutdown_tx: broadcast::Sender<()>,
}

impl SignalHandler {
    pub async fn wait_for_shutdown(&self) {
        let mut sigint = signal::unix::signal(signal::unix::SignalKind::interrupt())
            .expect("Failed to setup SIGINT handler");
        let mut sigterm = signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to setup SIGTERM handler");
        
        tokio::select! {
            _ = sigint.recv() => {
                info!("Received SIGINT, shutting down gracefully...");
            }
            _ = sigterm.recv() => {
                info!("Received SIGTERM, shutting down gracefully...");
            }
        }
        
        let _ = self.shutdown_tx.send(());
    }
}
```

#### 配置文件优先级

配置来源的优先级（从高到低）：
1. 命令行参数
2. 环境变量（`SCREENSHARE_*` 前缀）
3. 配置文件
4. 默认值

示例：
```bash
# 配置文件中设置 quality_level = "Smooth"
# 命令行参数覆盖为 Balanced
screenshare-agent-cli --config agent.toml --quality balanced
# 最终使用 Balanced
```

#### systemd 服务集成

为 Linux 系统提供 systemd 服务单元文件：

```ini
# /etc/systemd/system/screenshare-agent.service
[Unit]
Description=ScreenShare Agent Service
After=network.target

[Service]
Type=simple
User=screenshare
Group=screenshare
ExecStart=/usr/bin/screenshare-agent-cli --config /etc/screenshare/agent.toml
Restart=on-failure
RestartSec=10
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
```

使用方式：
```bash
# 启动服务
sudo systemctl start screenshare-agent

# 开机自启
sudo systemctl enable screenshare-agent

# 查看状态
sudo systemctl status screenshare-agent

# 查看日志
sudo journalctl -u screenshare-agent -f
```

### 网络连接建立流程

```
Agent                                Controller
  │                                      │
  │──── ConnectionRequest ────────────>│
  │     (agent_id, password?)           │
  │                                      │
  │                                      │ [验证密码]
  │                                      │ [检查接受模式]
  │                                      │
  │<──── ConnectionResponse ───────────│
  │     (accepted, reason?)             │
  │                                      │
  │──── FrameData ────────────────────>│
  │──── FrameData ────────────────────>│
  │──── FrameData ────────────────────>│
  │     ...                              │
```

### 画质控制流程

```
Controller                             Agent
  │                                      │
  │──── SetQualityLevel ──────────────>│
  │     (level: Smooth/Balanced/...)    │
  │                                      │
  │                                      │ [调整编码器参数]
  │                                      │ [调整捕获帧率]
  │                                      │
  │<──── FrameData ────────────────────│
  │     (新画质的帧数据)                  │
```

### 心跳机制

- 每 30 秒发送一次 Ping/Pong
- 超过 60 秒未收到响应则认为连接断开
- 自动清理断开的连接

### 错误处理

```rust
pub enum ProtocolError {
    AuthenticationFailed,
    ConnectionRejected(String),
    NetworkError(String),
    CodecError(String),
    Timeout,
}
```

## 错误处理

### 错误分类

1. **网络错误**
   - 连接失败：显示错误消息，允许重试
   - 连接断开：自动清理资源，通知用户
   - 超时：重试机制（最多 3 次）

2. **编解码错误**
   - 编码失败：跳过当前帧，记录日志
   - 解码失败：请求关键帧，显示上一帧

3. **屏幕捕获错误**
   - 权限不足：提示用户授予屏幕录制权限
   - 捕获失败：降低帧率重试

4. **认证错误**
   - 密码错误：显示错误消息，允许重新输入
   - 连接被拒绝：显示拒绝原因

### 错误恢复策略

```rust
pub struct ErrorRecovery {
    retry_count: u32,
    max_retries: u32,
    backoff_ms: u64,
}

impl ErrorRecovery {
    pub async fn retry_with_backoff<F, T>(&mut self, f: F) -> Result<T>
    where
        F: Fn() -> Result<T>,
    {
        loop {
            match f() {
                Ok(result) => return Ok(result),
                Err(e) if self.retry_count < self.max_retries => {
                    self.retry_count += 1;
                    tokio::time::sleep(Duration::from_millis(self.backoff_ms)).await;
                    self.backoff_ms *= 2; // 指数退避
                }
                Err(e) => return Err(e),
            }
        }
    }
}
```

### 日志记录

使用 `tracing` 库进行结构化日志记录：

```rust
use tracing::{info, warn, error, debug};

// 连接事件
info!(agent_id = %agent_id, "Agent connected");

// 错误事件
error!(error = %e, "Failed to encode frame");

// 性能指标
debug!(fps = fps, latency_ms = latency, "Performance metrics");
```

## 测试策略

### 单元测试

针对各个组件的核心逻辑编写单元测试：

- **ConnectionManager**：测试连接建立、断开、认证逻辑
- **DisplayManager**：测试布局切换、画质设置
- **CaptureManager**：测试帧捕获、编码参数调整
- **NetworkProtocol**：测试消息序列化/反序列化
- **AliasManager**：测试别名存储和检索

### 集成测试

测试组件之间的交互：

- **端到端连接测试**：模拟完整的连接建立和数据传输流程
- **画质切换测试**：验证画质级别变更后编码器参数正确调整
- **断线重连测试**：模拟网络中断和恢复场景
- **多客户端测试**：同时连接多个被控端，验证并发处理

### 性能测试

- **延迟测试**：测量从屏幕捕获到显示的端到端延迟
- **帧率测试**：验证在不同画质级别下的实际帧率
- **内存测试**：长时间运行监控内存使用情况
- **并发测试**：测试同时显示多个屏幕流的性能

### 跨平台测试

在所有支持的平台上进行测试：

- macOS Intel
- macOS Apple Silicon
- Windows 10/11
- Linux（Ubuntu 22.04、Fedora 39、Debian 12）

测试内容：
- 应用启动和初始化
- 屏幕捕获功能（X11 和 Wayland）
- 网络通信
- 安装包安装和卸载
- CLI 模式功能
- systemd 服务集成（Linux）

### CLI 模式测试

- **参数解析测试**：验证各种命令行参数组合
- **配置文件加载测试**：测试配置文件解析和优先级
- **信号处理测试**：验证 SIGINT、SIGTERM 的优雅关闭
- **输出格式测试**：验证正常模式和 JSON 模式的输出
- **错误处理测试**：验证各种错误场景的输出和退出码
- **长时间运行测试**：验证 CLI 模式的稳定性和资源使用

## 构建和打包系统设计

### 构建工具链

使用 Tauri CLI 和 Rust 工具链：

```bash
# 开发构建
npm run tauri dev

# 生产构建（所有平台）
npm run build:all

# 单平台构建
npm run build:macos-intel
npm run build:macos-arm
npm run build:windows
npm run build:linux

# CLI 模式构建
cargo build --release --bin screenshare-agent-cli
```

### 项目结构

```
screenshare/
├── src/                      # 前端代码（React + TypeScript）
│   ├── components/
│   ├── pages/
│   └── main.tsx
├── src-tauri/                # Tauri 后端代码（Rust）
│   ├── src/
│   │   ├── main.rs          # GUI 模式入口
│   │   ├── cli.rs           # CLI 模式入口
│   │   ├── capture/         # 屏幕捕获模块
│   │   │   ├── mod.rs
│   │   │   ├── macos.rs
│   │   │   ├── windows.rs
│   │   │   └── linux.rs     # Linux 平台实现
│   │   ├── network/         # 网络通信模块
│   │   └── codec/           # 编解码模块
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── README.md
```

### 构建配置（tauri.conf.json）

```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devPath": "http://localhost:5173",
    "distDir": "../dist"
  },
  "package": {
    "productName": "ScreenShare",
    "version": "1.0.0"
  },
  "tauri": {
    "bundle": {
      "active": true,
      "targets": ["dmg", "msi", "appimage", "deb"],
      "identifier": "com.screenshare.app",
      "icon": [
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/icon.icns",
        "icons/icon.ico"
      ],
      "linux": {
        "deb": {
          "depends": [
            "libwebkit2gtk-4.0-37",
            "libgtk-3-0",
            "libayatana-appindicator3-1"
          ]
        }
      }
    }
  }
}
```

### Cargo 配置（Cargo.toml）

```toml
[package]
name = "screenshare"
version = "1.0.0"
edition = "2021"

[[bin]]
name = "screenshare"
path = "src/main.rs"

[[bin]]
name = "screenshare-agent-cli"
path = "src/cli.rs"

[dependencies]
tauri = { version = "2.0", features = ["macos-private-api"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
xcap = "0.0.9"
openh264 = "0.5"
tokio-tungstenite = "0.21"
tracing = "0.1"
tracing-subscriber = "0.3"
clap = { version = "4", features = ["derive"] }
toml = "0.8"

[target.'cfg(target_os = "linux")'.dependencies]
x11 = "2.21"
wayland-client = "0.31"
pipewire = "0.7"

[target.'cfg(target_os = "macos")'.dependencies]
cocoa = "0.25"
core-graphics = "0.23"

[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.52", features = [
    "Win32_Graphics_Gdi",
    "Win32_Graphics_Direct3D11",
] }
```

### 跨平台编译

使用 GitHub Actions 进行自动化构建：

```yaml
name: Build

on:
  push:
    tags:
      - 'v*'

jobs:
  build:
    strategy:
      matrix:
        platform:
          - os: macos-latest
            target: x86_64-apple-darwin
            artifact: dmg
          - os: macos-latest
            target: aarch64-apple-darwin
            artifact: dmg
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            artifact: msi
          - os: ubuntu-22.04
            target: x86_64-unknown-linux-gnu
            artifact: deb,appimage
    
    runs-on: ${{ matrix.platform.os }}
    
    steps:
      - uses: actions/checkout@v3
      
      - name: Setup Node.js
        uses: actions/setup-node@v3
        with:
          node-version: '18'
      
      - name: Setup Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.platform.target }}
      
      - name: Install Linux dependencies
        if: matrix.platform.os == 'ubuntu-22.04'
        run: |
          sudo apt-get update
          sudo apt-get install -y \
            libwebkit2gtk-4.0-dev \
            libgtk-3-dev \
            libayatana-appindicator3-dev \
            librsvg2-dev \
            libx11-dev \
            libxrandr-dev \
            libxcb1-dev \
            libxcb-shm0-dev \
            libwayland-dev \
            libpipewire-0.3-dev
      
      - name: Install dependencies
        run: npm install
      
      - name: Build Tauri app
        run: npm run tauri build -- --target ${{ matrix.platform.target }}
      
      - name: Build CLI binary
        run: cargo build --release --bin screenshare-agent-cli --target ${{ matrix.platform.target }}
      
      - name: Upload artifacts
        uses: actions/upload-artifact@v3
        with:
          name: ${{ matrix.platform.target }}
          path: |
            src-tauri/target/${{ matrix.platform.target }}/release/bundle/
            src-tauri/target/${{ matrix.platform.target }}/release/screenshare-agent-cli*
```

### Linux 平台构建详解

#### 依赖项

**运行时依赖**：
- `libwebkit2gtk-4.0-37`：WebView 支持
- `libgtk-3-0`：GTK 图形库
- `libayatana-appindicator3-1`：系统托盘支持
- `libx11-6`：X11 支持
- `libwayland-client0`：Wayland 支持
- `libpipewire-0.3-0`：PipeWire 支持（Wayland 屏幕捕获）

**构建依赖**：
- `libwebkit2gtk-4.0-dev`
- `libgtk-3-dev`
- `libayatana-appindicator3-dev`
- `librsvg2-dev`
- `libx11-dev`
- `libxrandr-dev`
- `libxcb-dev`
- `libwayland-dev`
- `libpipewire-0.3-dev`

#### 安装包格式

**1. AppImage（推荐）**
- 优点：无需安装，跨发行版兼容
- 适用：所有 Linux 发行版
- 使用：`chmod +x ScreenShare.AppImage && ./ScreenShare.AppImage`

**2. DEB 包**
- 适用：Debian、Ubuntu、Linux Mint 等
- 安装：`sudo dpkg -i screenshare_1.0.0_amd64.deb`

**3. RPM 包**
- 适用：Fedora、CentOS、RHEL、openSUSE 等
- 安装：`sudo rpm -i screenshare-1.0.0.x86_64.rpm`

#### Linux 平台特定配置

**桌面入口文件**（`screenshare.desktop`）：
```ini
[Desktop Entry]
Name=ScreenShare
Comment=Screen sharing application
Exec=/usr/bin/screenshare
Icon=screenshare
Terminal=false
Type=Application
Categories=Network;RemoteAccess;
```

**权限要求**：
- X11：无需特殊权限
- Wayland：需要通过 xdg-desktop-portal 请求屏幕捕获权限

**CLI 模式安装路径**：
- 二进制：`/usr/bin/screenshare-agent-cli`
- 配置文件：`/etc/screenshare/agent.toml`
- 日志文件：`/var/log/screenshare/`
- systemd 服务：`/etc/systemd/system/screenshare-agent.service`

### 安装包分发

- **macOS**：DMG 镜像文件
  - 包含应用程序和安装说明
  - 支持拖放安装
  
- **Windows**：MSI 安装程序
  - 标准 Windows 安装向导
  - 支持静默安装

- **Linux**：
  - **AppImage**：便携式可执行文件，无需安装
  - **DEB**：Debian/Ubuntu 系列安装包
  - **RPM**：RedHat/Fedora 系列安装包

### 代码签名

- **macOS**：使用 Apple Developer 证书签名
- **Windows**：使用 Authenticode 证书签名
- **Linux**：可选 GPG 签名

### 版本管理

使用语义化版本（Semantic Versioning）：

- 主版本号：不兼容的 API 变更
- 次版本号：向后兼容的功能新增
- 修订号：向后兼容的问题修正


## 正确性属性

*属性是一个特征或行为，应该在系统的所有有效执行中保持为真——本质上是关于系统应该做什么的形式化陈述。属性作为人类可读规范和机器可验证正确性保证之间的桥梁。*

基于需求分析，本系统的核心逻辑适合使用基于属性的测试来验证。以下属性覆盖了系统的关键功能模块。

### 属性 1：网格布局自适应

*对于任意*数量的已连接被控端（1 到 N 个），网格布局计算应该返回一个有效的布局配置，使得所有被控端都能在视图中显示，且布局尽可能均衡。

**验证：需求 2.2**

### 属性 2：地址格式验证一致性

*对于任意*字符串输入，地址验证函数应该一致地判断其是否为有效的主控端地址格式（IP:端口或主机名:端口），且对于有效格式的字符串，解析后的地址信息应该与原始输入匹配。

**验证：需求 5.2**

### 属性 3：会话历史管理

*对于任意*连接地址序列，会话历史管理器应该满足以下属性：
- 成功连接后，地址应该被添加到历史记录中
- 历史记录应该保持最近的 10 个地址（如果超过 10 个，最旧的应该被移除）
- 历史记录应该在应用重启后完整恢复
- 相同地址的重复连接应该更新该地址的时间戳，而不是创建重复条目

**验证：需求 7.1, 7.4, 7.5**

### 属性 4：画质配置转换

*对于任意*画质级别（Smooth、Balanced、Original），转换为编码器配置的函数应该返回一致且有效的参数组合，且满足以下约束：
- Smooth 的比特率 < Balanced 的比特率 < Original 的比特率
- Smooth 的帧率 ≤ Balanced 的帧率 ≤ Original 的帧率
- Smooth 的缩放因子 ≤ Balanced 的缩放因子 ≤ Original 的缩放因子
- 所有参数值都在有效范围内（比特率 > 0，帧率 > 0，缩放因子 ∈ (0, 1]）

**验证：需求 13.7**

### 属性 5：密码验证正确性

*对于任意*密码字符串和验证输入，密码验证函数应该满足：
- 当输入与设置的密码完全匹配时，验证通过
- 当输入与设置的密码不匹配时（包括大小写不同、空格差异等），验证失败
- 当未设置密码时，验证总是通过
- 验证函数是确定性的（相同输入总是产生相同结果）

**验证：需求 14.11**

### 属性 6：配置持久化往返

*对于任意*有效的应用配置（包括接受模式、密码保护设置、画质级别等），执行以下操作序列应该保持配置不变：
1. 保存配置到存储
2. 从存储加载配置
3. 加载的配置应该与原始配置相等

这个属性应该在应用重启后也保持成立。

**验证：需求 13.6, 14.14, 14.15**

### 属性 7：别名管理往返

*对于任意*被控端标识和别名的映射集合，别名管理器应该满足：
- 设置别名后，通过标识查询应该返回该别名
- 别名映射应该在应用重启后完整恢复
- 当被控端重新连接时，应该自动显示之前设置的别名
- 修改已存在的别名应该更新映射，而不是创建新条目
- 如果没有设置别名，查询应该返回 None 或使用标识作为默认显示

**验证：需求 15.2, 15.3, 15.4, 15.5**

### 属性 8：CLI 参数解析正确性

*对于任意*有效的命令行参数组合，CLI 参数解析器应该满足：
- 所有必需参数缺失时应该返回错误
- 参数值格式无效时应该返回明确的错误信息
- 命令行参数应该覆盖配置文件中的相同设置
- 短选项和长选项应该产生相同的解析结果
- 帮助和版本选项应该优先于其他参数处理

**验证：需求 16.3, 16.4, 17.5**

### 属性 9：CLI 配置文件加载

*对于任意*有效的 CLI 配置文件内容，配置加载器应该满足：
- 加载后的配置对象应该包含文件中指定的所有设置
- 未在文件中指定的设置应该使用默认值
- 配置文件格式错误时应该返回明确的错误信息和行号
- 配置文件不存在时应该返回适当的错误
- 重新加载相同的配置文件应该产生相同的配置对象

**验证：需求 17.1, 17.2, 17.3, 17.4, 17.6**

### 属性 10：Linux 显示服务器检测

*对于任意*Linux 运行环境，显示服务器检测逻辑应该满足：
- 当 `WAYLAND_DISPLAY` 环境变量存在时，应该选择 Wayland 后端
- 当 `WAYLAND_DISPLAY` 环境变量不存在时，应该选择 X11 后端
- 检测结果应该在应用生命周期内保持一致
- 检测失败时应该返回明确的错误信息

**验证：需求 8.4, 8.8**

