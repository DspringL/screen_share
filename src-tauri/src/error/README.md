# 错误处理和日志记录

本模块提供了完整的错误处理和日志记录功能。

## 错误类型

系统定义了以下错误类型：

### 1. ProtocolError - 协议错误
处理网络协议相关的错误，如无效的消息类型、魔数不匹配等。

### 2. NetworkError - 网络错误
处理网络连接相关的错误，如连接失败、超时、断开等。

### 3. CaptureError - 捕获错误
处理屏幕捕获相关的错误，如初始化失败、权限不足等。

### 4. CodecError - 编解码错误
处理视频编解码相关的错误，如编码失败、不支持的格式等。

### 5. SessionError - 会话错误
处理会话管理相关的错误，如会话未找到、持久化失败等。

### 6. AuthError - 认证错误
处理认证相关的错误，如密码错误、连接被拒绝等。

### 7. AppError - 应用程序错误
统一的错误类型，包装了所有其他错误类型。

## 错误恢复策略

`ErrorRecovery` 结构体提供了指数退避重试机制：

```rust
use screenshare_lib::error::ErrorRecovery;

#[tokio::main]
async fn main() {
    let mut recovery = ErrorRecovery::new(3, 100); // 最多重试3次，初始退避100ms
    
    // 同步操作重试
    let result = recovery.retry_with_backoff(|| {
        // 尝试执行可能失败的操作
        connect_to_server()
    }).await;
    
    match result {
        Ok(connection) => println!("连接成功"),
        Err(e) => println!("连接失败: {}", e),
    }
}
```

### 重试策略

- 初始尝试失败后，等待 `initial_backoff_ms` 毫秒
- 每次重试后，等待时间翻倍（指数退避）
- 达到 `max_retries` 次数后停止重试
- 成功后自动重置重试计数器

### 使用场景

1. **网络连接重试**：连接失败时自动重试
2. **资源获取重试**：临时资源不可用时重试
3. **操作失败恢复**：可恢复的操作失败时重试

## 日志记录

使用 `tracing` 库进行结构化日志记录。

### 初始化日志系统

```rust
use screenshare_lib::logging::{init_logging, LogConfig, LogLevel};

fn main() {
    // 使用默认配置（Info级别，仅控制台输出）
    init_default_logging().unwrap();
    
    // 或使用自定义配置
    let config = LogConfig::new(LogLevel::Debug)
        .with_file_output(PathBuf::from("/var/log/screenshare.log"))
        .with_timestamp(true)
        .with_target(true);
    
    init_logging(config).unwrap();
}
```

### CLI模式日志

```rust
use screenshare_lib::logging::{init_cli_logging, LogLevel};

fn main() {
    // CLI模式日志配置
    init_cli_logging(
        LogLevel::Info,
        Some(PathBuf::from("/var/log/screenshare-cli.log")),
        false, // verbose模式
    ).unwrap();
}
```

### 日志级别

- `Error`：错误级别，仅记录错误
- `Warn`：警告级别，记录警告和错误
- `Info`：信息级别，记录一般信息（默认）
- `Debug`：调试级别，记录详细调试信息
- `Trace`：追踪级别，记录所有信息

### 使用日志

```rust
use tracing::{info, warn, error, debug, trace};

// 记录信息
info!("应用程序已启动");

// 记录警告
warn!("连接不稳定，可能会断开");

// 记录错误
error!("连接失败: {}", error_message);

// 记录调试信息
debug!(agent_id = %agent_id, "收到帧数据");

// 记录追踪信息
trace!("进入函数 process_frame");
```

## 最佳实践

### 1. 错误处理

- 使用 `Result<T, AppError>` 作为返回类型
- 使用 `?` 操作符传播错误
- 在适当的层级捕获和处理错误
- 为用户提供清晰的错误消息

```rust
use screenshare_lib::error::{AppError, NetworkError};

fn connect_to_server(address: &str) -> Result<Connection, AppError> {
    let connection = establish_connection(address)
        .map_err(|e| NetworkError::ConnectionFailed(e.to_string()))?;
    
    Ok(connection)
}
```

### 2. 错误恢复

- 仅对可恢复的错误使用重试
- 设置合理的重试次数和退避时间
- 记录重试过程以便调试

```rust
let mut recovery = ErrorRecovery::new(3, 100);

let connection = recovery.retry_async_with_backoff(|| async {
    connect_to_server(address).await
}).await?;
```

### 3. 日志记录

- 在关键操作点记录日志
- 使用适当的日志级别
- 包含上下文信息（如ID、地址等）
- 避免记录敏感信息（如密码）

```rust
info!(address = %address, "正在连接到服务器");
debug!(agent_id = %agent_id, frame_size = frame.len(), "发送帧数据");
error!(error = %e, "连接失败");
```

## 连接断开自动清理

当连接断开时，系统会自动清理相关资源：

1. **网络资源**：关闭WebSocket连接
2. **捕获资源**：停止屏幕捕获
3. **编码器资源**：释放编码器
4. **会话状态**：更新会话状态

这些清理操作在 `ConnectionManager` 和 `SessionManager` 中自动执行。

## 测试

所有错误类型和恢复策略都有完整的单元测试：

```bash
# 运行错误处理测试
cargo test --lib error

# 运行日志记录测试
cargo test --lib logging
```
