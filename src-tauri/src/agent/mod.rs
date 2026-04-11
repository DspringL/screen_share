// 被控端管理模块
//
// 负责协调 CaptureManager、SessionManager 和 NetworkClient，
// 实现连接建立时自动启动捕获、连接断开时自动停止捕获、
// 以及捕获帧通过网络发送的完整流程。

use anyhow::{Context, Result};
use tokio::sync::mpsc;

use crate::capture::{CaptureManager, EncodedFrame};
use crate::network::NetworkClient;
use crate::session::SessionManager;

/// 被控端管理器
///
/// 协调屏幕捕获、网络通信和会话管理三个核心组件。
pub struct AgentManager {
    capture_manager: CaptureManager,
    network_client: NetworkClient,
    session_manager: SessionManager,
    agent_id: String,
    frame_sender_task: Option<tokio::task::JoinHandle<()>>,
}

impl AgentManager {
    /// 创建新的被控端管理器
    ///
    /// # 参数
    ///
    /// - `agent_id`: 被控端唯一标识
    pub fn new(agent_id: String) -> Result<Self> {
        let capture_manager = CaptureManager::new()
            .context("Failed to create capture manager")?;
        
        let network_client = NetworkClient::new(agent_id.clone());
        
        let session_manager = SessionManager::with_default_storage()
            .context("Failed to create session manager")?;

        Ok(Self {
            capture_manager,
            network_client,
            session_manager,
            agent_id,
            frame_sender_task: None,
        })
    }

    /// 连接到主控端
    ///
    /// 建立网络连接，成功后自动启动屏幕捕获和帧发送。
    ///
    /// # 参数
    ///
    /// - `address`: 主控端地址（格式：IP:端口 或 主机名:端口）
    /// - `password`: 可选的连接密码
    ///
    /// # 流程
    ///
    /// 1. 建立网络连接
    /// 2. 保存会话到历史记录
    /// 3. 启动屏幕捕获
    /// 4. 启动帧发送任务
    pub async fn connect(&mut self, address: String, password: Option<String>) -> Result<()> {
        tracing::info!("Agent connecting to {}", address);

        // 1. 建立网络连接
        self.network_client
            .connect(&address, password.clone())
            .await
            .context("Failed to connect to controller")?;

        tracing::info!("Network connection established");

        // 2. 保存会话到历史记录
        self.session_manager
            .connect(address.clone(), password)
            .await
            .context("Failed to save session")?;

        tracing::info!("Session saved to history");

        // 3. 启动屏幕捕获
        let (frame_tx, frame_rx) = mpsc::channel::<EncodedFrame>(100);
        
        self.capture_manager
            .start_capture(frame_tx)
            .await
            .context("Failed to start screen capture")?;

        tracing::info!("Screen capture started");

        // 4. 启动帧发送任务
        // 注意：这里需要将 network_client 的所有权转移到发送任务
        // 因此我们需要重新创建一个 NetworkClient 实例
        // 在实际生产环境中，应该使用 Arc<Mutex<NetworkClient>> 来共享连接
        let agent_id = self.agent_id.clone();
        
        let frame_sender_task = tokio::spawn(async move {
            // 创建临时的网络客户端用于发送帧
            // TODO: 重构为共享连接模式
            let mut temp_client = NetworkClient::new(agent_id.clone());
            
            // 尝试连接（这里会创建第二个连接，不是最优方案）
            if let Err(e) = temp_client.connect(&address, None).await {
                tracing::error!("Frame sender failed to connect: {}", e);
                return;
            }
            
            Self::frame_sender_loop(temp_client, frame_rx).await;
        });

        self.frame_sender_task = Some(frame_sender_task);

        tracing::info!("Agent connected successfully and capturing started");

        Ok(())
    }

    /// 断开连接
    ///
    /// 停止屏幕捕获、停止帧发送、断开网络连接。
    pub async fn disconnect(&mut self) -> Result<()> {
        tracing::info!("Agent disconnecting");

        // 1. 停止屏幕捕获
        if self.capture_manager.is_capturing() {
            self.capture_manager
                .stop_capture()
                .await
                .context("Failed to stop capture")?;
            tracing::info!("Screen capture stopped");
        }

        // 2. 停止帧发送任务
        if let Some(task) = self.frame_sender_task.take() {
            task.abort();
            tracing::info!("Frame sender task stopped");
        }

        // 3. 断开网络连接
        self.network_client
            .disconnect()
            .await
            .context("Failed to disconnect network")?;

        // 4. 更新会话管理器状态
        self.session_manager
            .disconnect()
            .await
            .context("Failed to update session")?;

        tracing::info!("Agent disconnected successfully");

        Ok(())
    }

    /// 帧发送循环
    ///
    /// 从捕获管理器接收编码帧，通过网络发送到主控端。
    async fn frame_sender_loop(
        mut network_client: NetworkClient,
        mut frame_rx: mpsc::Receiver<EncodedFrame>,
    ) {
        tracing::info!("Frame sender loop started");

        let mut sequence = 0u64;

        while let Some(frame) = frame_rx.recv().await {
            tracing::trace!(
                "Sending frame #{}: {} bytes, timestamp: {}",
                sequence,
                frame.data.len(),
                frame.timestamp
            );

            if let Err(e) = network_client
                .send_frame(sequence, frame.timestamp, frame.data)
                .await
            {
                tracing::error!("Failed to send frame: {}", e);
                // 发送失败，可能连接已断开
                break;
            }

            sequence += 1;
        }

        tracing::info!("Frame sender loop stopped");
    }

    /// 设置捕获帧率
    ///
    /// # 参数
    ///
    /// - `fps`: 目标帧率（15-30 FPS）
    pub fn set_capture_rate(&mut self, fps: u32) {
        self.capture_manager.set_capture_rate(fps);
    }

    /// 设置画质级别
    ///
    /// # 参数
    ///
    /// - `level`: 画质级别
    pub fn set_quality_level(&mut self, level: crate::capture::QualityLevel) {
        self.capture_manager.set_quality_level(level);
    }

    /// 获取会话历史记录
    pub fn get_session_history(&self) -> &[crate::session::SessionRecord] {
        self.session_manager.get_session_history()
    }

    /// 加载会话历史记录
    pub async fn load_session_history(&mut self) -> Result<()> {
        self.session_manager
            .load_history()
            .await
            .context("Failed to load session history")
    }

    /// 检查是否已连接
    pub fn is_connected(&self) -> bool {
        self.session_manager.is_connected()
    }

    /// 获取捕获状态
    pub fn is_capturing(&self) -> bool {
        self.capture_manager.is_capturing()
    }

    /// 获取显示器信息
    pub fn get_display_info(&self) -> crate::capture::DisplayInfo {
        self.capture_manager.get_display_info()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_manager_creation() {
        let agent_id = "test-agent-001".to_string();
        let result = AgentManager::new(agent_id);
        assert!(result.is_ok());

        let manager = result.unwrap();
        assert!(!manager.is_connected());
        assert!(!manager.is_capturing());
    }

    #[tokio::test]
    async fn test_agent_manager_lifecycle() {
        let agent_id = "test-agent-002".to_string();
        let manager = AgentManager::new(agent_id).unwrap();

        // 初始状态
        assert!(!manager.is_connected());
        assert!(!manager.is_capturing());

        // 注意：实际连接测试需要运行的主控端服务器
        // 这里只测试状态管理逻辑
    }

    #[test]
    fn test_set_capture_rate() {
        let agent_id = "test-agent-003".to_string();
        let mut manager = AgentManager::new(agent_id).unwrap();

        manager.set_capture_rate(30);
        assert_eq!(manager.capture_manager.get_capture_rate(), 30);

        manager.set_capture_rate(15);
        assert_eq!(manager.capture_manager.get_capture_rate(), 15);
    }

    #[test]
    fn test_set_quality_level() {
        use crate::capture::QualityLevel;

        let agent_id = "test-agent-004".to_string();
        let mut manager = AgentManager::new(agent_id).unwrap();

        manager.set_quality_level(QualityLevel::Smooth);
        assert_eq!(
            manager.capture_manager.get_quality_level(),
            QualityLevel::Smooth
        );

        manager.set_quality_level(QualityLevel::Original);
        assert_eq!(
            manager.capture_manager.get_quality_level(),
            QualityLevel::Original
        );
    }
}
