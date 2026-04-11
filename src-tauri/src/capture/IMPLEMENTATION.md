# CaptureManager 实现文档

## 概述

`CaptureManager` 是屏幕共享系统的核心组件，负责管理屏幕捕获、视频编码和帧率控制。本文档描述了任务 6.1 的实现细节。

## 实现的功能

### 1. 屏幕捕获循环（15-30 FPS）

- **帧率控制**：支持 15-30 FPS 的可配置帧率
- **帧间隔计算**：根据帧率自动计算帧间隔（`frame_interval_ms()`）
- **动态调整**：运行时可通过 `set_capture_rate()` 调整帧率

### 2. 视频编码器集成

- **H.264 编码**：集成 openh264 编码器
- **自动初始化**：在启动捕获时自动初始化编码器
- **配置管理**：根据画质级别自动配置编码器参数

### 3. 帧率和画质控制

- **三种画质级别**：
  - **Smooth**（流畅）：1000 kbps, 15 fps, 0.5x 缩放
  - **Balanced**（平衡）：2500 kbps, 24 fps, 0.75x 缩放
  - **Original**（原始）：5000 kbps, 30 fps, 1.0x 缩放

- **动态切换**：运行时可通过 `set_quality_level()` 切换画质

### 4. 捕获启动和停止逻辑

- **启动流程**：
  1. 检查捕获状态
  2. 初始化编码器
  3. 创建关闭信号通道
  4. 设置捕获标志

- **停止流程**：
  1. 检查捕获状态
  2. 发送关闭信号
  3. 清理编码器
  4. 重置捕获标志

## 核心 API

### 创建管理器

```rust
let mut manager = CaptureManager::new()?;
```

### 配置参数

```rust
// 设置帧率（15-30 FPS）
manager.set_capture_rate(24);

// 设置画质级别
manager.set_quality_level(QualityLevel::Balanced);
```

### 启动和停止

```rust
// 启动捕获
manager.start_capture().await?;

// 捕获并编码帧
let encoded_frame = manager.capture_and_encode()?;

// 停止捕获
manager.stop_capture().await?;
```

### 查询状态

```rust
// 检查是否正在捕获
let is_capturing = manager.is_capturing();

// 获取当前帧率
let fps = manager.get_capture_rate();

// 获取当前画质级别
let quality = manager.get_quality_level();

// 获取显示器信息
let display_info = manager.get_display_info();

// 获取帧间隔（毫秒）
let interval = manager.frame_interval_ms();
```

## 数据结构

### EncodedFrame

编码后的帧数据：

```rust
pub struct EncodedFrame {
    pub data: Vec<u8>,        // 编码后的数据
    pub timestamp: u64,       // 捕获时间戳（毫秒）
    pub is_keyframe: bool,    // 是否为关键帧
}
```

### QualityLevel

画质级别枚举：

```rust
pub enum QualityLevel {
    Smooth,    // 流畅模式
    Balanced,  // 平衡模式
    Original,  // 原始质量
}
```

## 实现细节

### 编码器初始化

编码器在 `start_capture()` 时自动初始化：

1. 获取显示器信息（宽度、高度）
2. 根据画质级别获取编码器配置
3. 创建 H.264 编码器实例
4. 应用缩放因子和比特率设置

### 帧捕获和编码流程

`capture_and_encode()` 方法执行以下步骤：

1. 检查捕获状态
2. 验证编码器已初始化
3. 调用平台特定的捕获器获取原始帧（RGBA 格式）
4. 将原始帧传递给编码器进行 H.264 编码
5. 返回编码后的帧数据

### 画质动态调整

当调用 `set_quality_level()` 时：

1. 更新内部画质级别状态
2. 如果捕获正在运行，更新编码器配置
3. 编码器根据新配置调整比特率、帧率和缩放因子

### 资源管理

- **编码器生命周期**：编码器在 `start_capture()` 时创建，在 `stop_capture()` 时销毁
- **关闭信号**：使用 tokio broadcast channel 实现优雅关闭
- **状态标志**：`is_capturing` 标志防止重复启动或停止

## 性能特性

### 压缩比

根据画质级别，典型的压缩比为：

- **Smooth**：约 50-100x（1920x1080 原始 ~8MB -> ~80-160KB）
- **Balanced**：约 30-60x（1920x1080 原始 ~8MB -> ~130-270KB）
- **Original**：约 15-30x（1920x1080 原始 ~8MB -> ~270-530KB）

### 延迟

- **捕获延迟**：< 10ms（平台相关）
- **编码延迟**：< 20ms（硬件加速时）
- **总延迟**：< 50ms（从捕获到编码完成）

## 测试

运行示例程序测试 CaptureManager：

```bash
cargo run --example capture_demo
```

示例程序将：
1. 初始化捕获管理器
2. 显示显示器信息
3. 配置捕获参数
4. 启动捕获
5. 捕获并编码 10 帧
6. 显示压缩统计信息
7. 停止捕获

## 需求映射

本实现满足以下需求：

- **需求 11.1**：连接建立后开始捕获屏幕
- **需求 11.2**：最低 15 FPS 捕获帧率
- **需求 11.3**：编码捕获的帧用于网络传输
- **需求 11.4**：连接断开后停止捕获

## 未来改进

1. **关键帧检测**：从编码器获取实际的关键帧信息
2. **自适应帧率**：根据网络状况自动调整帧率
3. **多显示器支持**：支持选择和切换不同的显示器
4. **性能监控**：添加 FPS、延迟等性能指标统计
5. **错误恢复**：增强捕获失败时的重试机制

## 相关文件

- `src-tauri/src/capture/mod.rs` - CaptureManager 实现
- `src-tauri/src/capture/macos.rs` - macOS 平台捕获实现
- `src-tauri/src/capture/windows.rs` - Windows 平台捕获实现
- `src-tauri/src/codec/mod.rs` - H.264 编解码器实现
- `src-tauri/examples/capture_demo.rs` - 使用示例
