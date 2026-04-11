# WebSocket 传输层实现

## 概述

本模块实现了屏幕共享系统的 WebSocket 传输层，包括：

- 异步 WebSocket 服务器（主控端）
- 异步 WebSocket 客户端（被控端）
- 消息发送和接收逻辑
- 心跳机制（30 秒 Ping/Pong，60 秒超时）

## 架构

### NetworkServer（主控端）

主控端作为 WebSocket 服务器运行，负责：

- 监听指定端口，接受被控端连接
- 管理多个并发连接
- 接收和转发消息
- 心跳监控和超时检测
- 主动断开连接

**主要方法：**

```rust
// 创建服务器
let mut server = NetworkServer::new(8888);

// 启动服务器
server.start().await?;

// 获取消息接收器
let mut message_rx = server.take_message_receiver().unwrap();

// 接收消息
while let Some((agent_id, message)) = message_rx.recv().await {
    // 处理消息
}

// 发送消息给指定被控端
server.send_message("agent-id", &message).await?;

// 广播消息给所有被控端
server.broadcast_message(&message).await?;

// 断开指定被控端
server.disconnect_agent("agent-id").await?;

// 获取已连接的被控端列表
let agents = server.get_connected_agents().await;

// 停止服务器
server.stop().await?;
```

### NetworkClient（被控端）

被控端作为 WebSocket 客户端运行，负责：

- 连接到主控端
- 发送屏幕帧数据
- 接收控制命令
- 心跳保持连接
- 主动断开连接

**主要方法：**

```rust
// 创建客户端
let mut client = NetworkClient::new("agent-id".to_string());

// 连接到主控端
client.connect("192.168.1.10:8888", Some("password".to_string())).await?;

// 发送帧数据
client.send_frame(sequence, timestamp, frame_data).await?;

// 发送心跳
client.send_ping().await?;

// 断开连接
client.disconnect().await?;
```

## 消息类型

系统支持以下消息类型（定义在 `protocol.rs`）：

1. **ConnectionRequest** - 连接请求（被控端 → 主控端）
   - agent_id: 被控端标识
   - password: 可选密码

2. **ConnectionResponse** - 连接响应（主控端 → 被控端）
   - accepted: 是否接受连接
   - reason: 拒绝原因（可选）

3. **Disconnect** - 断开连接
   - reason: 断开原因

4. **FrameData** - 帧数据（被控端 → 主控端）
   - agent_id: 被控端标识
   - sequence: 帧序号
   - timestamp: 时间戳
   - data: 帧数据

5. **SetQualityLevel** - 设置画质级别（主控端 → 被控端）
   - level: 画质级别（Smooth/Balanced/Original）

6. **Ping/Pong** - 心跳消息

## 心跳机制

### 客户端心跳

- 客户端在连接建立后启动心跳任务
- 每 30 秒发送一次 Ping 消息
- 心跳任务在断开连接时自动停止

### 服务器端心跳监控

- 服务器为每个连接维护最后心跳时间
- 每 10 秒检查一次心跳超时
- 如果 60 秒内未收到任何消息，认为连接超时并断开

## 连接流程

### 建立连接

```
被控端                                主控端
  │                                      │
  │──── WebSocket 握手 ────────────────>│
  │<─── WebSocket 握手确认 ─────────────│
  │                                      │
  │──── ConnectionRequest ─────────────>│
  │     (agent_id, password)             │
  │                                      │
  │                                      │ [验证密码]
  │                                      │
  │<─── ConnectionResponse ─────────────│
  │     (accepted: true)                 │
  │                                      │
  │──── 启动心跳 ────────────────────────│
  │                                      │
```

### 数据传输

```
被控端                                主控端
  │                                      │
  │──── FrameData ─────────────────────>│
  │──── FrameData ─────────────────────>│
  │──── Ping ───────────────────────────>│
  │<─── Pong ───────────────────────────│
  │──── FrameData ─────────────────────>│
  │<─── SetQualityLevel ────────────────│
  │                                      │
```

### 断开连接

```
被控端                                主控端
  │                                      │
  │──── Disconnect ────────────────────>│
  │     (reason: "Client disconnect")    │
  │                                      │
  │──── WebSocket Close ───────────────>│
  │<─── WebSocket Close ────────────────│
  │                                      │
```

## 错误处理

### 连接错误

- 连接失败：返回错误，允许重试
- 连接超时：10 秒超时
- 认证失败：返回拒绝原因

### 传输错误

- 发送失败：返回错误
- 接收失败：关闭连接
- 心跳超时：自动断开连接

### 协议错误

- 无效消息：记录错误并关闭连接
- 解码失败：返回协议错误

## 测试

集成测试位于 `tests/network_integration_test.rs`，包括：

1. **test_basic_connection** - 基本连接建立和断开
2. **test_connection_with_password** - 密码认证
3. **test_multiple_clients** - 多客户端并发连接
4. **test_frame_data_transmission** - 帧数据传输
5. **test_server_send_message** - 服务器发送消息
6. **test_server_disconnect_agent** - 服务器断开客户端
7. **test_broadcast_message** - 广播消息

运行测试：

```bash
cargo test --test network_integration_test -- --test-threads=1
```

## 性能特性

- **异步 I/O**：使用 tokio 异步运行时，支持高并发
- **零拷贝**：使用二进制协议，减少序列化开销
- **连接池**：服务器维护连接池，支持多客户端
- **心跳优化**：独立心跳任务，不阻塞主消息循环

## 未来改进

1. **TLS 支持**：添加加密传输支持
2. **压缩**：添加消息压缩以减少带宽
3. **流量控制**：实现流量控制和拥塞控制
4. **重连机制**：客户端自动重连
5. **密码验证**：完善密码验证逻辑
6. **统计信息**：添加连接统计和性能监控
