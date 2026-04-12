// 显示管理器 - 管理视频流的显示和布局

use crate::codec::{H264Decoder, VideoDecoder};
use crate::network::protocol::QualityLevel;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 解码后的帧数据
#[derive(Debug, Clone)]
pub struct DecodedFrame {
    /// RGBA 格式的像素数据
    pub data: Vec<u8>,
    /// 帧宽度
    pub width: u32,
    /// 帧高度
    pub height: u32,
    /// 时间戳
    pub timestamp: u64,
}

/// 视频流信息
struct VideoStream {
    /// 被控端 ID（保留供未来使用）
    #[allow(dead_code)]
    agent_id: String,
    /// H.264 解码器
    decoder: H264Decoder,
    /// 最新解码帧
    latest_frame: Option<DecodedFrame>,
    /// 已接收帧数
    frame_count: u64,
}

impl VideoStream {
    fn new(agent_id: String) -> Result<Self> {
        let decoder = H264Decoder::new()?;
        Ok(Self {
            agent_id,
            decoder,
            latest_frame: None,
            frame_count: 0,
        })
    }

    fn process_frame(&mut self, frame_data: Vec<u8>) -> Result<()> {
        let (decoded, width, height) = self.decoder.decode(&frame_data)?;
        
        self.latest_frame = Some(DecodedFrame {
            data: decoded,
            width,
            height,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
        });
        
        self.frame_count += 1;
        Ok(())
    }
}

/// 网格布局信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridLayout {
    /// 行数
    pub rows: u32,
    /// 列数
    pub cols: u32,
    /// 每个位置的被控端 ID
    pub positions: Vec<Option<String>>,
}

/// 显示模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    /// 网格模式
    Grid,
    /// 全屏模式
    Fullscreen,
}

/// 显示管理器
pub struct DisplayManager {
    /// 视频流列表 (agent_id -> VideoStream)
    streams: Arc<RwLock<HashMap<String, VideoStream>>>,
    /// 当前显示模式
    display_mode: Arc<RwLock<DisplayMode>>,
    /// 全屏显示的被控端 ID
    fullscreen_agent: Arc<RwLock<Option<String>>>,
    /// 当前画质级别
    quality_level: Arc<RwLock<QualityLevel>>,
}

impl Default for DisplayManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DisplayManager {
    /// 创建新的显示管理器
    pub fn new() -> Self {
        Self {
            streams: Arc::new(RwLock::new(HashMap::new())),
            display_mode: Arc::new(RwLock::new(DisplayMode::Grid)),
            fullscreen_agent: Arc::new(RwLock::new(None)),
            quality_level: Arc::new(RwLock::new(QualityLevel::Balanced)),
        }
    }

    /// 添加视频流
    pub async fn add_stream(&self, agent_id: String) -> Result<()> {
        tracing::info!("Adding video stream for agent: {}", agent_id);
        
        let stream = VideoStream::new(agent_id.clone())?;
        let mut streams = self.streams.write().await;
        streams.insert(agent_id, stream);
        
        Ok(())
    }

    /// 移除视频流
    pub async fn remove_stream(&self, agent_id: &str) -> Result<()> {
        tracing::info!("Removing video stream for agent: {}", agent_id);
        
        let mut streams = self.streams.write().await;
        streams.remove(agent_id)
            .ok_or_else(|| anyhow!("Stream not found: {}", agent_id))?;
        
        // 如果移除的是全屏显示的流，退出全屏
        let fullscreen = self.fullscreen_agent.read().await;
        if fullscreen.as_ref() == Some(&agent_id.to_string()) {
            drop(fullscreen);
            self.exit_fullscreen().await;
        }
        
        Ok(())
    }

    /// 处理并解码帧数据
    pub async fn process_frame(&self, agent_id: &str, frame_data: Vec<u8>) -> Result<()> {
        let mut streams = self.streams.write().await;
        
        if let Some(stream) = streams.get_mut(agent_id) {
            stream.process_frame(frame_data)?;
        } else {
            return Err(anyhow!("Stream not found: {}", agent_id));
        }
        
        Ok(())
    }

    /// 获取最新解码帧
    pub async fn get_latest_frame(&self, agent_id: &str) -> Option<DecodedFrame> {
        let streams = self.streams.read().await;
        streams.get(agent_id)
            .and_then(|s| s.latest_frame.clone())
    }

    /// 计算网格布局
    pub async fn calculate_grid_layout(&self) -> GridLayout {
        let streams = self.streams.read().await;
        let count = streams.len() as u32;
        
        let (rows, cols) = match count {
            0 => (0, 0),
            1 => (1, 1),
            2 => (1, 2),
            3..=4 => (2, 2),
            _ => {
                // 超过 4 个，计算最接近的正方形布局
                let sqrt = (count as f32).sqrt().ceil() as u32;
                (sqrt, sqrt)
            }
        };
        
        let mut positions = Vec::new();
        let agent_ids: Vec<String> = streams.keys().cloned().collect();
        
        for i in 0..(rows * cols) {
            if (i as usize) < agent_ids.len() {
                positions.push(Some(agent_ids[i as usize].clone()));
            } else {
                positions.push(None);
            }
        }
        
        GridLayout {
            rows,
            cols,
            positions,
        }
    }

    /// 设置全屏模式
    pub async fn set_fullscreen(&self, agent_id: String) -> Result<()> {
        tracing::info!("Setting fullscreen for agent: {}", agent_id);
        
        // 验证流是否存在
        let streams = self.streams.read().await;
        if !streams.contains_key(&agent_id) {
            return Err(anyhow!("Stream not found: {}", agent_id));
        }
        drop(streams);
        
        let mut mode = self.display_mode.write().await;
        *mode = DisplayMode::Fullscreen;
        
        let mut fullscreen = self.fullscreen_agent.write().await;
        *fullscreen = Some(agent_id);
        
        Ok(())
    }

    /// 退出全屏模式
    pub async fn exit_fullscreen(&self) {
        tracing::info!("Exiting fullscreen mode");
        
        let mut mode = self.display_mode.write().await;
        *mode = DisplayMode::Grid;
        
        let mut fullscreen = self.fullscreen_agent.write().await;
        *fullscreen = None;
    }

    /// 设置画质级别
    pub async fn set_quality_level(&self, level: QualityLevel) {
        tracing::info!("Setting quality level to: {:?}", level);
        
        let mut quality = self.quality_level.write().await;
        *quality = level;
    }

    /// 获取当前画质级别
    pub async fn get_quality_level(&self) -> QualityLevel {
        let quality = self.quality_level.read().await;
        *quality
    }

    /// 获取当前显示模式
    pub async fn get_display_mode(&self) -> DisplayMode {
        let mode = self.display_mode.read().await;
        *mode
    }

    /// 获取全屏显示的被控端 ID
    pub async fn get_fullscreen_agent(&self) -> Option<String> {
        let fullscreen = self.fullscreen_agent.read().await;
        fullscreen.clone()
    }

    /// 获取视频流数量
    pub async fn get_stream_count(&self) -> usize {
        let streams = self.streams.read().await;
        streams.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_display_manager_new() {
        let manager = DisplayManager::new();
        assert_eq!(manager.get_stream_count().await, 0);
        assert_eq!(manager.get_display_mode().await, DisplayMode::Grid);
    }

    #[tokio::test]
    async fn test_add_remove_stream() {
        let manager = DisplayManager::new();
        
        // 添加流
        manager.add_stream("agent-1".to_string()).await.unwrap();
        assert_eq!(manager.get_stream_count().await, 1);
        
        // 移除流
        manager.remove_stream("agent-1").await.unwrap();
        assert_eq!(manager.get_stream_count().await, 0);
    }

    #[tokio::test]
    async fn test_grid_layout_calculation() {
        let manager = DisplayManager::new();
        
        // 0 个流
        let layout = manager.calculate_grid_layout().await;
        assert_eq!(layout.rows, 0);
        assert_eq!(layout.cols, 0);
        
        // 1 个流
        manager.add_stream("agent-1".to_string()).await.unwrap();
        let layout = manager.calculate_grid_layout().await;
        assert_eq!(layout.rows, 1);
        assert_eq!(layout.cols, 1);
        
        // 2 个流
        manager.add_stream("agent-2".to_string()).await.unwrap();
        let layout = manager.calculate_grid_layout().await;
        assert_eq!(layout.rows, 1);
        assert_eq!(layout.cols, 2);
        
        // 4 个流
        manager.add_stream("agent-3".to_string()).await.unwrap();
        manager.add_stream("agent-4".to_string()).await.unwrap();
        let layout = manager.calculate_grid_layout().await;
        assert_eq!(layout.rows, 2);
        assert_eq!(layout.cols, 2);
    }

    #[tokio::test]
    async fn test_fullscreen_mode() {
        let manager = DisplayManager::new();
        manager.add_stream("agent-1".to_string()).await.unwrap();
        
        // 设置全屏
        manager.set_fullscreen("agent-1".to_string()).await.unwrap();
        assert_eq!(manager.get_display_mode().await, DisplayMode::Fullscreen);
        assert_eq!(manager.get_fullscreen_agent().await, Some("agent-1".to_string()));
        
        // 退出全屏
        manager.exit_fullscreen().await;
        assert_eq!(manager.get_display_mode().await, DisplayMode::Grid);
        assert_eq!(manager.get_fullscreen_agent().await, None);
    }

    #[tokio::test]
    async fn test_quality_level() {
        let manager = DisplayManager::new();
        
        // 默认画质
        assert_eq!(manager.get_quality_level().await, QualityLevel::Balanced);
        
        // 设置画质
        manager.set_quality_level(QualityLevel::Original).await;
        assert_eq!(manager.get_quality_level().await, QualityLevel::Original);
    }
}
