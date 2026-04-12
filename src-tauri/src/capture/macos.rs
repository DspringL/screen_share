// macOS 平台屏幕捕获实现
//
// 使用 xcap 库封装 ScreenCaptureKit API
// 支持 Intel 和 Apple Silicon 架构

use super::{DisplayInfo, RawFrame, ScreenCapturer};
use anyhow::{Context, Result};
use xcap::Monitor;

/// macOS 屏幕捕获器
///
/// 使用 xcap 库封装 macOS ScreenCaptureKit API，支持高性能屏幕捕获。
/// 兼容 Intel 和 Apple Silicon 架构。
pub struct MacOSCapturer {
    monitor: Monitor,
    display_info: DisplayInfo,
}

impl MacOSCapturer {
    /// 创建新的 macOS 屏幕捕获器
    ///
    /// 默认捕获主显示器。如果系统有多个显示器，选择第一个可用的显示器。
    ///
    /// # 错误
    ///
    /// - 如果没有可用的显示器
    /// - 如果屏幕录制权限未授予
    pub fn new() -> Result<Self> {
        tracing::info!("Initializing macOS screen capturer");

        // 获取所有显示器
        let monitors = Monitor::all().context("Failed to get monitors")?;

        // 选择主显示器（第一个）
        let monitor = monitors
            .into_iter()
            .next()
            .context("No monitors available")?;

        tracing::info!(
            "Selected monitor: {} ({}x{})",
            monitor.name(),
            monitor.width(),
            monitor.height()
        );

        let display_info = DisplayInfo {
            width: monitor.width(),
            height: monitor.height(),
            name: monitor.name().to_string(),
        };

        Ok(Self {
            monitor,
            display_info,
        })
    }

    /// 使用指定的显示器创建捕获器
    ///
    /// # 参数
    ///
    /// - `monitor_index`: 显示器索引（0 为主显示器）
    #[allow(dead_code)]
    pub fn with_monitor(monitor_index: usize) -> Result<Self> {
        tracing::info!("Initializing macOS screen capturer with monitor {}", monitor_index);

        let monitors = Monitor::all().context("Failed to get monitors")?;

        let monitor = monitors
            .into_iter()
            .nth(monitor_index)
            .context(format!("Monitor {} not found", monitor_index))?;

        tracing::info!(
            "Selected monitor: {} ({}x{})",
            monitor.name(),
            monitor.width(),
            monitor.height()
        );

        let display_info = DisplayInfo {
            width: monitor.width(),
            height: monitor.height(),
            name: monitor.name().to_string(),
        };

        Ok(Self {
            monitor,
            display_info,
        })
    }
}

impl ScreenCapturer for MacOSCapturer {
    fn capture_frame(&mut self) -> Result<RawFrame> {
        // 捕获屏幕图像
        let image = self
            .monitor
            .capture_image()
            .context("Failed to capture screen image")?;

        // 获取时间戳
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .context("Failed to get system time")?
            .as_millis() as u64;

        // xcap 返回的图像格式为 RGBA
        let width = image.width();
        let height = image.height();
        let data = image.into_raw();

        // 验证数据大小
        let expected_size = (width * height * 4) as usize;
        if data.len() != expected_size {
            anyhow::bail!(
                "Invalid frame data size: expected {}, got {}",
                expected_size,
                data.len()
            );
        }

        tracing::trace!(
            "Captured frame: {}x{}, {} bytes, timestamp: {}",
            width,
            height,
            data.len(),
            timestamp
        );

        Ok(RawFrame {
            width,
            height,
            data,
            timestamp,
        })
    }

    fn get_display_info(&self) -> DisplayInfo {
        self.display_info.clone()
    }
}
