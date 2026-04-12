# 主控端模块

主控端模块负责管理与被控端的连接和视频流显示。

## 组件

### ConnectionManager

连接管理器负责管理与被控端的网络连接。

**主要功能**：
- 启动/停止 WebSocket 服务器
- 处理被控端连接请求
- 管理连接列表
- 断开指定被控端
- 广播画质级别设置

**使用示例**：

```rust
use screenshare::controller::ConnectionManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 创建连接管理器
    let mut manager = ConnectionManager::new(8888);
    
    // 启动服务器
    manager.start().await?;
    
    // 获取已连接的被控端
    let agents = manager.get_connected_agents().await;
    for agent in agents {
        println!("Agent: {} - {}", agent.agent_id, agent.address);
    }
    
    // 断开指定被控端
    manager.disconnect_agent("agent-123").await?;
    
    // 停止服务器
    manager.stop().await?;
    
    Ok(())
}
```

### DisplayManager

显示管理器负责管理视频流的显示和渲染。

**主要功能**：
- 添加/移除视频流
- 解码和缓存帧数据
- 计算网格布局
- 全屏模式切换
- 画质级别设置

**使用示例**：

```rust
use screenshare::controller::DisplayManager;
use screenshare::network::protocol::QualityLevel;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 创建显示管理器
    let manager = DisplayManager::new();
    
    // 添加视频流
    manager.add_stream("agent-1".to_string()).await?;
    manager.add_stream("agent-2".to_string()).await?;
    
    // 计算网格布局
    let layout = manager.calculate_grid_layout().await;
    println!("Grid layout: {}x{}", layout.rows, layout.cols);
    
    // 处理帧数据
    manager.process_frame("agent-1", &frame_data, 42, 1234567890).await?;
    
    // 获取最新帧
    if let Some(frame) = manager.get_latest_frame("agent-1").await {
        println!("Frame: {}x{}", frame.width, frame.height);
    }
    
    // 切换到全屏模式
    manager.set_fullscreen("agent-1".to_string()).await?;
    
    // 退出全屏模式
    manager.exit_fullscreen().await;
    
    // 设置画质级别
    manager.set_quality_level(QualityLevel::Original).await;
    
    // 移除视频流
    manager.remove_stream("agent-1").await;
    
    Ok(())
}
```

## 数据结构

### DecodedFrame

解码后的帧数据，包含 RGBA 格式的图像数据。

```rust
pub struct DecodedFrame {
    pub data: Vec<u8>,      // RGBA 格式的图像数据
    pub width: u32,         // 图像宽度
    pub height: u32,        // 图像高度
    pub timestamp: u64,     // 时间戳
    pub sequence: u64,      // 帧序号
}
```

### GridLayout

网格布局信息，包含行数、列数和每个被控端的位置。

```rust
pub struct GridLayout {
    pub rows: u32,                                  // 行数
    pub cols: u32,                                  // 列数
    pub positions: HashMap<String, GridPosition>,   // 位置信息
}

pub struct GridPosition {
    pub row: u32,       // 行索引（从 0 开始）
    pub col: u32,       // 列索引（从 0 开始）
    pub x: f32,         // X 坐标（归一化，0.0-1.0）
    pub y: f32,         // Y 坐标（归一化，0.0-1.0）
    pub width: f32,     // 宽度（归一化，0.0-1.0）
    pub height: f32,    // 高度（归一化，0.0-1.0）
}
```

### DisplayLayout

显示布局模式。

```rust
pub enum DisplayLayout {
    Grid,                   // 网格视图
    Fullscreen(String),     // 全屏模式（显示指定的被控端）
}
```

## 网格布局算法

DisplayManager 根据被控端数量自动计算最优的网格布局：

- **1 个被控端**：1x1（全屏显示）
- **2 个被控端**：1x2（横向排列）
- **3-4 个被控端**：2x2（2行2列）
- **5+ 个被控端**：自动计算最接近正方形的布局

每个被控端的位置使用归一化坐标（0.0-1.0），便于在不同分辨率下进行渲染。

## 集成示例

完整的主控端集成示例：

```rust
use screenshare::controller::{ConnectionManager, DisplayManager};
use screenshare::network::protocol::{Message, QualityLevel};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::fmt::init();
    
    // 创建管理器
    let mut conn_manager = ConnectionManager::new(8888);
    let display_manager = DisplayManager::new();
    
    // 启动服务器
    conn_manager.start().await?;
    println!("Server started on port 8888");
    
    // 主循环
    loop {
        // 获取已连接的被控端
        let agents = conn_manager.get_connected_agents().await;
        
        // 为每个新连接的被控端添加视频流
        for agent in agents {
            if display_manager.get_latest_frame(&agent.agent_id).await.is_none() {
                display_manager.add_stream(agent.agent_id.clone()).await?;
                println!("Added video stream for agent: {}", agent.agent_id);
            }
        }
        
        // 计算并显示网格布局
        let layout = display_manager.calculate_grid_layout().await;
        println!("Current layout: {}x{}", layout.rows, layout.cols);
        
        // 等待一段时间
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}
```

## 测试

运行单元测试：

```bash
cargo test --package screenshare --lib controller::display_manager::tests
```

运行所有测试：

```bash
cargo test --package screenshare --lib
```
