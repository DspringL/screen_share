// 屏幕捕获模块

use anyhow::{Context, Result};
use std::fmt;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(test)]
mod mod_test;

/// 原始帧数据
/// 
/// 表示从屏幕捕获的原始像素数据，使用 RGBA 格式存储。
/// 每个像素占用 4 个字节（红、绿、蓝、透明度）。
#[derive(Debug, Clone)]
pub struct RawFrame {
    /// 帧宽度（像素）
    pub width: u32,
    /// 帧高度（像素）
    pub height: u32,
    /// 像素数据，RGBA 格式，长度应为 width * height * 4
    pub data: Vec<u8>,
    /// 捕获时间戳（毫秒）
    pub timestamp: u64,
}

impl RawFrame {
    /// 创建新的原始帧
    pub fn new(width: u32, height: u32, data: Vec<u8>, timestamp: u64) -> Self {
        Self {
            width,
            height,
            data,
            timestamp,
        }
    }

    /// 获取帧的字节大小
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// 验证帧数据的完整性
    pub fn is_valid(&self) -> bool {
        self.data.len() == (self.width * self.height * 4) as usize
    }
}

/// 显示信息
/// 
/// 描述显示器或屏幕的基本信息。
#[derive(Debug, Clone)]
pub struct DisplayInfo {
    /// 显示器宽度（像素）
    pub width: u32,
    /// 显示器高度（像素）
    pub height: u32,
    /// 显示器名称或标识
    pub name: String,
}

impl DisplayInfo {
    /// 创建新的显示信息
    pub fn new(width: u32, height: u32, name: String) -> Self {
        Self {
            width,
            height,
            name,
        }
    }

    /// 获取显示器的分辨率字符串
    pub fn resolution(&self) -> String {
        format!("{}x{}", self.width, self.height)
    }
}

/// 画质级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityLevel {
    Smooth,
    Balanced,
    Original,
}

impl QualityLevel {
    /// 转换为编码器配置
    /// 
    /// 根据画质级别返回对应的编码器参数配置。
    /// 
    /// - **Smooth**: 低带宽优化，适合网络条件较差的场景
    ///   - 比特率: 1000 kbps
    ///   - 帧率: 15 fps
    ///   - 缩放因子: 0.5
    /// 
    /// - **Balanced**: 平衡模式，在画质和带宽之间取得平衡
    ///   - 比特率: 2500 kbps
    ///   - 帧率: 24 fps
    ///   - 缩放因子: 0.75
    /// 
    /// - **Original**: 原始质量，保持最高画质
    ///   - 比特率: 5000 kbps
    ///   - 帧率: 30 fps
    ///   - 缩放因子: 1.0
    pub fn to_config(&self) -> crate::codec::EncoderConfig {
        match self {
            QualityLevel::Smooth => crate::codec::EncoderConfig {
                bitrate: 1000,
                framerate: 15,
                scale_factor: 0.5,
            },
            QualityLevel::Balanced => crate::codec::EncoderConfig {
                bitrate: 2500,
                framerate: 24,
                scale_factor: 0.75,
            },
            QualityLevel::Original => crate::codec::EncoderConfig {
                bitrate: 5000,
                framerate: 30,
                scale_factor: 1.0,
            },
        }
    }
}

impl fmt::Display for QualityLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QualityLevel::Smooth => write!(f, "smooth"),
            QualityLevel::Balanced => write!(f, "balanced"),
            QualityLevel::Original => write!(f, "original"),
        }
    }
}

/// 屏幕捕获器 trait
/// 
/// 定义跨平台的屏幕捕获接口。各平台需要实现此 trait 以提供屏幕捕获功能。
/// 
/// # 实现要求
/// 
/// - 必须是线程安全的（Send）
/// - 捕获帧率应至少支持 15 FPS（需求 11.2）
/// - 捕获的帧数据必须是 RGBA 格式
/// - 应处理屏幕分辨率变化等异常情况
/// 
/// # 平台实现
/// 
/// - **macOS**: 使用 ScreenCaptureKit API（通过 xcap 库）
/// - **Windows**: 使用 Windows.Graphics.Capture API（通过 xcap 库）
/// - **Linux**: 使用 X11/Wayland（通过 xcap 库）
pub trait ScreenCapturer: Send {
    /// 捕获一帧屏幕画面
    /// 
    /// # 返回
    /// 
    /// - `Ok(RawFrame)`: 成功捕获的帧数据
    /// - `Err`: 捕获失败，可能的原因包括权限不足、显示器断开等
    /// 
    /// # 错误处理
    /// 
    /// 实现者应该处理以下错误情况：
    /// - 屏幕录制权限未授予
    /// - 显示器断开或不可用
    /// - 系统资源不足
    fn capture_frame(&mut self) -> Result<RawFrame>;

    /// 获取当前显示器信息
    /// 
    /// # 返回
    /// 
    /// 返回显示器的宽度、高度和名称信息。
    /// 此信息应该在捕获器初始化时确定，并在显示器配置变化时更新。
    fn get_display_info(&self) -> DisplayInfo;
}

/// 编码后的帧数据
#[derive(Debug, Clone)]
pub struct EncodedFrame {
    /// 编码后的数据
    pub data: Vec<u8>,
    /// 捕获时间戳（毫秒）
    pub timestamp: u64,
    /// 是否为关键帧
    pub is_keyframe: bool,
}

/// 捕获管理器
/// 
/// 负责管理屏幕捕获循环、视频编码和帧率控制。
/// 支持动态调整捕获帧率和画质级别。
pub struct CaptureManager {
    capturer: Box<dyn ScreenCapturer>,
    encoder: Option<Box<dyn crate::codec::VideoEncoder>>,
    capture_rate: u32,
    quality_level: QualityLevel,
    is_capturing: bool,
    shutdown_tx: Option<tokio::sync::broadcast::Sender<()>>,
    capture_task: Option<tokio::task::JoinHandle<()>>,
    frame_tx: Option<tokio::sync::mpsc::Sender<EncodedFrame>>,
    sequence_number: std::sync::Arc<std::sync::atomic::AtomicU64>,
    /// 模拟画面模式：true 时推送带实时时间的测试图像，false 时捕获真实屏幕
    pub mock_capture: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl CaptureManager {
    /// 创建新的捕获管理器
    pub fn new() -> Result<Self> {
        let capturer = create_platform_capturer()?;
        Ok(Self {
            capturer,
            encoder: None,
            capture_rate: 24,
            quality_level: QualityLevel::Balanced,
            is_capturing: false,
            shutdown_tx: None,
            capture_task: None,
            frame_tx: None,
            sequence_number: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            mock_capture: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        })
    }

    /// 初始化编码器
    /// 
    /// 根据当前的画质级别和显示器信息创建编码器。
    /// 必须在开始捕获前调用。
    fn initialize_encoder(&mut self) -> Result<()> {
        let display_info = self.capturer.get_display_info();
        let config = self.quality_level.to_config();
        
        tracing::info!(
            "Initializing encoder: {}x{} @ {}fps, {}kbps, scale: {}",
            display_info.width,
            display_info.height,
            config.framerate,
            config.bitrate,
            config.scale_factor
        );

        let encoder = crate::codec::H264Encoder::new(
            config,
            display_info.width,
            display_info.height,
        )?;

        self.encoder = Some(Box::new(encoder));
        Ok(())
    }

    /// 开始屏幕捕获
    /// 
    /// 启动异步捕获循环，按照设定的帧率捕获屏幕并编码。
    /// 捕获循环在后台运行，直到调用 `stop_capture` 或管理器被销毁。
    /// 
    /// # 参数
    /// 
    /// - `frame_tx`: 用于发送编码帧的通道
    /// 
    /// # 错误
    /// 
    /// - 如果捕获已经在运行
    /// - 如果编码器初始化失败
    pub async fn start_capture(
        &mut self,
        frame_tx: tokio::sync::mpsc::Sender<EncodedFrame>,
    ) -> Result<()> {
        if self.is_capturing {
            anyhow::bail!("Capture is already running");
        }

        tracing::info!("Starting screen capture at {} fps", self.capture_rate);

        // 初始化编码器
        self.initialize_encoder()?;

        // 创建关闭信号通道
        let (shutdown_tx, shutdown_rx) = tokio::sync::broadcast::channel(1);
        self.shutdown_tx = Some(shutdown_tx);
        self.frame_tx = Some(frame_tx.clone());

        // 启动捕获循环
        let capture_rate = self.capture_rate;
        let encoder = self.encoder.take().context("Encoder not initialized")?;
        let mut capturer = create_platform_capturer()?;
        let sequence_number = self.sequence_number.clone();
        let mock_capture = self.mock_capture.clone();

        let capture_task = tokio::spawn(async move {
            if let Err(e) = Self::capture_loop(
                capturer.as_mut(),
                encoder,
                capture_rate,
                frame_tx,
                shutdown_rx,
                sequence_number,
                mock_capture,
            )
            .await
            {
                tracing::error!("Capture loop error: {}", e);
            }
        });

        self.capture_task = Some(capture_task);
        self.is_capturing = true;

        tracing::info!("Screen capture started successfully");
        Ok(())
    }

    /// 停止屏幕捕获
    /// 
    /// 停止捕获循环并清理资源。
    /// 
    /// # 错误
    /// 
    /// - 如果捕获未在运行
    pub async fn stop_capture(&mut self) -> Result<()> {
        if !self.is_capturing {
            anyhow::bail!("Capture is not running");
        }

        tracing::info!("Stopping screen capture");

        // 发送关闭信号
        if let Some(shutdown_tx) = self.shutdown_tx.take() {
            let _ = shutdown_tx.send(());
        }

        // 等待捕获任务结束
        if let Some(task) = self.capture_task.take() {
            let _ = task.await;
        }

        self.is_capturing = false;
        self.encoder = None;
        self.frame_tx = None;

        tracing::info!("Screen capture stopped successfully");
        Ok(())
    }

    /// 捕获循环（在后台任务中运行）
    async fn capture_loop(
        capturer: &mut dyn ScreenCapturer,
        mut encoder: Box<dyn crate::codec::VideoEncoder>,
        capture_rate: u32,
        frame_tx: tokio::sync::mpsc::Sender<EncodedFrame>,
        mut shutdown_rx: tokio::sync::broadcast::Receiver<()>,
        sequence_number: std::sync::Arc<std::sync::atomic::AtomicU64>,
        mock_capture: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<()> {
        use tokio::time::{interval, Duration};

        let frame_interval = Duration::from_millis(1000 / capture_rate as u64);
        let mut ticker = interval(frame_interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        tracing::info!("Capture loop started with interval {:?}", frame_interval);

        // 每隔多少帧强制发送一次关键帧（约 5 秒）
        let keyframe_interval = capture_rate as u64 * 5;
        let mut frames_since_keyframe: u64 = 0;

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    // 根据模式选择：真实屏幕捕获 or 模拟画面
                    let raw_frame = if mock_capture.load(std::sync::atomic::Ordering::Relaxed) {
                        // 生成带实时时间的模拟画面（1280x720 深色背景）
                        Self::generate_mock_frame(1280, 720)
                    } else {
                        match capturer.capture_frame() {
                            Ok(frame) => frame,
                            Err(e) => {
                                tracing::warn!("Failed to capture frame: {}", e);
                                continue;
                            }
                        }
                    };

                    tracing::trace!(
                        "Captured raw frame: {}x{}, {} bytes",
                        raw_frame.width,
                        raw_frame.height,
                        raw_frame.data.len()
                    );

                    // 是否需要强制关键帧
                    let force_keyframe = frames_since_keyframe == 0 || frames_since_keyframe >= keyframe_interval;

                    // 编码帧
                    let encoded_data = match encoder.encode(
                        &raw_frame.data,
                        raw_frame.width,
                        raw_frame.height,
                    ) {
                        Ok(data) => data,
                        Err(e) => {
                            tracing::warn!("Failed to encode frame: {}", e);
                            continue;
                        }
                    };

                    let seq = sequence_number.fetch_add(1, std::sync::atomic::Ordering::SeqCst);

                    // 检测是否为关键帧
                    let mut is_keyframe = encoder.is_keyframe(&encoded_data);

                    // 如果需要强制关键帧但编码器没产生，重新编码
                    if force_keyframe && !is_keyframe {
                        tracing::debug!("Forcing keyframe at seq #{}", seq);
                        // 通过重置编码器配置触发关键帧
                        let config = encoder.get_config();
                        encoder.set_config(config);
                        if let Ok(retry_data) = encoder.encode(&raw_frame.data, raw_frame.width, raw_frame.height) {
                            let retry_is_keyframe = encoder.is_keyframe(&retry_data);
                            if retry_is_keyframe {
                                is_keyframe = true;
                                let encoded_frame = EncodedFrame {
                                    data: retry_data,
                                    timestamp: raw_frame.timestamp,
                                    is_keyframe: true,
                                };
                                frames_since_keyframe = 1;
                                tracing::debug!("Forced keyframe encoded at seq #{}", seq);
                                if frame_tx.send(encoded_frame).await.is_err() {
                                    tracing::warn!("Frame receiver dropped, stopping capture loop");
                                    break;
                                }
                                continue;
                            }
                        }
                    }

                    if is_keyframe {
                        frames_since_keyframe = 1;
                        tracing::debug!("Keyframe encoded at seq #{}", seq);
                    } else {
                        frames_since_keyframe += 1;
                    }

                    tracing::trace!(
                        "Encoded frame #{}: {} bytes (compression ratio: {:.2}x), keyframe={}",
                        seq,
                        encoded_data.len(),
                        raw_frame.data.len() as f32 / encoded_data.len() as f32,
                        is_keyframe
                    );

                    // 创建编码帧
                    let encoded_frame = EncodedFrame {
                        data: encoded_data,
                        timestamp: raw_frame.timestamp,
                        is_keyframe,
                    };

                    // 发送编码帧
                    if frame_tx.send(encoded_frame).await.is_err() {
                        tracing::warn!("Frame receiver dropped, stopping capture loop");
                        break;
                    }
                }
                _ = shutdown_rx.recv() => {
                    tracing::info!("Capture loop received shutdown signal");
                    break;
                }
            }
        }

        tracing::info!("Capture loop stopped");
        Ok(())
    }

    /// 捕获并编码下一帧
    /// 
    /// 捕获一帧屏幕画面并使用编码器进行编码。
    /// 此方法应该在捕获循环中被调用。
    /// 
    /// # 返回
    /// 
    /// 返回编码后的帧数据，如果捕获或编码失败则返回错误。
    /// 
    /// # 错误
    /// 
    /// - 如果捕获未在运行
    /// - 如果编码器未初始化
    /// - 如果屏幕捕获失败
    /// - 如果编码失败
    pub fn capture_and_encode(&mut self) -> Result<EncodedFrame> {
        if !self.is_capturing {
            anyhow::bail!("Capture is not running");
        }

        let encoder = self.encoder.as_mut()
            .context("Encoder not initialized")?;

        // 捕获原始帧
        let raw_frame = self.capturer.capture_frame()
            .context("Failed to capture frame")?;

        tracing::trace!(
            "Captured raw frame: {}x{}, {} bytes",
            raw_frame.width,
            raw_frame.height,
            raw_frame.data.len()
        );

        // 编码帧
        let encoded_data = encoder.encode(
            &raw_frame.data,
            raw_frame.width,
            raw_frame.height,
        ).context("Failed to encode frame")?;

        tracing::trace!(
            "Encoded frame: {} bytes (compression ratio: {:.2}x)",
            encoded_data.len(),
            raw_frame.data.len() as f32 / encoded_data.len() as f32
        );

        let is_keyframe = encoder.is_keyframe(&encoded_data);

        Ok(EncodedFrame {
            data: encoded_data,
            timestamp: raw_frame.timestamp,
            is_keyframe,
        })
    }

    /// 设置捕获帧率
    /// 
    /// 动态调整捕获帧率。如果捕获正在运行，新的帧率将在下一个捕获周期生效。
    /// 
    /// # 参数
    /// 
    /// - `fps`: 目标帧率（15-30 FPS）
    pub fn set_capture_rate(&mut self, fps: u32) {
        let fps = fps.clamp(15, 30);
        self.capture_rate = fps;
        tracing::info!("Capture rate set to {} fps", fps);
    }

    /// 设置画质级别
    /// 
    /// 动态调整画质级别。如果捕获正在运行，需要重新初始化编码器。
    /// 
    /// # 参数
    /// 
    /// - `level`: 画质级别（Smooth、Balanced、Original）
    pub fn set_quality_level(&mut self, level: QualityLevel) {
        if self.quality_level == level {
            return;
        }

        self.quality_level = level;
        tracing::info!("Quality level set to {}", level);

        // 如果捕获正在运行，更新编码器配置
        if self.is_capturing {
            if let Some(encoder) = self.encoder.as_mut() {
                let config = level.to_config();
                encoder.set_config(config);
                tracing::info!("Encoder config updated for new quality level");
            }
        }
    }

    /// 获取当前捕获帧率
    pub fn get_capture_rate(&self) -> u32 {
        self.capture_rate
    }

    /// 获取当前画质级别
    pub fn get_quality_level(&self) -> QualityLevel {
        self.quality_level
    }

    /// 检查捕获是否正在运行
    pub fn is_capturing(&self) -> bool {
        self.is_capturing
    }

    /// 获取显示器信息
    pub fn get_display_info(&self) -> DisplayInfo {
        self.capturer.get_display_info()
    }

    /// 计算帧间隔（毫秒）
    /// 
    /// 根据当前帧率计算每帧之间的时间间隔。
    pub fn frame_interval_ms(&self) -> u64 {
        1000 / self.capture_rate as u64
    }

    /// 生成模拟画面帧（深色背景 + 居中实时时间）
    fn generate_mock_frame(width: u32, height: u32) -> RawFrame {
        let mut rgba = vec![0u8; (width * height * 4) as usize];

        // 深色背景（深蓝灰色）
        for i in 0..(width * height) as usize {
            rgba[i * 4]     = 20;  // R
            rgba[i * 4 + 1] = 25;  // G
            rgba[i * 4 + 2] = 40;  // B
            rgba[i * 4 + 3] = 255; // A
        }

        // 获取当前时间字符串
        let now = chrono::Local::now();
        let time_str = now.format("%Y-%m-%d %H:%M:%S").to_string();
        let label = format!("🖥 模拟画面  {}", time_str);

        // 用简单像素字体绘制文字（5x7 点阵，4倍放大）
        Self::draw_text_centered(&mut rgba, width, height, &label, 4);

        // 绘制边框
        let border = 3u32;
        let color = [80u8, 120, 200, 255];
        for x in 0..width {
            for b in 0..border {
                let top = ((b * width + x) * 4) as usize;
                let bot = (((height - 1 - b) * width + x) * 4) as usize;
                rgba[top..top+4].copy_from_slice(&color);
                rgba[bot..bot+4].copy_from_slice(&color);
            }
        }
        for y in 0..height {
            for b in 0..border {
                let left  = ((y * width + b) * 4) as usize;
                let right = ((y * width + width - 1 - b) * 4) as usize;
                rgba[left..left+4].copy_from_slice(&color);
                rgba[right..right+4].copy_from_slice(&color);
            }
        }

        RawFrame {
            width,
            height,
            data: rgba,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        }
    }

    /// 在 RGBA 缓冲区中央绘制文字（使用内置 5x7 点阵字体，scale 为放大倍数）
    fn draw_text_centered(rgba: &mut [u8], width: u32, height: u32, text: &str, scale: u32) {
        let ascii: String = text.chars().map(|c| if c.is_ascii() { c } else { ' ' }).collect();
        let char_w = (6 * scale) as u32;
        let char_h = (8 * scale) as u32;
        let text_w = ascii.len() as u32 * char_w;
        let text_h = char_h;

        let start_x = if width > text_w { (width - text_w) / 2 } else { 0 };
        let start_y = if height > text_h { (height - text_h) / 2 } else { 0 };

        for (i, ch) in ascii.chars().enumerate() {
            let bitmap = Self::char_bitmap(ch);
            let cx = start_x + i as u32 * char_w;
            for row in 0..7u32 {
                for col in 0..5u32 {
                    if bitmap[row as usize] & (1 << (4 - col)) != 0 {
                        // 每个像素点放大为 scale×scale 的块
                        for dy in 0..scale {
                            for dx in 0..scale {
                                let px = cx + col * scale + dx;
                                let py = start_y + row * scale + dy;
                                if px < width && py < height {
                                    let idx = ((py * width + px) * 4) as usize;
                                    rgba[idx]     = 255;
                                    rgba[idx + 1] = 220;
                                    rgba[idx + 2] = 80;
                                    rgba[idx + 3] = 255;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// 返回字符的 5x7 点阵位图（每行 5 位）
    fn char_bitmap(c: char) -> [u8; 7] {
        match c {
            '0' => [0x0E,0x11,0x13,0x15,0x19,0x11,0x0E],
            '1' => [0x04,0x0C,0x04,0x04,0x04,0x04,0x0E],
            '2' => [0x0E,0x11,0x01,0x06,0x08,0x10,0x1F],
            '3' => [0x1F,0x02,0x04,0x02,0x01,0x11,0x0E],
            '4' => [0x02,0x06,0x0A,0x12,0x1F,0x02,0x02],
            '5' => [0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E],
            '6' => [0x06,0x08,0x10,0x1E,0x11,0x11,0x0E],
            '7' => [0x1F,0x01,0x02,0x04,0x08,0x08,0x08],
            '8' => [0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E],
            '9' => [0x0E,0x11,0x11,0x0F,0x01,0x02,0x0C],
            ':' => [0x00,0x04,0x00,0x00,0x04,0x00,0x00],
            '-' => [0x00,0x00,0x00,0x1F,0x00,0x00,0x00],
            ' ' => [0x00,0x00,0x00,0x00,0x00,0x00,0x00],
            'A' => [0x04,0x0A,0x11,0x11,0x1F,0x11,0x11],
            'B' => [0x1E,0x11,0x11,0x1E,0x11,0x11,0x1E],
            'C' => [0x0E,0x11,0x10,0x10,0x10,0x11,0x0E],
            'D' => [0x1E,0x09,0x09,0x09,0x09,0x09,0x1E],
            'E' => [0x1F,0x10,0x10,0x1E,0x10,0x10,0x1F],
            'F' => [0x1F,0x10,0x10,0x1E,0x10,0x10,0x10],
            'G' => [0x0E,0x11,0x10,0x17,0x11,0x11,0x0F],
            'H' => [0x11,0x11,0x11,0x1F,0x11,0x11,0x11],
            'I' => [0x0E,0x04,0x04,0x04,0x04,0x04,0x0E],
            'J' => [0x07,0x02,0x02,0x02,0x02,0x12,0x0C],
            'K' => [0x11,0x12,0x14,0x18,0x14,0x12,0x11],
            'L' => [0x10,0x10,0x10,0x10,0x10,0x10,0x1F],
            'M' => [0x11,0x1B,0x15,0x11,0x11,0x11,0x11],
            'N' => [0x11,0x19,0x15,0x13,0x11,0x11,0x11],
            'O' => [0x0E,0x11,0x11,0x11,0x11,0x11,0x0E],
            'P' => [0x1E,0x11,0x11,0x1E,0x10,0x10,0x10],
            'Q' => [0x0E,0x11,0x11,0x11,0x15,0x12,0x0D],
            'R' => [0x1E,0x11,0x11,0x1E,0x14,0x12,0x11],
            'S' => [0x0F,0x10,0x10,0x0E,0x01,0x01,0x1E],
            'T' => [0x1F,0x04,0x04,0x04,0x04,0x04,0x04],
            'U' => [0x11,0x11,0x11,0x11,0x11,0x11,0x0E],
            'V' => [0x11,0x11,0x11,0x11,0x11,0x0A,0x04],
            'W' => [0x11,0x11,0x11,0x15,0x15,0x1B,0x11],
            'X' => [0x11,0x11,0x0A,0x04,0x0A,0x11,0x11],
            'Y' => [0x11,0x11,0x0A,0x04,0x04,0x04,0x04],
            'Z' => [0x1F,0x01,0x02,0x04,0x08,0x10,0x1F],
            _   => [0x00,0x00,0x00,0x00,0x00,0x00,0x00],
        }
    }
}

/// 创建平台特定的捕获器
fn create_platform_capturer() -> Result<Box<dyn ScreenCapturer>> {
    #[cfg(target_os = "macos")]
    {
        Ok(Box::new(macos::MacOSCapturer::new()?))
    }

    #[cfg(target_os = "windows")]
    {
        Ok(Box::new(windows::WindowsCapturer::new()?))
    }

    #[cfg(target_os = "linux")]
    {
        Ok(Box::new(linux::LinuxScreenCapturer::new()?))
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        anyhow::bail!("Unsupported platform")
    }
}
