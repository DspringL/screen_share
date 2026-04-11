# Agent 模块使用指南

## 概述

Agent 模块（`AgentManager`）是被控端的核心组件，负责协调屏幕捕获、网络通信和会话管理。

## 功能特性

- ✅ 连接建立时自动启动屏幕捕获
- ✅ 连接断开时自动停止屏幕捕获
- ✅ 捕获的帧数据自动通过网络发送到主控端
- ✅ 支持动态调整捕获帧率（15-30 FPS）
- ✅ 支持动态调整画质级别（Smooth、Balanced、Original）
- ✅ 自动保存和加载会话历史记录

## 架构设计

```
AgentManager
├── CaptureManager    # 屏幕捕获和编码
├── NetworkClient     # 网络通信
└── SessionManager    # 会话管理
```

### 工作流程

1. **连接建立**
   - 建立 WebSocket 连接到主控端
   - 保存会话到历史记录
   - 启动屏幕捕获循环
   - 启动帧发送任务

2. **捕获循环**（后台任务）
   - 按设定帧率捕获屏幕
   - 使用 H.264 编码器压缩帧数据
   - 将编码帧发送到帧通道

3. **发送循环**（后台任务）
   - 从帧通道接收编码帧
   - 通过 WebSocket 发送到主控端
   - 处理发送失败和重连

4. **连接断开**
   - 停止捕获循环
   - 停止发送任务
   - 断开网络连接
   - 更新会话状态

## 使用示例

### 基本使用

```rust
use screenshare_lib::agent::AgentManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 创建 AgentManager
    let agent_id = "my-agent-001".to_string();
    let mut manager = AgentManager::new(agent_id)?;

    // 2. 连接到主控端
    let address = "192.168.1.10:8888".to_string();
    let password = Some("my_password".to_string());
    
    manager.connect(address, password).await?;
    
    println!("Connected and capturing started!");

    // 3. 运行一段时间
    tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;

    // 4. 断开连接
    manager.disconnect().await?;
    
    println!("Disconnected successfully");

    Ok(())
}
```

### 调整捕获参数

```rust
use screenshare_lib::agent::AgentManager;
use screenshare_lib::capture::QualityLevel;

let mut manager = AgentManager::new("agent-001".to_string())?;

// 设置捕获帧率（15-30 FPS）
manager.set_capture_rate(24);

// 设置画质级别
manager.set_quality_level(QualityLevel::Balanced);

// 连接后，这些设置会立即生效
manager.connect("192.168.1.10:8888".to_string(), None).await?;
```

### 会话历史管理

```rust
let mut manager = AgentManager::new("agent-001".to_string())?;

// 加载历史记录
manager.load_session_history().await?;

// 获取历史记录
let history = manager.get_session_history();
for record in history {
    println!("Address: {}, Last connected: {}", 
        record.address, 
        record.last_connected
    );
}

// 连接后会自动保存到历史记录
manager.connect("192.168.1.10:8888".to_string(), None).await?;
```

### 状态查询

```rust
let manager = AgentManager::new("agent-001".to_string())?;

// 检查连接状态
if manager.is_connected() {
    println!("Connected to controller");
}

// 检查捕获状态
if manager.is_capturing() {
    println!("Screen capture is running");
}

// 获取显示器信息
let display_info = manager.get_display_info();
println!("Display: {}x{} ({})", 
    display_info.width, 
    display_info.height, 
    display_info.name
);
```

## 画质级别说明

### Smooth（流畅）
- 比特率: 1000 kbps
- 帧率: 15 fps
- 缩放因子: 0.5
- 适用场景: 网络条件较差，优先保证流畅度

### Balanced（平衡）
- 比特率: 2500 kbps
- 帧率: 24 fps
- 缩放因子: 0.75
- 适用场景: 一般网络条件，平衡画质和流畅度

### Original（原始）
- 比特率: 5000 kbps
- 帧率: 30 fps
- 缩放因子: 1.0
- 适用场景: 网络条件良好，追求最高画质

## 错误处理

```rust
use anyhow::Result;

async fn connect_with_retry(
    manager: &mut AgentManager,
    address: String,
    max_retries: u32,
) -> Result<()> {
    let mut retries = 0;
    
    loop {
        match manager.connect(address.clone(), None).await {
            Ok(_) => {
                println!("Connected successfully");
                return Ok(());
            }
            Err(e) => {
                retries += 1;
                if retries >= max_retries {
                    return Err(e);
                }
                println!("Connection failed, retrying... ({}/{})", retries, max_retries);
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            }
        }
    }
}
```

## 性能考虑

### 内存使用
- 捕获缓冲区: 约 8-12 MB（取决于分辨率）
- 编码缓冲区: 约 1-2 MB
- 网络缓冲区: 约 1 MB
- 总计: 约 10-15 MB

### CPU 使用
- 屏幕捕获: 5-10%
- H.264 编码: 10-20%（取决于分辨率和帧率）
- 网络传输: <5%
- 总计: 约 15-35%（单核）

### 网络带宽
- Smooth: 约 1 Mbps
- Balanced: 约 2.5 Mbps
- Original: 约 5 Mbps

## 注意事项

1. **权限要求**
   - macOS: 需要屏幕录制权限
   - Windows: 需要管理员权限（某些情况）
   - Linux: X11 无需特殊权限，Wayland 需要通过 portal 授权

2. **线程安全**
   - `AgentManager` 不是线程安全的
   - 应该在单个异步任务中使用
   - 如需跨任务共享，使用 `Arc<Mutex<AgentManager>>`

3. **资源清理**
   - 务必调用 `disconnect()` 以正确清理资源
   - 或使用 RAII 模式确保资源释放

4. **网络连接**
   - 当前实现为每个 AgentManager 创建两个连接（控制连接和数据连接）
   - 未来版本将优化为单连接模式

## 测试

运行单元测试：
```bash
cargo test --lib agent
```

运行集成测试：
```bash
cargo test --test agent_integration_test
```

运行需要服务器的测试（需要先启动主控端）：
```bash
cargo test --test agent_integration_test -- --ignored
```

## 相关模块

- `capture::CaptureManager` - 屏幕捕获和编码
- `network::NetworkClient` - 网络通信
- `session::SessionManager` - 会话管理
- `codec::H264Encoder` - H.264 视频编码

## 未来改进

- [ ] 优化为单连接模式
- [ ] 支持自动重连
- [ ] 支持网络质量自适应
- [ ] 支持多显示器选择
- [ ] 支持区域捕获
- [ ] 支持硬件加速编码
