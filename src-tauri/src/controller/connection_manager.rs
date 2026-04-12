// 连接管理器 - 管理与被控端的网络连接

use crate::controller::auth_manager::{AcceptanceMode, AuthManager, AuthResult, ConnectionRequest};
use crate::network::protocol::{Message, QualityLevel};
use crate::network::NetworkServer;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

/// 被控端连接信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionInfo {
    /// 被控端 ID
    pub agent_id: String,
    /// 连接地址
    pub address: String,
    /// 连接时间
    pub connected_at: DateTime<Utc>,
    /// 连接状态
    pub status: ConnectionStatus,
}

/// 连接状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConnectionStatus {
    /// 连接中
    Connecting,
    /// 已连接
    Connected,
    /// 断开中
    Disconnecting,
    /// 已断开
    Disconnected,
    /// 等待认证
    PendingAuth,
}

/// 连接管理器
pub struct ConnectionManager {
    /// 网络服务器
    server: NetworkServer,
    /// 连接列表 (agent_id -> ConnectionInfo)
    connections: Arc<RwLock<HashMap<String, ConnectionInfo>>>,
    /// 认证管理器
    auth_manager: Arc<AuthManager>,
    /// 消息接收器
    message_rx: Option<mpsc::Receiver<(String, Message, Option<String>)>>,
    /// 服务器端口
    port: u16,
    /// 帧数据发送器（转发给前端）
    frame_tx: mpsc::Sender<(String, Vec<u8>, bool)>,
    /// 帧数据接收器
    frame_rx: Option<mpsc::Receiver<(String, Vec<u8>, bool)>>,
}

impl ConnectionManager {
    /// 创建新的连接管理器
    ///
    /// # 参数
    ///
    /// * `port` - WebSocket 服务器监听端口
    ///
    /// # 示例
    ///
    /// ```
    /// let manager = ConnectionManager::new(8888);
    /// ```
    pub fn new(port: u16) -> Self {
        let mut server = NetworkServer::new(port);
        let message_rx = server.take_message_receiver();
        let (frame_tx, frame_rx) = mpsc::channel::<(String, Vec<u8>, bool)>(256);

        Self {
            server,
            connections: Arc::new(RwLock::new(HashMap::new())),
            auth_manager: Arc::new(AuthManager::new()),
            message_rx,
            port,
            frame_tx,
            frame_rx: Some(frame_rx),
        }
    }

    /// 启动服务器
    ///
    /// 启动 WebSocket 服务器并开始监听连接请求。
    ///
    /// # 错误
    ///
    /// 如果端口已被占用或启动失败，返回错误。
    ///
    /// # 示例
    ///
    /// ```
    /// let mut manager = ConnectionManager::new(8888);
    /// manager.start().await?;
    /// ```
    pub async fn start(&mut self) -> Result<()> {
        tracing::info!("Starting ConnectionManager on port {}", self.port);

        // 启动网络服务器
        self.server.start().await?;

        if let Some(message_rx) = self.message_rx.take() {
            let connections = self.connections.clone();
            let auth_manager = self.auth_manager.clone();
            let frame_tx = self.frame_tx.clone();
            tokio::spawn(async move {
                Self::handle_messages(message_rx, connections, auth_manager, frame_tx).await;
            });
        }

        tracing::info!("ConnectionManager started successfully");
        Ok(())
    }

    /// 停止服务器
    ///
    /// 停止 WebSocket 服务器并断开所有连接。
    ///
    /// # 示例
    ///
    /// ```
    /// manager.stop().await?;
    /// ```
    pub async fn stop(&mut self) -> Result<()> {
        tracing::info!("Stopping ConnectionManager");

        // 停止网络服务器（会自动断开所有连接）
        self.server.stop().await?;

        // 清空连接列表
        let mut connections = self.connections.write().await;
        connections.clear();

        tracing::info!("ConnectionManager stopped");
        Ok(())
    }

    /// 取出帧数据接收器（只能调用一次，供 start_server 命令使用）
    pub fn take_frame_receiver(&mut self) -> Option<mpsc::Receiver<(String, Vec<u8>, bool)>> {
        self.frame_rx.take()
    }

    /// 获取已连接的被控端列表
    ///
    /// # 返回
    ///
    /// 返回所有已连接被控端的信息列表
    ///
    /// # 示例
    ///
    /// ```
    /// let agents = manager.get_connected_agents().await;
    /// for agent in agents {
    ///     println!("Agent: {} - {}", agent.agent_id, agent.address);
    /// }
    /// ```
    pub async fn get_connected_agents(&self) -> Vec<ConnectionInfo> {
        let connections = self.connections.read().await;
        connections.values().cloned().collect()
    }

    /// 断开指定被控端
    ///
    /// 主动断开与指定被控端的连接。
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    ///
    /// # 错误
    ///
    /// 如果被控端不存在或断开失败，返回错误。
    ///
    /// # 示例
    ///
    /// ```
    /// manager.disconnect_agent("agent-123").await?;
    /// ```
    pub async fn disconnect_agent(&mut self, agent_id: &str) -> Result<()> {
        tracing::info!("Disconnecting agent: {}", agent_id);

        // 更新连接状态为断开中
        {
            let mut connections = self.connections.write().await;
            if let Some(conn) = connections.get_mut(agent_id) {
                conn.status = ConnectionStatus::Disconnecting;
            } else {
                return Err(anyhow!("Agent {} not found", agent_id));
            }
        }

        // 通过网络服务器断开连接
        self.server.disconnect_agent(agent_id).await?;

        // 从连接列表中移除
        {
            let mut connections = self.connections.write().await;
            connections.remove(agent_id);
        }

        tracing::info!("Agent {} disconnected successfully", agent_id);
        Ok(())
    }

    /// 向指定被控端发送画质级别设置
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    /// * `level` - 画质级别
    pub async fn set_agent_quality_level(
        &self,
        agent_id: &str,
        level: QualityLevel,
    ) -> Result<()> {
        let message = Message::SetQualityLevel { level };
        self.server.send_message(agent_id, &message).await
    }

    /// 向所有被控端广播画质级别设置
    ///
    /// # 参数
    ///
    /// * `level` - 画质级别
    pub async fn broadcast_quality_level(&self, level: QualityLevel) -> Result<()> {
        let message = Message::SetQualityLevel { level };
        self.server.broadcast_message(&message).await
    }

    /// 设置接受模式
    ///
    /// # 参数
    ///
    /// * `mode` - 接受模式（自动/手动）
    pub async fn set_acceptance_mode(&self, mode: AcceptanceMode) {
        self.auth_manager.set_acceptance_mode(mode).await;
    }

    /// 获取接受模式
    pub async fn get_acceptance_mode(&self) -> AcceptanceMode {
        self.auth_manager.get_acceptance_mode().await
    }

    /// 设置密码保护
    ///
    /// # 参数
    ///
    /// * `password` - 密码（None 表示禁用密码保护）
    pub async fn set_password(&self, password: Option<String>) {
        self.auth_manager.set_password(password).await;
    }

    /// 获取待处理的连接请求列表
    pub async fn get_pending_requests(&self) -> Vec<ConnectionRequest> {
        self.auth_manager.get_pending_requests().await
    }

    /// 手动接受连接请求
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    pub async fn accept_pending_request(&self, agent_id: &str) -> Result<()> {
        self.auth_manager.accept_request(agent_id).await?;
        
        // 发送接受响应
        let message = Message::ConnectionResponse {
            accepted: true,
            reason: None,
        };
        self.server.send_message(agent_id, &message).await?;
        
        tracing::info!("Accepted pending request from agent: {}", agent_id);
        Ok(())
    }

    /// 手动拒绝连接请求
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    /// * `reason` - 拒绝原因
    pub async fn reject_pending_request(&self, agent_id: &str, reason: String) -> Result<()> {
        self.auth_manager.reject_request(agent_id, reason.clone()).await?;
        
        // 发送拒绝响应
        let message = Message::ConnectionResponse {
            accepted: false,
            reason: Some(reason),
        };
        self.server.send_message(agent_id, &message).await?;
        
        // 断开连接
        self.server.disconnect_agent(agent_id).await?;
        
        tracing::info!("Rejected pending request from agent: {}", agent_id);
        Ok(())
    }

    /// 处理连接请求（内部方法）
    ///
    /// 当新的被控端尝试连接时，此方法会被调用。
    async fn handle_connection_request(
        connections: Arc<RwLock<HashMap<String, ConnectionInfo>>>,
        auth_manager: Arc<AuthManager>,
        agent_id: String,
        address: String,
        password: Option<String>,
    ) -> AuthResult {
        tracing::info!("Handling connection request from agent: {}", agent_id);

        // 创建认证请求
        let auth_request = ConnectionRequest {
            agent_id: agent_id.clone(),
            address: address.clone(),
            password,
            requested_at: Utc::now(),
        };

        // 验证连接
        let auth_result = auth_manager.verify_connection(auth_request).await;

        match &auth_result {
            AuthResult::Accept => {
                // 接受连接 - 添加到连接列表
                tracing::info!("Auto-accepting connection from agent: {}", agent_id);
                
                let conn_info = ConnectionInfo {
                    agent_id: agent_id.clone(),
                    address,
                    connected_at: Utc::now(),
                    status: ConnectionStatus::Connected,
                };

                let mut conns = connections.write().await;
                conns.insert(agent_id.clone(), conn_info);
                tracing::info!("Agent {} connected successfully", agent_id);
            }
            AuthResult::Reject(reason) => {
                // 拒绝连接
                tracing::warn!("Rejecting connection from agent {}: {}", agent_id, reason);
            }
            AuthResult::Pending => {
                // 等待手动确认
                tracing::info!("Connection from agent {} is pending manual confirmation", agent_id);
                
                // 添加到连接列表，状态为等待认证
                let conn_info = ConnectionInfo {
                    agent_id: agent_id.clone(),
                    address,
                    connected_at: Utc::now(),
                    status: ConnectionStatus::PendingAuth,
                };

                let mut conns = connections.write().await;
                conns.insert(agent_id.clone(), conn_info);
            }
        }

        auth_result
    }

    /// 处理消息（内部方法）
    ///
    /// 从网络服务器接收消息并处理。
    async fn handle_messages(
        mut message_rx: mpsc::Receiver<(String, Message, Option<String>)>,
        connections: Arc<RwLock<HashMap<String, ConnectionInfo>>>,
        auth_manager: Arc<AuthManager>,
        frame_tx: mpsc::Sender<(String, Vec<u8>, bool)>,
    ) {
        tracing::info!("Message handler started");

        while let Some((agent_id, message, client_addr)) = message_rx.recv().await {
            match message {
                Message::ConnectionRequest { agent_id: req_agent_id, password } => {
                    let real_address = client_addr.unwrap_or_else(|| format!("unknown:{}", agent_id));
                    let _auth_result = Self::handle_connection_request(
                        connections.clone(),
                        auth_manager.clone(),
                        req_agent_id,
                        real_address,
                        password,
                    )
                    .await;
                }
                Message::Disconnect { reason } => {
                    tracing::info!("Agent {} disconnected: {}", agent_id, reason);
                    let mut conns = connections.write().await;
                    conns.remove(&agent_id);
                    auth_manager.clear_pending_request(&agent_id).await;
                }
                Message::FrameData { agent_id: frame_agent_id, data, is_keyframe, sequence, .. } => {
                    let id = if frame_agent_id.is_empty() { agent_id } else { frame_agent_id };
                    // 过滤空帧（openh264 某些帧输出 0 字节属正常，无需转发）
                    if data.is_empty() {
                        tracing::trace!("Skipping empty frame from agent {}: seq={}", id, sequence);
                        continue;
                    }
                    tracing::debug!(
                        "Frame received from agent {}: seq={}, size={}B, keyframe={}",
                        id, sequence, data.len(), is_keyframe
                    );
                    // 关键帧必须保证送达，用阻塞发送；普通帧 channel 满时丢弃
                    if is_keyframe {
                        let _ = frame_tx.send((id, data, is_keyframe)).await;
                    } else {
                        let _ = frame_tx.try_send((id, data, is_keyframe));
                    }
                }
                _ => {
                    tracing::debug!("Received message from agent {}: {:?}", agent_id, message);
                }
            }
        }

        tracing::info!("Message handler stopped");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connection_manager_new() {
        let manager = ConnectionManager::new(8888);
        assert_eq!(manager.port, 8888);
    }

    #[tokio::test]
    async fn test_get_connected_agents_empty() {
        let manager = ConnectionManager::new(8888);
        let agents = manager.get_connected_agents().await;
        assert_eq!(agents.len(), 0);
    }

    #[tokio::test]
    async fn test_connection_info_serialization() {
        let conn_info = ConnectionInfo {
            agent_id: "test-agent".to_string(),
            address: "192.168.1.100:8888".to_string(),
            connected_at: Utc::now(),
            status: ConnectionStatus::Connected,
        };

        // 测试序列化
        let json = serde_json::to_string(&conn_info).unwrap();
        assert!(json.contains("test-agent"));

        // 测试反序列化
        let deserialized: ConnectionInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.agent_id, "test-agent");
        assert_eq!(deserialized.status, ConnectionStatus::Connected);
    }

    #[tokio::test]
    async fn test_connection_status() {
        assert_eq!(ConnectionStatus::Connected, ConnectionStatus::Connected);
        assert_ne!(ConnectionStatus::Connected, ConnectionStatus::Disconnected);
    }
}
