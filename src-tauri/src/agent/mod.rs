// 被控端管理模块

use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

use crate::capture::{CaptureManager, EncodedFrame};
use crate::network::NetworkClient;
use crate::session::SessionManager;

/// 被控端管理器
pub struct AgentManager {
    capture_manager: CaptureManager,
    /// 共享网络客户端（捕获任务和心跳任务共用同一连接）
    network_client: Arc<Mutex<NetworkClient>>,
    session_manager: SessionManager,
    agent_id: String,
    frame_sender_task: Option<tokio::task::JoinHandle<()>>,
    heartbeat_task: Option<tokio::task::JoinHandle<()>>,
}

impl AgentManager {
    pub fn new(agent_id: String) -> Result<Self> {
        let capture_manager = CaptureManager::new()
            .context("Failed to create capture manager")?;
        let network_client = NetworkClient::new(agent_id.clone());
        let session_manager = SessionManager::with_default_storage()
            .context("Failed to create session manager")?;

        Ok(Self {
            capture_manager,
            network_client: Arc::new(Mutex::new(network_client)),
            session_manager,
            agent_id,
            frame_sender_task: None,
            heartbeat_task: None,
        })
    }

    /// 连接到主控端，成功后自动启动屏幕捕获和帧发送
    pub async fn connect(&mut self, address: String, password: Option<String>) -> Result<()> {
        tracing::info!("Agent connecting to {}", address);

        // 1. 建立网络连接（单一连接）
        {
            let mut client = self.network_client.lock().await;
            client.connect(&address, password.clone()).await
                .context("Failed to connect to controller")?;
        }
        tracing::info!("Network connection established");

        // 2. 保存会话历史
        self.session_manager.connect(address.clone(), password).await
            .context("Failed to save session")?;

        // 3. 启动屏幕捕获
        let (frame_tx, frame_rx) = mpsc::channel::<EncodedFrame>(120); // 约 5 秒缓冲
        self.capture_manager.start_capture(frame_tx).await
            .context("Failed to start screen capture")?;
        tracing::info!("Screen capture started");

        // 4. 启动帧发送任务（复用同一连接）
        // 延迟 1 秒再开始发帧，确保主控端的帧消费者已就绪
        let client_for_frames = self.network_client.clone();
        let agent_id = self.agent_id.clone();
        self.frame_sender_task = Some(tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            tracing::info!("Frame sender starting (after 1s delay)");
            Self::frame_sender_loop(client_for_frames, frame_rx, agent_id).await;
        }));

        // 5. 启动心跳任务（复用同一连接）
        let client_for_hb = self.network_client.clone();
        self.heartbeat_task = Some(tokio::spawn(async move {
            Self::heartbeat_loop(client_for_hb).await;
        }));

        tracing::info!("Agent connected successfully and capturing started");
        Ok(())
    }

    /// 断开连接
    pub async fn disconnect(&mut self) -> Result<()> {
        tracing::info!("Agent disconnecting");

        // 停止捕获
        if self.capture_manager.is_capturing() {
            self.capture_manager.stop_capture().await
                .context("Failed to stop capture")?;
        }

        // 停止帧发送和心跳任务
        if let Some(t) = self.frame_sender_task.take() { t.abort(); }
        if let Some(t) = self.heartbeat_task.take() { t.abort(); }

        // 断开网络
        {
            let mut client = self.network_client.lock().await;
            client.disconnect().await.context("Failed to disconnect")?;
        }

        self.session_manager.disconnect().await
            .context("Failed to update session")?;

        tracing::info!("Agent disconnected successfully");
        Ok(())
    }

    /// 帧发送循环（使用共享连接）
    async fn frame_sender_loop(
        client: Arc<Mutex<NetworkClient>>,
        mut frame_rx: mpsc::Receiver<EncodedFrame>,
        _agent_id: String,
    ) {
        tracing::info!("Frame sender loop started");
        let mut sequence = 0u64;

        while let Some(frame) = frame_rx.recv().await {
            let mut c = client.lock().await;
            if let Err(e) = c.send_frame(sequence, frame.timestamp, frame.data, frame.is_keyframe).await {
                tracing::error!("Failed to send frame: {}", e);
                break;
            }
            sequence += 1;
        }

        tracing::info!("Frame sender loop stopped");
    }

    /// 心跳循环（每 20 秒发一次 Ping，保持连接活跃）
    async fn heartbeat_loop(client: Arc<Mutex<NetworkClient>>) {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(20));
        interval.tick().await; // 跳过第一次立即触发

        loop {
            interval.tick().await;
            let mut c = client.lock().await;
            if let Err(e) = c.send_ping().await {
                tracing::warn!("Heartbeat failed: {}", e);
                break;
            }
            tracing::debug!("Heartbeat ping sent");
        }
    }

    pub fn set_capture_rate(&mut self, fps: u32) {
        self.capture_manager.set_capture_rate(fps);
    }

    pub fn set_quality_level(&mut self, level: crate::capture::QualityLevel) {
        self.capture_manager.set_quality_level(level);
    }

    pub fn get_session_history(&self) -> &[crate::session::SessionRecord] {
        self.session_manager.get_session_history()
    }

    pub async fn load_session_history(&mut self) -> Result<()> {
        self.session_manager.load_history().await
            .context("Failed to load session history")
    }

    pub async fn clear_session_history(&mut self) -> Result<()> {
        self.session_manager.clear_history().await
            .context("Failed to clear session history")
    }

    pub async fn remove_session_history_entry(&mut self, address: &str) -> Result<()> {
        self.session_manager.remove_history_entry(address).await
            .context("Failed to remove session history entry")
    }

    pub fn is_connected(&self) -> bool {
        self.session_manager.is_connected()
    }

    pub fn is_capturing(&self) -> bool {
        self.capture_manager.is_capturing()
    }

    /// 检查帧发送任务是否还在运行
    pub fn is_frame_sender_running(&self) -> bool {
        self.frame_sender_task
            .as_ref()
            .map(|t| !t.is_finished())
            .unwrap_or(false)
    }

    pub fn get_display_info(&self) -> crate::capture::DisplayInfo {
        self.capture_manager.get_display_info()
    }

    /// 设置模拟画面模式（调试用）
    pub fn set_mock_capture(&self, mock: bool) {
        self.capture_manager.mock_capture
            .store(mock, std::sync::atomic::Ordering::Relaxed);
        tracing::info!("Mock capture mode: {}", mock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_manager_creation() {
        let manager = AgentManager::new("test-agent-001".to_string());
        assert!(manager.is_ok());
        let manager = manager.unwrap();
        assert!(!manager.is_connected());
        assert!(!manager.is_capturing());
    }

    #[tokio::test]
    async fn test_agent_manager_lifecycle() {
        let manager = AgentManager::new("test-agent-002".to_string()).unwrap();
        assert!(!manager.is_connected());
        assert!(!manager.is_capturing());
    }

    #[test]
    fn test_set_capture_rate() {
        let mut manager = AgentManager::new("test-agent-003".to_string()).unwrap();
        manager.set_capture_rate(30);
        assert_eq!(manager.capture_manager.get_capture_rate(), 30);
    }

    #[test]
    fn test_set_quality_level() {
        use crate::capture::QualityLevel;
        let mut manager = AgentManager::new("test-agent-004".to_string()).unwrap();
        manager.set_quality_level(QualityLevel::Smooth);
        assert_eq!(manager.capture_manager.get_quality_level(), QualityLevel::Smooth);
    }
}
