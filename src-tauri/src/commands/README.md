# Tauri 命令接口文档

本模块实现了被控端 GUI 界面的 Tauri 命令接口。

## 架构设计

### 全局状态管理

使用 `AgentState` 包装 `AgentManager`，通过 `Arc<Mutex<>>` 实现线程安全的共享状态：

```rust
pub struct AgentState {
    pub manager: Arc<Mutex<AgentManager>>,
}
```

在 `main.rs` 中初始化并注册到 Tauri：

```rust
let agent_state = AgentState {
    manager: Arc::new(Mutex::new(manager)),
};

tauri::Builder::default()
    .manage(agent_state)
    .invoke_handler(tauri::generate_handler![
        commands::connect,
        commands::disconnect,
        commands::get_session_history,
        commands::clear_session_history,
        commands::get_connection_status,
    ])
    // ...
```

## 命令列表

### 1. connect - 连接到主控端

**签名**：
```rust
async fn connect(
    address: String,
    password: Option<String>,
    state: State<'_, AgentState>,
    app: AppHandle,
) -> Result<(), String>
```

**参数**：
- `address`: 主控端地址（格式：`IP:端口` 或 `主机名:端口`）
- `password`: 可选的连接密码

**返回**：
- `Ok(())`: 连接成功
- `Err(String)`: 连接失败，返回错误信息

**事件推送**：
- `connection-status-changed`: 连接状态变化（Connecting -> Connected）
- `connection-error`: 连接失败时推送错误信息

**前端调用示例**：
```typescript
import { invoke } from '@tauri-apps/api/core';

try {
  await invoke('connect', {
    address: '192.168.1.10:8888',
    password: 'mypassword'
  });
  console.log('连接成功');
} catch (error) {
  console.error('连接失败:', error);
}
```

### 2. disconnect - 断开连接

**签名**：
```rust
async fn disconnect(
    state: State<'_, AgentState>,
    app: AppHandle,
) -> Result<(), String>
```

**返回**：
- `Ok(())`: 断开成功
- `Err(String)`: 断开失败，返回错误信息

**事件推送**：
- `connection-status-changed`: 连接状态变化（Disconnecting -> Disconnected）
- `connection-error`: 断开失败时推送错误信息

**前端调用示例**：
```typescript
import { invoke } from '@tauri-apps/api/core';

try {
  await invoke('disconnect');
  console.log('断开成功');
} catch (error) {
  console.error('断开失败:', error);
}
```

### 3. get_session_history - 获取会话历史

**签名**：
```rust
async fn get_session_history(
    state: State<'_, AgentState>,
) -> Result<Vec<SessionRecord>, String>
```

**返回**：
- `Ok(Vec<SessionRecord>)`: 会话历史记录列表
- `Err(String)`: 获取失败，返回错误信息

**SessionRecord 结构**：
```typescript
interface SessionRecord {
  address: string;
  lastConnected: string; // ISO 8601 格式
}
```

**前端调用示例**：
```typescript
import { invoke } from '@tauri-apps/api/core';

try {
  const history = await invoke<SessionRecord[]>('get_session_history');
  console.log('历史记录:', history);
} catch (error) {
  console.error('获取历史失败:', error);
}
```

### 4. clear_session_history - 清空会话历史

**签名**：
```rust
async fn clear_session_history(
    state: State<'_, AgentState>,
) -> Result<(), String>
```

**返回**：
- `Ok(())`: 清空成功
- `Err(String)`: 清空失败，返回错误信息

**注意**：当前实现为占位符，需要在 `SessionManager` 中添加 `clear_history` 方法。

**前端调用示例**：
```typescript
import { invoke } from '@tauri-apps/api/core';

try {
  await invoke('clear_session_history');
  console.log('历史已清空');
} catch (error) {
  console.error('清空失败:', error);
}
```

### 5. get_connection_status - 获取当前连接状态

**签名**：
```rust
async fn get_connection_status(
    state: State<'_, AgentState>,
) -> Result<ConnectionInfo, String>
```

**返回**：
- `Ok(ConnectionInfo)`: 当前连接信息
- `Err(String)`: 获取失败，返回错误信息

**ConnectionInfo 结构**：
```typescript
interface ConnectionInfo {
  status: 'disconnected' | 'connecting' | 'connected' | 'disconnecting';
  address?: string;
  connectedAt?: string; // ISO 8601 格式
  error?: string;
}
```

**前端调用示例**：
```typescript
import { invoke } from '@tauri-apps/api/core';

try {
  const info = await invoke<ConnectionInfo>('get_connection_status');
  console.log('连接状态:', info);
} catch (error) {
  console.error('获取状态失败:', error);
}
```

## 事件监听

### connection-status-changed - 连接状态变化

**事件数据**：`ConnectionInfo`

**前端监听示例**：
```typescript
import { listen } from '@tauri-apps/api/event';

const unlisten = await listen<ConnectionInfo>('connection-status-changed', (event) => {
  console.log('连接状态变化:', event.payload);
  // 更新 UI 状态
});

// 取消监听
unlisten();
```

### connection-error - 连接错误

**事件数据**：`ConnectionInfo`（包含 error 字段）

**前端监听示例**：
```typescript
import { listen } from '@tauri-apps/api/event';

const unlisten = await listen<ConnectionInfo>('connection-error', (event) => {
  console.error('连接错误:', event.payload.error);
  // 显示错误提示
});

// 取消监听
unlisten();
```

## 完整使用示例

```typescript
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';

function AgentPage() {
  const [status, setStatus] = useState<ConnectionInfo>({
    status: 'disconnected'
  });

  useEffect(() => {
    // 监听连接状态变化
    const unlistenStatus = listen<ConnectionInfo>('connection-status-changed', (event) => {
      setStatus(event.payload);
    });

    // 监听连接错误
    const unlistenError = listen<ConnectionInfo>('connection-error', (event) => {
      setStatus(event.payload);
      alert(`连接错误: ${event.payload.error}`);
    });

    // 获取初始状态
    invoke<ConnectionInfo>('get_connection_status').then(setStatus);

    return () => {
      unlistenStatus.then(fn => fn());
      unlistenError.then(fn => fn());
    };
  }, []);

  const handleConnect = async (address: string, password?: string) => {
    try {
      await invoke('connect', { address, password });
    } catch (error) {
      console.error('连接失败:', error);
    }
  };

  const handleDisconnect = async () => {
    try {
      await invoke('disconnect');
    } catch (error) {
      console.error('断开失败:', error);
    }
  };

  return (
    <div>
      <h1>被控端</h1>
      <p>状态: {status.status}</p>
      {status.address && <p>地址: {status.address}</p>}
      {status.status === 'disconnected' && (
        <button onClick={() => handleConnect('192.168.1.10:8888')}>
          连接
        </button>
      )}
      {status.status === 'connected' && (
        <button onClick={handleDisconnect}>
          断开
        </button>
      )}
    </div>
  );
}
```

## 实现细节

### 状态管理

- 使用 `Arc<Mutex<AgentManager>>` 实现线程安全的共享状态
- 每个命令通过 `state.manager.lock().await` 获取管理器的独占访问权
- 避免长时间持有锁，防止阻塞其他命令

### 事件推送

- 使用 Tauri 的 `AppHandle::emit()` 方法推送事件
- 事件推送是非阻塞的，不会影响命令执行
- 前端可以通过 `listen()` 监听事件

### 错误处理

- 所有命令返回 `Result<T, String>`
- 错误信息通过 `Err(String)` 返回给前端
- 同时通过 `connection-error` 事件推送错误信息

### 日志记录

- 使用 `tracing` 库记录所有命令调用
- 日志级别：
  - `info`: 命令调用和重要状态变化
  - `debug`: 详细的执行信息
  - `error`: 错误信息
  - `warn`: 警告信息

## 测试

运行单元测试：

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

## 待完成事项

- [ ] 实现 `clear_session_history` 的完整功能
- [ ] 添加更多的连接状态信息（如连接时长、帧率等）
- [ ] 实现画质级别设置命令
- [ ] 添加更详细的错误类型和错误码
- [ ] 实现连接超时和重试机制

## 相关文件

- `src-tauri/src/commands.rs`: 命令实现
- `src-tauri/src/main.rs`: 命令注册和状态初始化
- `src-tauri/src/agent/mod.rs`: AgentManager 实现
- `src-tauri/src/session/mod.rs`: SessionManager 实现
- `src/components/agent/`: 前端 React 组件
