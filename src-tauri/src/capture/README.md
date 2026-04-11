# 屏幕捕获模块

本模块实现了跨平台的屏幕捕获功能，支持 macOS、Windows 和 Linux 平台。

## 架构

模块采用 trait 抽象设计，定义了统一的 `ScreenCapturer` 接口，各平台提供具体实现：

- **macOS**: 使用 xcap 库封装 ScreenCaptureKit API
- **Windows**: 使用 xcap 库封装 Windows.Graphics.Capture API
- **Linux**: 使用 xcap 库支持 X11 和 Wayland

## 核心组件

### ScreenCapturer Trait

定义了屏幕捕获的核心接口：

```rust
pub trait ScreenCapturer: Send {
    fn capture_frame(&mut self) -> Result<RawFrame>;
    fn get_display_info(&self) -> DisplayInfo;
}
```

### RawFrame

表示捕获的原始帧数据：

```rust
pub struct RawFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,  // RGBA 格式
    pub timestamp: u64,
}
```

### DisplayInfo

描述显示器信息：

```rust
pub struct DisplayInfo {
    pub width: u32,
    pub height: u32,
    pub name: String,
}
```

### CaptureManager

管理屏幕捕获的高级接口：

```rust
pub struct CaptureManager {
    capturer: Box<dyn ScreenCapturer>,
    capture_rate: u32,
    quality_level: QualityLevel,
}
```

## 平台实现

### macOS (macos.rs)

**实现**: `MacOSCapturer`

**特性**:
- 使用 xcap 库封装 ScreenCaptureKit API
- 支持 Intel 和 Apple Silicon 架构
- 自动选择主显示器
- 支持多显示器选择

**使用示例**:
```rust
use screenshare_lib::capture::macos::MacOSCapturer;
use screenshare_lib::capture::ScreenCapturer;

// 创建捕获器（默认主显示器）
let mut capturer = MacOSCapturer::new()?;

// 或指定显示器索引
let mut capturer = MacOSCapturer::with_monitor(0)?;

// 捕获帧
let frame = capturer.capture_frame()?;
```

**权限要求**:
- macOS 需要授予屏幕录制权限
- 系统偏好设置 > 安全性与隐私 > 屏幕录制

### Windows (windows.rs)

**实现**: `WindowsCapturer`

**特性**:
- 使用 xcap 库封装 Windows.Graphics.Capture API
- 支持 Windows 10 及以上版本
- 自动选择主显示器
- 支持多显示器选择

**使用示例**:
```rust
use screenshare_lib::capture::windows::WindowsCapturer;
use screenshare_lib::capture::ScreenCapturer;

// 创建捕获器（默认主显示器）
let mut capturer = WindowsCapturer::new()?;

// 或指定显示器索引
let mut capturer = WindowsCapturer::with_monitor(0)?;

// 捕获帧
let frame = capturer.capture_frame()?;
```

**权限要求**:
- Windows 10 及以上版本
- 可能需要管理员权限（取决于系统配置）

### Linux (linux.rs)

**实现**: `LinuxScreenCapturer`

**特性**:
- 运行时检测 X11 或 Wayland 环境
- X11: 使用 XShm 扩展
- Wayland: 使用 PipeWire + xdg-desktop-portal
- 自动选择合适的后端

**使用示例**:
```rust
use screenshare_lib::capture::linux::LinuxScreenCapturer;
use screenshare_lib::capture::ScreenCapturer;

// 创建捕获器（自动检测显示服务器）
let mut capturer = LinuxScreenCapturer::new()?;

// 捕获帧
let frame = capturer.capture_frame()?;
```

**权限要求**:
- X11: 无需特殊权限
- Wayland: 需要通过 xdg-desktop-portal 授权

## 使用 CaptureManager

推荐使用 `CaptureManager` 来管理屏幕捕获：

```rust
use screenshare_lib::capture::{CaptureManager, QualityLevel};

// 创建管理器（自动选择平台实现）
let mut manager = CaptureManager::new()?;

// 设置捕获参数
manager.set_capture_rate(24);  // 24 FPS
manager.set_quality_level(QualityLevel::Balanced);

// 捕获帧
let frame = manager.get_next_frame()?;

// 验证帧数据
assert!(frame.is_valid());
```

## 性能考虑

### 帧率

- 最小支持帧率: 15 FPS（需求 11.2）
- 推荐帧率: 24-30 FPS
- 高性能模式: 30-60 FPS

### 内存使用

单帧内存占用（RGBA 格式）：
- 1920x1080: ~8 MB
- 2560x1440: ~14 MB
- 3840x2160 (4K): ~32 MB

### 优化建议

1. **降低分辨率**: 使用缩放因子减少数据量
2. **调整帧率**: 根据网络带宽调整捕获帧率
3. **及时编码**: 捕获后立即编码，避免积压原始帧

## 错误处理

常见错误及处理：

### 权限错误

```rust
match capturer.capture_frame() {
    Err(e) if e.to_string().contains("permission") => {
        eprintln!("屏幕录制权限未授予，请在系统设置中授权");
    }
    Err(e) => eprintln!("捕获失败: {}", e),
    Ok(frame) => { /* 处理帧 */ }
}
```

### 显示器不可用

```rust
match MacOSCapturer::new() {
    Err(e) if e.to_string().contains("No monitors") => {
        eprintln!("未检测到显示器");
    }
    Err(e) => eprintln!("初始化失败: {}", e),
    Ok(capturer) => { /* 使用捕获器 */ }
}
```

## 测试

运行单元测试：

```bash
cargo test --lib capture
```

运行演示程序：

```bash
cargo run --example capture_demo
```

## 依赖

- `xcap`: 跨平台屏幕捕获库
- `anyhow`: 错误处理
- `tracing`: 日志记录

## 相关需求

- 需求 8.1: macOS Intel 支持
- 需求 8.2: macOS Apple Silicon 支持
- 需求 8.3: Windows 支持
- 需求 8.4: Linux 支持
- 需求 11.1: 屏幕捕获启动
- 需求 11.2: 最小 15 FPS 帧率
- 需求 11.3: 帧编码
- 需求 11.4: 捕获停止

## 未来改进

- [ ] 支持窗口捕获（而非全屏）
- [ ] 支持多显示器同时捕获
- [ ] 支持鼠标光标捕获
- [ ] 支持音频捕获
- [ ] 硬件加速编码集成
