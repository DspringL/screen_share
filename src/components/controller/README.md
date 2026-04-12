# 主控端组件

主控端 React 组件，用于显示和管理被控端连接。

## 组件列表

### GridView (网格视图)
显示多个被控端的视频流，采用自适应网格布局。

**功能**:
- 自动计算网格布局（1x1, 2x2, 3x3, 4xN）
- 显示被控端标签（别名或 ID）
- 全屏按钮
- 空状态提示

**Props**:
- `streams`: 视频流列表
- `onFullscreen`: 全屏回调函数

### FullscreenView (全屏视图)
全屏显示单个被控端的视频流。

**功能**:
- 全屏显示视频
- 显示被控端标签
- 退出全屏按钮
- ESC 键退出提示

**Props**:
- `agentId`: 被控端 ID
- `displayName`: 显示名称
- `onExit`: 退出全屏回调函数

### ConnectionList (连接列表)
显示所有已连接的被控端，支持管理操作。

**功能**:
- 显示连接信息（ID、地址、状态、时间）
- 断开连接按钮
- 编辑别名按钮
- 手动确认模式下的接受/拒绝按钮
- 状态颜色标识

**Props**:
- `connections`: 连接列表
- `onDisconnect`: 断开连接回调
- `onEditAlias`: 编辑别名回调
- `onAccept`: 接受连接回调（可选）
- `onReject`: 拒绝连接回调（可选）

### SettingsPanel (设置面板)
主控端设置面板，包含画质、接受模式和密码保护设置。

**功能**:
- 画质级别选择（流畅/均衡/原画）
- 接受模式切换（自动/手动）
- 密码保护开关和设置
- 设置持久化

**Props**:
- `qualityLevel`: 当前画质级别
- `acceptanceMode`: 当前接受模式
- `passwordEnabled`: 密码保护是否启用
- `onQualityChange`: 画质变更回调
- `onAcceptanceModeChange`: 接受模式变更回调
- `onPasswordChange`: 密码变更回调

## 使用示例

```tsx
import { GridView, FullscreenView, ConnectionList, SettingsPanel } from '@/components/controller';

// 网格视图
<GridView 
  streams={streams} 
  onFullscreen={(agentId) => setFullscreenAgent(agentId)} 
/>

// 全屏视图
{fullscreenAgent && (
  <FullscreenView 
    agentId={fullscreenAgent}
    displayName={getDisplayName(fullscreenAgent)}
    onExit={() => setFullscreenAgent(null)}
  />
)}

// 连接列表
<ConnectionList
  connections={connections}
  onDisconnect={handleDisconnect}
  onEditAlias={handleEditAlias}
  onAccept={handleAccept}
  onReject={handleReject}
/>

// 设置面板
<SettingsPanel
  qualityLevel={settings.qualityLevel}
  acceptanceMode={settings.acceptanceMode}
  passwordEnabled={settings.passwordEnabled}
  onQualityChange={handleQualityChange}
  onAcceptanceModeChange={handleAcceptanceModeChange}
  onPasswordChange={handlePasswordChange}
/>
```

## 样式说明

所有组件使用 TailwindCSS 进行样式设计，采用深色主题：
- 背景色: gray-900, gray-800
- 文字色: white, gray-400
- 强调色: blue-500, green-500, red-500
- 边框色: gray-700, gray-600

## 注意事项

1. 视频渲染使用 Canvas 元素，需要在父组件中处理帧数据的绘制
2. 全屏视图使用 fixed 定位，z-index 为 50
3. 所有组件都支持响应式布局
4. 连接状态使用颜色编码（绿色=已连接，黄色=等待确认，红色=断开中）
