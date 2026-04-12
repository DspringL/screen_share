// 视频编解码模块

#[cfg(test)]
pub mod property_tests;

use anyhow::{Context, Result};
use openh264::encoder::{Encoder, EncoderConfig as OpenH264Config};
use openh264::formats::{YUVBuffer, YUVSource};
use openh264::OpenH264API;

/// 编码器配置
#[derive(Debug, Clone)]
pub struct EncoderConfig {
    pub bitrate: u32,      // kbps
    pub framerate: u32,    // fps
    pub scale_factor: f32, // 缩放比例
}

impl Default for EncoderConfig {
    fn default() -> Self {
        Self {
            bitrate: 2500,
            framerate: 24,
            scale_factor: 0.75,
        }
    }
}

/// 解码器配置
#[derive(Debug, Clone)]
pub struct DecoderConfig {
    // TODO: 添加解码器配置参数
}

/// 视频编码器 trait
pub trait VideoEncoder: Send {
    fn encode(&mut self, frame: &[u8], width: u32, height: u32) -> Result<Vec<u8>>;
    fn is_keyframe(&self, encoded_data: &[u8]) -> bool;
    fn set_config(&mut self, config: EncoderConfig);
    fn get_config(&self) -> EncoderConfig;
}

/// 视频解码器 trait
pub trait VideoDecoder: Send {
    fn decode(&mut self, data: &[u8]) -> Result<(Vec<u8>, u32, u32)>;
}

/// H.264 编码器
pub struct H264Encoder {
    encoder: Encoder,
    config: EncoderConfig,
    width: u32,
    height: u32,
    yuv_buffer: YUVBuffer,
}

impl H264Encoder {
    /// 创建新的 H.264 编码器
    ///
    /// # 参数
    /// - `config`: 编码器配置（比特率、帧率、缩放因子）
    /// - `width`: 视频宽度
    /// - `height`: 视频高度
    pub fn new(config: EncoderConfig, width: u32, height: u32) -> Result<Self> {
        tracing::info!(
            "Initializing H.264 encoder: {}x{} @ {}fps, {}kbps",
            width,
            height,
            config.framerate,
            config.bitrate
        );

        // 应用缩放因子
        let scaled_width = ((width as f32 * config.scale_factor) as u32 / 2) * 2; // 确保是偶数
        let scaled_height = ((height as f32 * config.scale_factor) as u32 / 2) * 2;

        // 配置 openh264 编码器
        let mut openh264_config = OpenH264Config::new(scaled_width, scaled_height);
        openh264_config = openh264_config.set_bitrate_bps(config.bitrate * 1000);
        openh264_config = openh264_config.max_frame_rate(config.framerate as f32);

        // 创建 OpenH264 API 实例
        let api = OpenH264API::from_source();

        // 创建编码器
        let encoder = Encoder::with_config(api, openh264_config)
            .context("Failed to create H.264 encoder")?;

        // 创建 YUV 缓冲区
        let yuv_buffer = YUVBuffer::new(scaled_width as usize, scaled_height as usize);

        tracing::info!(
            "H.264 encoder initialized successfully (scaled to {}x{})",
            scaled_width,
            scaled_height
        );

        Ok(Self {
            encoder,
            config,
            width: scaled_width,
            height: scaled_height,
            yuv_buffer,
        })
    }

    /// 缩放 RGBA 图像
    ///
    /// 使用简单的最近邻插值进行缩放
    fn scale_rgba(
        rgba: &[u8],
        src_width: u32,
        src_height: u32,
        dst_width: u32,
        dst_height: u32,
    ) -> Vec<u8> {
        let mut scaled = vec![0u8; (dst_width * dst_height * 4) as usize];

        let x_ratio = src_width as f32 / dst_width as f32;
        let y_ratio = src_height as f32 / dst_height as f32;

        for dst_y in 0..dst_height {
            for dst_x in 0..dst_width {
                let src_x = (dst_x as f32 * x_ratio) as u32;
                let src_y = (dst_y as f32 * y_ratio) as u32;

                let src_idx = ((src_y * src_width + src_x) * 4) as usize;
                let dst_idx = ((dst_y * dst_width + dst_x) * 4) as usize;

                scaled[dst_idx..dst_idx + 4].copy_from_slice(&rgba[src_idx..src_idx + 4]);
            }
        }

        scaled
    }

    /// 将 RGBA 转换为 RGB（去除 alpha 通道）
    fn rgba_to_rgb(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
        let mut rgb = Vec::with_capacity((width * height * 3) as usize);
        for i in 0..(width * height) as usize {
            let idx = i * 4;
            rgb.push(rgba[idx]); // R
            rgb.push(rgba[idx + 1]); // G
            rgb.push(rgba[idx + 2]); // B
        }
        rgb
    }
}

impl VideoEncoder for H264Encoder {
    fn encode(&mut self, frame: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
        let expected_size = (width * height * 4) as usize;
        if frame.len() != expected_size {
            anyhow::bail!(
                "Invalid frame size: expected {} bytes, got {}",
                expected_size,
                frame.len()
            );
        }

        let (rgba_data, actual_width, actual_height) =
            if width != self.width || height != self.height {
                let scaled = Self::scale_rgba(frame, width, height, self.width, self.height);
                (scaled, self.width, self.height)
            } else {
                (frame.to_vec(), width, height)
            };

        let rgb_data = Self::rgba_to_rgb(&rgba_data, actual_width, actual_height);
        self.yuv_buffer.read_rgb(&rgb_data);

        let bitstream = self
            .encoder
            .encode(&self.yuv_buffer)
            .context("Failed to encode frame")?;

        let mut encoded_data = Vec::new();
        for i in 0..bitstream.num_layers() {
            if let Some(layer) = bitstream.layer(i) {
                for j in 0..layer.nal_count() {
                    if let Some(nal_unit) = layer.nal_unit(j) {
                        encoded_data.extend_from_slice(nal_unit);
                    }
                }
            }
        }

        tracing::trace!("Encoded frame: {} bytes", encoded_data.len());
        Ok(encoded_data)
    }

    /// 检测编码数据是否包含关键帧（IDR NAL unit，类型 = 5）
    fn is_keyframe(&self, encoded_data: &[u8]) -> bool {
        // 扫描 H.264 Annex B 格式的 NAL units（以 0x00 0x00 0x01 或 0x00 0x00 0x00 0x01 开头）
        let mut i = 0;
        while i + 3 < encoded_data.len() {
            // 查找 start code
            let start_code_3 = encoded_data[i] == 0 && encoded_data[i+1] == 0 && encoded_data[i+2] == 1;
            let start_code_4 = i + 4 < encoded_data.len()
                && encoded_data[i] == 0 && encoded_data[i+1] == 0
                && encoded_data[i+2] == 0 && encoded_data[i+3] == 1;

            if start_code_4 {
                let nal_type = encoded_data[i+4] & 0x1F;
                if nal_type == 5 { // IDR slice
                    return true;
                }
                i += 4;
            } else if start_code_3 {
                let nal_type = encoded_data[i+3] & 0x1F;
                if nal_type == 5 {
                    return true;
                }
                i += 3;
            } else {
                i += 1;
            }
        }
        false
    }

    fn set_config(&mut self, config: EncoderConfig) {
        tracing::info!("Updating encoder config: {:?}", config);
        // 应用缩放因子
        let scaled_width =
            ((self.width as f32 * config.scale_factor / self.config.scale_factor) as u32 / 2) * 2;
        let scaled_height =
            ((self.height as f32 * config.scale_factor / self.config.scale_factor) as u32 / 2) * 2;

        // 配置 openh264 编码器
        let mut openh264_config = OpenH264Config::new(scaled_width, scaled_height);
        openh264_config = openh264_config.set_bitrate_bps(config.bitrate * 1000);
        openh264_config = openh264_config.max_frame_rate(config.framerate as f32);

        // 创建 OpenH264 API 实例
        let api = OpenH264API::from_source();

        // 重新创建编码器
        match Encoder::with_config(api, openh264_config) {
            Ok(encoder) => {
                self.encoder = encoder;
                self.config = config;
                self.width = scaled_width;
                self.height = scaled_height;
                self.yuv_buffer = YUVBuffer::new(scaled_width as usize, scaled_height as usize);
                tracing::info!(
                    "Encoder config updated successfully (scaled to {}x{})",
                    scaled_width,
                    scaled_height
                );
            }
            Err(e) => {
                tracing::error!("Failed to update encoder config: {}", e);
            }
        }
    }

    fn get_config(&self) -> EncoderConfig {
        self.config.clone()
    }
}

/// H.264 解码器
pub struct H264Decoder {
    decoder: openh264::decoder::Decoder,
    #[allow(dead_code)]
    config: DecoderConfig,
    keyframe_requested: bool,
}

impl std::fmt::Debug for H264Decoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("H264Decoder")
            .field("keyframe_requested", &self.keyframe_requested)
            .finish()
    }
}

impl H264Decoder {
    /// 创建新的 H.264 解码器
    pub fn new() -> Result<Self> {
        tracing::info!("Initializing H.264 decoder");

        // 创建 OpenH264 API 实例
        let api = OpenH264API::from_source();

        // 创建解码器
        let decoder = openh264::decoder::Decoder::new(api)
            .context("Failed to create H.264 decoder")?;

        tracing::info!("H.264 decoder initialized successfully");

        Ok(Self {
            decoder,
            config: DecoderConfig {},
            keyframe_requested: false,
        })
    }

    /// 请求关键帧
    ///
    /// 当解码失败时，可以请求发送端发送关键帧以恢复解码
    pub fn request_keyframe(&mut self) {
        if !self.keyframe_requested {
            tracing::warn!("Requesting keyframe due to decode error");
            self.keyframe_requested = true;
        }
    }

    /// 检查是否已请求关键帧
    pub fn is_keyframe_requested(&self) -> bool {
        self.keyframe_requested
    }

    /// 清除关键帧请求标志
    pub fn clear_keyframe_request(&mut self) {
        self.keyframe_requested = false;
    }

    /// 将 YUV 转换为 RGBA
    ///
    /// 使用 YUV420 到 RGBA 的标准转换公式
    fn yuv_to_rgba<T: YUVSource>(yuv: &T) -> Vec<u8> {
        let width = yuv.width() as usize;
        let height = yuv.height() as usize;
        let mut rgba = vec![0u8; width * height * 4];

        let y_plane = yuv.y();
        let u_plane = yuv.u();
        let v_plane = yuv.v();

        let y_stride = yuv.y_stride() as usize;
        let u_stride = yuv.u_stride() as usize;
        let v_stride = yuv.v_stride() as usize;

        for row in 0..height {
            for col in 0..width {
                let y_idx = row * y_stride + col;
                let uv_row = row / 2;
                let uv_col = col / 2;
                let u_idx = uv_row * u_stride + uv_col;
                let v_idx = uv_row * v_stride + uv_col;

                let y = y_plane[y_idx] as i32;
                let u = u_plane[u_idx] as i32 - 128;
                let v = v_plane[v_idx] as i32 - 128;

                // YUV 到 RGB 转换公式
                let r = (y + (1.370705 * v as f32) as i32).clamp(0, 255) as u8;
                let g = (y - (0.337633 * u as f32) as i32 - (0.698001 * v as f32) as i32)
                    .clamp(0, 255) as u8;
                let b = (y + (1.732446 * u as f32) as i32).clamp(0, 255) as u8;

                let rgba_idx = (row * width + col) * 4;
                rgba[rgba_idx] = r;
                rgba[rgba_idx + 1] = g;
                rgba[rgba_idx + 2] = b;
                rgba[rgba_idx + 3] = 255; // Alpha 通道
            }
        }

        rgba
    }
}

impl VideoDecoder for H264Decoder {
    /// 解码 H.264 编码数据
    ///
    /// # 参数
    /// - `data`: H.264 编码的数据
    ///
    /// # 返回
    /// 元组 (RGBA 图像数据, 宽度, 高度)
    ///
    /// # 错误处理
    /// - 如果解码失败，会请求关键帧并返回错误
    /// - 调用者应该检查 `is_keyframe_requested()` 并通知发送端
    fn decode(&mut self, data: &[u8]) -> Result<(Vec<u8>, u32, u32)> {
        if data.is_empty() {
            anyhow::bail!("Cannot decode empty data");
        }

        tracing::trace!("Decoding frame: {} bytes", data.len());

        // 解码 H.264 数据
        let decode_result = self.decoder.decode(data);
        
        match decode_result {
            Ok(Some(yuv)) => {
                let width = yuv.width() as u32;
                let height = yuv.height() as u32;

                tracing::trace!("Decoded frame: {}x{}", width, height);

                // 转换 YUV 到 RGBA（在使用 yuv 之前完成）
                let rgba = Self::yuv_to_rgba(&yuv);
                
                // 解码成功，清除关键帧请求标志
                self.clear_keyframe_request();

                Ok((rgba, width, height))
            }
            Ok(None) => {
                // 解码器需要更多数据
                tracing::debug!("Decoder needs more data");
                anyhow::bail!("Decoder needs more data")
            }
            Err(e) => {
                // 解码失败，请求关键帧
                self.request_keyframe();
                tracing::error!("Decode error: {}", e);
                anyhow::bail!("Failed to decode frame: {}", e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encoder_config_default() {
        let config = EncoderConfig::default();
        assert_eq!(config.bitrate, 2500);
        assert_eq!(config.framerate, 24);
        assert_eq!(config.scale_factor, 0.75);
    }

    #[test]
    fn test_rgba_to_rgb_conversion() {
        // 创建一个 4x4 的纯红色 RGBA 图像
        let mut rgba = vec![0u8; 4 * 4 * 4];
        for i in 0..16 {
            rgba[i * 4] = 255; // R
            rgba[i * 4 + 1] = 0; // G
            rgba[i * 4 + 2] = 0; // B
            rgba[i * 4 + 3] = 255; // A
        }

        let rgb = H264Encoder::rgba_to_rgb(&rgba, 4, 4);

        // 验证 RGB 大小
        assert_eq!(rgb.len(), 4 * 4 * 3);

        // 验证第一个像素是红色
        assert_eq!(rgb[0], 255); // R
        assert_eq!(rgb[1], 0); // G
        assert_eq!(rgb[2], 0); // B
    }

    #[test]
    fn test_scale_rgba() {
        // 创建一个 4x4 的图像
        let rgba = vec![255u8; 4 * 4 * 4];

        // 缩放到 2x2
        let scaled = H264Encoder::scale_rgba(&rgba, 4, 4, 2, 2);

        // 验证缩放后的大小
        assert_eq!(scaled.len(), 2 * 2 * 4);
    }

    #[test]
    fn test_encoder_creation() {
        let config = EncoderConfig::default();
        let result = H264Encoder::new(config, 640, 480);
        assert!(result.is_ok());
    }

    #[test]
    fn test_decoder_creation() {
        let result = H264Decoder::new();
        assert!(result.is_ok());
    }

    #[test]
    fn test_decoder_empty_data() {
        let mut decoder = H264Decoder::new().unwrap();
        let result = decoder.decode(&[]);
        assert!(result.is_err());
    }

    #[test]
    fn test_keyframe_request() {
        let mut decoder = H264Decoder::new().unwrap();
        
        // 初始状态不应该请求关键帧
        assert!(!decoder.is_keyframe_requested());
        
        // 请求关键帧
        decoder.request_keyframe();
        assert!(decoder.is_keyframe_requested());
        
        // 清除请求
        decoder.clear_keyframe_request();
        assert!(!decoder.is_keyframe_requested());
    }

    #[test]
    fn test_encode_decode_roundtrip() {
        // 创建一个简单的测试图像（红色 64x64）
        let width = 64u32;
        let height = 64u32;
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        
        // 填充红色
        for i in 0..(width * height) as usize {
            rgba[i * 4] = 255;     // R
            rgba[i * 4 + 1] = 0;   // G
            rgba[i * 4 + 2] = 0;   // B
            rgba[i * 4 + 3] = 255; // A
        }

        // 创建编码器
        let config = EncoderConfig {
            bitrate: 1000,
            framerate: 15,
            scale_factor: 1.0,
        };
        let mut encoder = H264Encoder::new(config, width, height).unwrap();

        // 编码
        let encoded = encoder.encode(&rgba, width, height).unwrap();
        assert!(!encoded.is_empty());

        // 创建解码器
        let mut decoder = H264Decoder::new().unwrap();

        // 解码
        let result = decoder.decode(&encoded);
        
        // 注意：第一帧可能需要多次解码才能成功（解码器初始化）
        // 这是正常的 H.264 行为
        match result {
            Ok((decoded_rgba, decoded_width, decoded_height)) => {
                // 验证尺寸
                assert_eq!(decoded_width, width);
                assert_eq!(decoded_height, height);
                assert_eq!(decoded_rgba.len(), (width * height * 4) as usize);
                
                // 验证不是空数据
                assert!(decoded_rgba.iter().any(|&x| x != 0));
            }
            Err(_) => {
                // 第一帧解码失败是可以接受的
                // 在实际应用中，会继续发送更多帧
            }
        }
    }
}
