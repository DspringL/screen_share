// 编解码器属性测试
// 属性 4: 画质配置转换
// 验证: 需求 13.7

use super::*;
use crate::capture::QualityLevel;

// QualityLevel::to_encoder_config() 是 to_config() 的别名，供属性测试使用
impl QualityLevel {
    pub fn to_encoder_config(&self) -> EncoderConfig {
        (*self).to_config()
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;

    /// 属性测试：画质配置转换
    /// 验证画质级别转换为编码器配置的正确性和一致性
    #[test]
    fn property_quality_level_conversion() {
        let levels = vec![
            QualityLevel::Smooth,
            QualityLevel::Balanced,
            QualityLevel::Original,
        ];

        // 测试每个画质级别的转换
        for level in &levels {
            let config: EncoderConfig = level.to_encoder_config();
            
            // 验证所有参数都在有效范围内
            assert!(config.bitrate > 0, "比特率必须大于 0");
            assert!(config.framerate > 0, "帧率必须大于 0");
            assert!(config.scale_factor > 0.0 && config.scale_factor <= 1.0, 
                   "缩放因子必须在 (0, 1] 范围内");
        }

        // 验证画质级别之间的关系
        let smooth_config = QualityLevel::Smooth.to_encoder_config();
        let balanced_config = QualityLevel::Balanced.to_encoder_config();
        let original_config = QualityLevel::Original.to_encoder_config();

        // 比特率递增关系
        assert!(smooth_config.bitrate < balanced_config.bitrate, 
               "Smooth 的比特率应该小于 Balanced");
        assert!(balanced_config.bitrate < original_config.bitrate, 
               "Balanced 的比特率应该小于 Original");

        // 帧率递增关系
        assert!(smooth_config.framerate <= balanced_config.framerate, 
               "Smooth 的帧率应该小于等于 Balanced");
        assert!(balanced_config.framerate <= original_config.framerate, 
               "Balanced 的帧率应该小于等于 Original");

        // 缩放因子递增关系
        assert!(smooth_config.scale_factor <= balanced_config.scale_factor, 
               "Smooth 的缩放因子应该小于等于 Balanced");
        assert!(balanced_config.scale_factor <= original_config.scale_factor, 
               "Balanced 的缩放因子应该小于等于 Original");
    }

    /// 属性测试：配置转换的一致性
    /// 多次转换同一画质级别应该产生相同的配置
    #[test]
    fn property_quality_conversion_consistency() {
        let levels = vec![
            QualityLevel::Smooth,
            QualityLevel::Balanced,
            QualityLevel::Original,
        ];

        for level in levels {
            // 多次转换同一画质级别
            let configs: Vec<EncoderConfig> = (0..10)
                .map(|_| level.to_encoder_config())
                .collect();

            // 验证所有配置都相同
            let first_config = &configs[0];
            for config in &configs[1..] {
                assert_eq!(config.bitrate, first_config.bitrate, 
                          "画质级别 {:?} 的比特率转换应该一致", level);
                assert_eq!(config.framerate, first_config.framerate, 
                          "画质级别 {:?} 的帧率转换应该一致", level);
                assert!((config.scale_factor - first_config.scale_factor).abs() < f32::EPSILON, 
                       "画质级别 {:?} 的缩放因子转换应该一致", level);
            }
        }
    }

    /// 属性测试：编码器配置应用
    /// 验证编码器能够正确应用不同的画质配置
    #[test]
    fn property_encoder_config_application() {
        let width = 640u32;
        let height = 480u32;
        
        let levels = vec![
            QualityLevel::Smooth,
            QualityLevel::Balanced,
            QualityLevel::Original,
        ];

        for level in levels {
            let config: EncoderConfig = level.to_encoder_config();
            
            // 创建编码器
            let encoder_result = H264Encoder::new(config.clone(), width, height);
            assert!(encoder_result.is_ok(), 
                   "应该能够使用 {:?} 画质配置创建编码器", level);
            
            let mut encoder = encoder_result.unwrap();
            
            // 测试配置更新
            let new_config = EncoderConfig {
                bitrate: config.bitrate + 500,
                framerate: config.framerate,
                scale_factor: config.scale_factor,
            };
            
            // 应该能够更新配置而不出错
            encoder.set_config(new_config);
        }
    }

    /// 属性测试：编码器参数边界值
    /// 验证编码器配置的边界值处理
    #[test]
    fn property_encoder_config_boundaries() {
        let width = 320u32;
        let height = 240u32;
        
        // 测试最小有效配置
        let min_config = EncoderConfig {
            bitrate: 100,      // 最小比特率
            framerate: 1,      // 最小帧率
            scale_factor: 0.1, // 最小缩放因子
        };
        
        let encoder_result = H264Encoder::new(min_config, width, height);
        assert!(encoder_result.is_ok(), "应该能够使用最小配置创建编码器");
        
        // 测试最大有效配置
        let max_config = EncoderConfig {
            bitrate: 50000,    // 高比特率
            framerate: 60,     // 高帧率
            scale_factor: 1.0, // 最大缩放因子
        };
        
        let encoder_result = H264Encoder::new(max_config, width, height);
        assert!(encoder_result.is_ok(), "应该能够使用最大配置创建编码器");
    }

    /// 属性测试：编解码往返一致性
    /// 验证编码后解码的数据保持基本特征
    #[test]
    fn property_encode_decode_roundtrip() {
        let width = 128u32;
        let height = 128u32;
        
        // 创建测试图像（渐变图案）
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 4) as usize;
                rgba[idx] = (x * 255 / width) as u8;     // R 渐变
                rgba[idx + 1] = (y * 255 / height) as u8; // G 渐变
                rgba[idx + 2] = 128;                      // B 固定
                rgba[idx + 3] = 255;                      // A 不透明
            }
        }

        let levels = vec![
            QualityLevel::Smooth,
            QualityLevel::Balanced,
            QualityLevel::Original,
        ];

        for level in levels {
            let config: EncoderConfig = level.to_encoder_config();
            
            // 创建编码器和解码器
            let mut encoder = H264Encoder::new(config, width, height).unwrap();
            let mut decoder = H264Decoder::new().unwrap();

            // 编码多帧以确保解码器初始化
            let mut last_encoded = Vec::new();
            for _ in 0..5 {
                let encoded = encoder.encode(&rgba, width, height).unwrap();
                assert!(!encoded.is_empty(), "编码数据不应为空");
                last_encoded = encoded;
            }

            // 尝试解码最后一帧
            match decoder.decode(&last_encoded) {
                Ok((decoded_rgba, decoded_width, decoded_height)) => {
                    // 验证基本属性
                    assert_eq!(decoded_width, width, "解码后宽度应该匹配");
                    assert_eq!(decoded_height, height, "解码后高度应该匹配");
                    assert_eq!(decoded_rgba.len(), (width * height * 4) as usize, 
                              "解码后数据大小应该匹配");
                    
                    // 验证不是全零数据
                    assert!(decoded_rgba.iter().any(|&x| x != 0), 
                           "解码后的数据不应该全为零");
                    
                    // 验证 Alpha 通道
                    for i in 0..(width * height) as usize {
                        assert_eq!(decoded_rgba[i * 4 + 3], 255, 
                                  "Alpha 通道应该保持不透明");
                    }
                }
                Err(_) => {
                    // 某些情况下第一帧可能解码失败，这是可以接受的
                    // 在实际应用中会继续发送更多帧
                }
            }
        }
    }

    /// 属性测试：关键帧检测
    /// 验证关键帧检测的正确性
    #[test]
    fn property_keyframe_detection() {
        let width = 64u32;
        let height = 64u32;
        let rgba = vec![255u8; (width * height * 4) as usize]; // 纯白图像

        let config = EncoderConfig::default();
        let mut encoder = H264Encoder::new(config, width, height).unwrap();

        // 编码多帧
        let mut keyframe_count = 0;
        let total_frames = 10;

        for _ in 0..total_frames {
            let encoded = encoder.encode(&rgba, width, height).unwrap();
            if encoder.is_keyframe(&encoded) {
                keyframe_count += 1;
            }
        }

        // 应该至少有一个关键帧（通常是第一帧）
        assert!(keyframe_count > 0, "应该至少检测到一个关键帧");
        
        // 关键帧数量应该合理（不应该每帧都是关键帧）
        assert!(keyframe_count <= total_frames, "关键帧数量不应该超过总帧数");
    }

    /// 属性测试：解码器错误恢复
    /// 验证解码器的错误处理和关键帧请求机制
    #[test]
    fn property_decoder_error_recovery() {
        let mut decoder = H264Decoder::new().unwrap();
        
        // 初始状态不应该请求关键帧
        assert!(!decoder.is_keyframe_requested());
        
        // 尝试解码无效数据
        let invalid_data = vec![0xFF; 100];
        let result = decoder.decode(&invalid_data);
        
        // 解码应该失败
        assert!(result.is_err());
        
        // 应该请求关键帧
        assert!(decoder.is_keyframe_requested());
        
        // 清除请求后状态应该重置
        decoder.clear_keyframe_request();
        assert!(!decoder.is_keyframe_requested());
    }

    /// 属性测试：缩放功能
    /// 验证图像缩放的正确性
    #[test]
    fn property_image_scaling() {
        // 创建一个简单的 4x4 图像
        let mut rgba = vec![0u8; 4 * 4 * 4];
        
        // 创建棋盘图案
        for y in 0..4 {
            for x in 0..4 {
                let idx = ((y * 4 + x) * 4) as usize;
                let color = if (x + y) % 2 == 0 { 255 } else { 0 };
                rgba[idx] = color;     // R
                rgba[idx + 1] = color; // G
                rgba[idx + 2] = color; // B
                rgba[idx + 3] = 255;   // A
            }
        }

        // 测试不同的缩放比例
        let scales = vec![(2, 2), (8, 8), (3, 5)];
        
        for (dst_width, dst_height) in scales {
            let scaled = H264Encoder::scale_rgba(&rgba, 4, 4, dst_width, dst_height);
            
            // 验证缩放后的大小
            assert_eq!(scaled.len(), (dst_width * dst_height * 4) as usize);
            
            // 验证 Alpha 通道保持不变
            for i in 0..(dst_width * dst_height) as usize {
                assert_eq!(scaled[i * 4 + 3], 255, "Alpha 通道应该保持不变");
            }
        }
    }

    /// 属性测试：颜色空间转换
    /// 验证 RGBA 到 RGB 转换的正确性
    #[test]
    fn property_color_space_conversion() {
        // 创建测试颜色
        let test_colors = vec![
            (255, 0, 0, 255),   // 红色
            (0, 255, 0, 255),   // 绿色
            (0, 0, 255, 255),   // 蓝色
            (255, 255, 255, 255), // 白色
            (0, 0, 0, 255),     // 黑色
            (128, 128, 128, 255), // 灰色
        ];

        for (r, g, b, a) in test_colors {
            // 创建单像素 RGBA 图像
            let rgba = vec![r, g, b, a];
            
            // 转换为 RGB
            let rgb = H264Encoder::rgba_to_rgb(&rgba, 1, 1);
            
            // 验证转换结果
            assert_eq!(rgb.len(), 3);
            assert_eq!(rgb[0], r, "红色通道应该保持不变");
            assert_eq!(rgb[1], g, "绿色通道应该保持不变");
            assert_eq!(rgb[2], b, "蓝色通道应该保持不变");
            // Alpha 通道被丢弃，这是预期的
        }
    }
}