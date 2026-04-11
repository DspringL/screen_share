# 被控端 React 组件

本目录包含被控端 GUI 界面的核心 React 组件。

## 组件列表

### 1. ConnectionInput - 连接输入组件

**功能**：
- 主控端地址输入（支持 IP:端口 或 主机名:端口 格式）
- 密码输入（可选）
- 地址格式验证
- 连接按钮

**Props**：
```typescript
interface ConnectionInputProps {
  onConnect: (address: string, password?: string) => void;
  disabled?: boolean;
}
```

**使用示例**：
```tsx
<ConnectionInput
  onConnect={(address, password) => {
    // 调用 Tauri 命令连接到主控端
    invoke('connect', { address, password });
  }}
  disabled={isConnecting}
/>
```

### 2. ConnectionStatus - 连接状态显示组件

**功能**：
- 显示当前连接状态（连接中、已连接、断开中、已断开）
- 显示主控端地址
- 显示连接时长（实时更新）
- 断开连接按钮
- 错误消息显示

**Props**：
```typescript
interface ConnectionStatusProps {
  status: ConnectionStatus;
  address?: string;
  connectedAt?: string; // ISO 8601 格式
  error?: string;
  onDisconnect: () => void;
}
```

**使用示例**：
```tsx
<ConnectionStatus
  status={ConnectionStatus.Connected}
  address="192.168.1.10:8888"
  connectedAt={new Date().toISOString()}
  onDisconnect={() => {
    // 调用 Tauri 命令断开连接
    invoke('disconnect');
  }}
/>
```

### 3. SessionHistory - 会话历史列表组件

**功能**：
- 显示历史连接地址列表（最多 10 条）
- 显示最后连接时间（相对时间或绝对时间）
- 点击选择历史地址
- 清空历史功能

**Props**：
```typescript
interface SessionHistoryProps {
  history: SessionRecord[];
  onSelectAddress: (address: string) => void;
  onClearHistory?: () => void;
  disabled?: boolean;
}
```

**使用示例**：
```tsx
<SessionHistory
  history={sessionHistory}
  onSelectAddress={(address) => {
    // 自动填充地址或直接连接
    console.log('选择地址:', address);
  }}
  onClearHistory={() => {
    // 调用 Tauri 命令清空历史
    invoke('clear_session_history');
  }}
  disabled={isConnecting}
/>
```

## 类型定义

所有类型定义位于 `src/types/agent.ts`：

```typescript
// 连接状态枚举
export enum ConnectionStatus {
  Disconnected = 'disconnected',
  Connecting = 'connecting',
  Connected = 'connected',
  Disconnecting = 'disconnecting',
}

// 会话历史记录
export interface SessionRecord {
  address: string;
  lastConnected: string; // ISO 8601 格式
}

// 连接信息
export interface ConnectionInfo {
  status: ConnectionStatus;
  address?: string;
  connectedAt?: string;
  error?: string;
}
```

## 集成 Tauri 命令

组件已预留 Tauri 命令集成接口，需要在 Rust 后端实现以下命令：

### 被控端命令

1. **connect** - 连接到主控端
   ```rust
   #[tauri::command]
   async fn connect(address: String, password: Option<String>) -> Result<(), String>
   ```

2. **disconnect** - 断开连接
   ```rust
   #[tauri::command]
   async fn disconnect() -> Result<(), String>
   ```

3. **get_session_history** - 获取会话历史
   ```rust
   #[tauri::command]
   async fn get_session_history() -> Result<Vec<SessionRecord>, String>
   ```

4. **clear_session_history** - 清空会话历史
   ```rust
   #[tauri::command]
   async fn clear_session_history() -> Result<(), String>
   ```

### 事件推送

后端需要向前端推送以下事件：

1. **connection-status-changed** - 连接状态变化
   ```rust
   app.emit_all("connection-status-changed", ConnectionInfo { ... })?;
   ```

2. **connection-error** - 连接错误
   ```rust
   app.emit_all("connection-error", ErrorInfo { ... })?;
   ```

## 页面集成

完整的页面集成示例见 `src/pages/AgentPage.tsx`。

## 样式

组件使用 TailwindCSS 进行样式设计，采用深色主题（gray-900 背景）。

## 验证需求

本组件实现满足以下需求：

- **需求 5.1**: 被控端提供地址输入字段 ✓
- **需求 5.2**: 被控端验证地址格式 ✓
- **需求 7.2**: 被控端显示会话历史列表 ✓
- **需求 7.3**: 被控端支持从历史选择地址 ✓

## 后续任务

- [ ] 任务 8.2: 实现 Tauri 命令接口
- [ ] 任务 8.3: 实现完整的 UI 交互逻辑
- [ ] 任务 8.4: 编写 UI 集成测试
