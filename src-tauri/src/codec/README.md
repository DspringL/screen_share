# 视频编解码模块

## 概述

本模块实现了屏幕共享系统的视频编解码功能，使用 H.264 编码标准进行视频压缩。

## 功能特性

### H.264 编码器 (`H264Encoder`)

- **高效压缩**：使用 openh264 库实现 H.264 编码，压缩率可达 2000+ 倍
- **画质配置**：支持比特率、帧率和缩放因子的灵活配置
- **自动缩放**：根据配置的缩放因子自动调整输出分辨率
- **格式转换**：自动将 RGBA 格式转换为 H.264 所需的 YUV420 格式
- **动态配置**：支持运行时更新编码器配置

### H.264 解码器 (`H264Decoder`)

- **高效解码**：使用 openh264 库实现 H.264 解码
- **格式转换**：自动将 YUV420 格式转换为 RGBA 格式
- **错误恢复**：解码失败时自动请求关键帧
- **关键帧管理**：跟踪关键帧请求状态，支持解码器恢复

### 编码器配置 (`EncoderConfig`)

```rust
pub struct EncoderConfig {
    pub bitrate: u32,      // 比特率 (kbps)
    pub framerate: u32,    // 帧率 (fps)
    pub scale_factor: f32, // 缩放因子 (0.0-1.0)
}
```

**默认配置**：
- 比特率：2500 kbps
- 帧率：24 fps
- 缩放因子：0.75

**画质级别对应配置**（参考设计文档）：
- **Smooth（流畅）**：1000 kbps, 15 fps, 0.5x 缩放
- **Balanced（平衡）**：2500 kbps, 24 fps, 0.75x 缩放
- **Original（原始）**：5000 kbps, 30 fps, 1.0x 缩放

## 使用示例

### 创建编码器

```rust
use screenshare_lib::codec::{EncoderConfig, H264Encoder, VideoEncoder};

// 使用默认配置
let config = EncoderConfig::default();

// 或自定义配置
let config = EncoderConfig {
    bitrate: 5000,
    framerate: 30,
    scale_factor: 1.0,
};

// 创建编码器（640x480 分辨率）
let mut encoder = H264Encoder::new(config, 640, 480)?;
```

### 编码视频帧

```rust
// 准备 RGBA 格式的帧数据
let width = 640;
let height = 480;
let frame: Vec<u8> = vec![0u8; (width * height * 4) as usize];

// 编码
let encoded_data = encoder.encode(&frame, width, height)?;

// encoded_data 现在包含 H.264 编码后的数据
println!("Encoded {} bytes", encoded_data.len());
```

### 更新编码器配置

```rust
// 切换到更高画质
let new_config = EncoderConfig {
    bitrate: 5000,
    framerate: 30,
    scale_factor: 1.0,
};

encoder.set_config(new_config);

// 后续编码将使用新配置
let encoded_data = encoder.encode(&frame, width, height)?;
```

### 创建解码器

```rust
use screenshare_lib::codec::{H264Decoder, VideoDecoder};

// 创建解码器
let mut decoder = H264Decoder::new()?;
```

### 解码视频帧

```rust
// 解码 H.264 编码数据
match decoder.decode(&encoded_data) {
    Ok((rgba_data, width, height)) => {
        println!("Decoded frame: {}x{}", width, height);
        // rgba_data 包含 RGBA 格式的图像数据
    }
    Err(e) => {
        eprintln!("Decode error: {}", e);
        
        // 检查是否需要请求关键帧
        if decoder.is_keyframe_requested() {
            // 通知发送端发送关键帧
            // send_keyframe_request();
            decoder.clear_keyframe_request();
        }
    }
}
```

### 编码-解码往返示例

```rust
// 创建编码器和解码器
let config = EncoderConfig::default();
let mut encoder = H264Encoder::new(config, 640, 480)?;
let mut decoder = H264Decoder::new()?;

// 准备测试帧
let width = 640;
let height = 480;
let frame: Vec<u8> = vec![255u8; (width * height * 4) as usize];

// 编码
let encoded = encoder.encode(&frame, width, height)?;

// 解码
let (decoded_rgba, decoded_width, decoded_height) = decoder.decode(&encoded)?;

assert_eq!(decoded_width, width);
assert_eq!(decoded_height, height);
```

## 实现细节

### 颜色空间转换

**编码器**内部执行以下转换流程：

1. **RGBA → RGB**：移除 alpha 通道
2. **RGB → YUV420**：使用 openh264 的 `YUVBuffer` 进行转换
3. **YUV420 → H.264**：使用 openh264 编码器压缩

**解码器**内部执行以下转换流程：

1. **H.264 → YUV420**：使用 openh264 解码器解压
2. **YUV420 → RGBA**：使用标准 YUV 到 RGB 转换公式，添加 alpha 通道

YUV 到 RGB 转换公式：
```
R = Y + 1.370705 * (V - 128)
G = Y - 0.337633 * (U - 128) - 0.698001 * (V - 128)
B = Y + 1.732446 * (U - 128)
```

### 图像缩放

当输入分辨率与编码器配置的分辨率不匹配时，会自动进行缩放：

- 使用最近邻插值算法
- 确保输出分辨率为偶数（H.264 要求）
- 缩放因子应用于初始分辨率

### 性能特性

根据集成测试结果：

| 分辨率 | 原始大小 | 编码后大小 | 压缩率 |
|--------|----------|------------|--------|
| 320x240 | ~300 KB | ~191 bytes | ~1500x |
| 640x480 | ~1.2 MB | ~603 bytes | ~2000x |
| 1280x720 | ~3.5 MB | ~1.6 KB | ~2200x |
| 1920x1080 | ~7.9 MB | ~3.5 KB | ~2300x |

**注意**：实际压缩率取决于图像内容的复杂度。

## 测试

### 单元测试

```bash
cargo test --lib codec::tests
```

测试覆盖：
- 默认配置验证
- RGBA 到 RGB 转换
- 图像缩放
- 编码器创建
- 解码器创建
- 空数据解码错误处理
- 关键帧请求机制
- 编码-解码往返测试

### 集成测试

```bash
cargo test --test codec_integration_test
```

测试覆盖：
- 单帧编码
- 多帧连续编码
- 配置动态更新
- 不同分辨率支持
- 错误处理（无效帧大小）

## 依赖项

- `openh264` (v0.5.0)：H.264 编解码库
- `anyhow`：错误处理
- `tracing`：日志记录

## 未来改进

- [ ] 支持硬件加速编解码
- [ ] 添加更多颜色空间转换选项
- [ ] 优化缩放算法（双线性插值）
- [ ] 支持可变比特率（VBR）编码
- [ ] 添加关键帧间隔配置
- [ ] 优化 YUV 到 RGBA 转换性能
- [ ] 支持其他编解码器（VP8、VP9、AV1）

## 相关文档

- [设计文档](../../../.kiro/specs/screen-sharing-system/design.md) - 编解码层架构设计
- [需求文档](../../../.kiro/specs/screen-sharing-system/requirements.md) - 需求 11.3, 12.1, 12.2, 13.7
- [任务列表](../../../.kiro/specs/screen-sharing-system/tasks.md) - 任务 4.1, 4.2
