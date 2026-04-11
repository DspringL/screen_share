# Controller 模块

主控端核心功能模块，负责管理与被控端的连接和显示。

## 组件

### ConnectionManager

连接管理器，负责管理与被控端的网络连接。

**主要功能：**

1. **服务器管理**
   - 启动/停止 WebSocket 服务器
   - 监听指定端口的连接请求

2. **连接管理**
   - 维护活跃连接列表
   - 跟踪每个连接的状态（连接中、已连接、断开中、已断开）
   - 记录连接时间和地址信息

3. **被控端控制**
   - 主动断开指定被控端
   - 向被控端发送画质级别设置
   - 广播消息给所有被控端

4. **消息处理**
   - 接收并处理来自被控端的消息
   - 自动更新连接状态
   - 转发帧数据给 DisplayManager（待实现）

**使用示例：**

```rust
use screenshare::ConnectionManager;

#[tokio::main]
async fn main() -> Result<()> {
    // 创建连接管理器
    let mut manager = ConnectionManager::new(8888);
    
    // 启动服务器
    manager.start().await?;
    
    // 获取已连接的被控端列表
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

**数据结构：**

- `ConnectionInfo`: 存储被控端连接信息
  - `agent_id`: 被控端唯一标识
  - `address`: 连接地址
  - `connected_at`: 连接建立时间
  - `status`: 当前连接状态

- `ConnectionStatus`: 连接状态枚举
  - `Connecting`: 连接中
  - `Connected`: 已连接
  - `Disconnecting`: 断开中
  - `Disconnected`: 已断开

**线程安全：**

ConnectionManager 使用 `Arc<RwLock<HashMap>>` 来管理连接列表，确保多线程环境下的安全访问。

**需求映射：**

- 需求 1.1: 显示所有已连接的被控端 → `get_connected_agents()`
- 需求 1.2: 被控端建立连接时添加到列表 → 自动处理
- 需求 1.3: 被控端断开时从列表移除 → 自动处理
- 需求 4.2: 主控端断开被控端 → `disconnect_agent()`
- 需求 4.3: 通知被控端断开 → 自动发送断开消息

## 待实现功能

- [ ] DisplayManager: 视频流显示管理
- [ ] AuthManager: 连接认证和授权
- [ ] AliasManager: 被控端别名管理
