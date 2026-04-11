// H.264 编码器集成测试

use screenshare_lib::codec::{EncoderConfig, H264Encoder, VideoEncoder};

#[test]
fn test_h264_encoder_encode_frame() {
    // 创建一个 640x480 的测试帧（纯蓝色）
    let width = 640;
    let height = 480;
    let mut frame = vec![0u8; (width * height * 4) as usize];

    // 填充为蓝色 (RGBA: 0, 0, 255, 255)
    for i in 0..(width * height) as usize {
        frame[i * 4] = 0; // R
        frame[i * 4 + 1] = 0; // G
        frame[i * 4 + 2] = 255; // B
        frame[i * 4 + 3] = 255; // A
    }

    // 创建编码器
    let config = EncoderConfig {
        bitrate: 2500,
        framerate: 24,
        scale_factor: 0.75,
    };

    let mut encoder = H264Encoder::new(config, width, height).expect("Failed to create encoder");

    // 编码帧
    let encoded = encoder
        .encode(&frame, width, height)
        .expect("Failed to encode frame");

    // 验证编码后的数据不为空
    assert!(!encoded.is_empty(), "Encoded data should not be empty");

    // H.264 编码后的数据应该比原始数据小很多
    let original_size = frame.len();
    let encoded_size = encoded.len();
    println!(
        "Original size: {} bytes, Encoded size: {} bytes, Compression ratio: {:.2}x",
        original_size,
        encoded_size,
        original_size as f64 / encoded_size as f64
    );

    // 验证压缩率（编码后的数据应该小于原始数据）
    assert!(
        encoded_size < original_size,
        "Encoded data should be smaller than original"
    );
}

#[test]
fn test_h264_encoder_multiple_frames() {
    // 创建编码器
    let config = EncoderConfig::default();
    let width = 320;
    let height = 240;

    let mut encoder = H264Encoder::new(config, width, height).expect("Failed to create encoder");

    // 编码多帧
    for i in 0..10 {
        let mut frame = vec![0u8; (width * height * 4) as usize];

        // 每帧使用不同的颜色
        let color = (i * 25) as u8;
        for j in 0..(width * height) as usize {
            frame[j * 4] = color; // R
            frame[j * 4 + 1] = color; // G
            frame[j * 4 + 2] = color; // B
            frame[j * 4 + 3] = 255; // A
        }

        let encoded = encoder
            .encode(&frame, width, height)
            .expect("Failed to encode frame");

        assert!(!encoded.is_empty(), "Frame {} should be encoded", i);
    }
}

#[test]
fn test_h264_encoder_config_update() {
    let width = 640;
    let height = 480;

    // 创建编码器
    let config = EncoderConfig {
        bitrate: 1000,
        framerate: 15,
        scale_factor: 0.5,
    };

    let mut encoder = H264Encoder::new(config, width, height).expect("Failed to create encoder");

    // 创建测试帧
    let frame = vec![128u8; (width * height * 4) as usize];

    // 编码第一帧
    let encoded1 = encoder
        .encode(&frame, width, height)
        .expect("Failed to encode frame");
    assert!(!encoded1.is_empty());

    // 更新配置
    let new_config = EncoderConfig {
        bitrate: 5000,
        framerate: 30,
        scale_factor: 1.0,
    };

    encoder.set_config(new_config);

    // 编码第二帧
    let encoded2 = encoder
        .encode(&frame, width, height)
        .expect("Failed to encode frame after config update");
    assert!(!encoded2.is_empty());

    // 由于比特率和缩放因子不同，编码后的大小应该不同
    println!(
        "Before config update: {} bytes, After: {} bytes",
        encoded1.len(),
        encoded2.len()
    );
}

#[test]
fn test_h264_encoder_different_resolutions() {
    let config = EncoderConfig::default();

    // 测试不同的分辨率
    let resolutions = vec![(320, 240), (640, 480), (1280, 720), (1920, 1080)];

    for (width, height) in resolutions {
        let mut encoder =
            H264Encoder::new(config.clone(), width, height).expect("Failed to create encoder");

        let frame = vec![100u8; (width * height * 4) as usize];

        let encoded = encoder
            .encode(&frame, width, height)
            .expect(&format!("Failed to encode {}x{} frame", width, height));

        assert!(
            !encoded.is_empty(),
            "{}x{} frame should be encoded",
            width,
            height
        );

        println!("{}x{}: {} bytes encoded", width, height, encoded.len());
    }
}

#[test]
fn test_h264_encoder_invalid_frame_size() {
    let config = EncoderConfig::default();
    let width = 640;
    let height = 480;

    let mut encoder = H264Encoder::new(config, width, height).expect("Failed to create encoder");

    // 创建一个大小不正确的帧
    let invalid_frame = vec![0u8; 1000];

    // 应该返回错误
    let result = encoder.encode(&invalid_frame, width, height);
    assert!(result.is_err(), "Should fail with invalid frame size");
}
