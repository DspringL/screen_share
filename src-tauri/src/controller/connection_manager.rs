// 连接管理器 - 管理与被控端的网络连接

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
}

/// 连接管理器
pub struct ConnectionManager {
    /// 网络服务器
    server: NetworkServer,
    /// 连接列表 (agent_id -> ConnectionInfo)
    connections: Arc<RwLock<HashMap<String, ConnectionInfo>>>,
    /// 消息接收器
    message_rx: Option<mpsc::Receiver<(String, Message)>>,
    /// 服务器端口
    port: u16,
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

        Self {
            server,
            connections: Arc::new(RwLock::new(HashMap::new())),
            message_rx,
            port,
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

        // 启动消息处理任务
        if let Some(message_rx) = self.message_rx.take() {
            let connections = self.connections.clone();
            tokio::spawn(async move {
                Self::handle_messages(message_rx, connections).await;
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

    /// 处理连接请求（内部方法）
    ///
    /// 当新的被控端尝试连接时，此方法会被调用。
    /// 注意：实际的连接请求处理已经在 NetworkServer 中完成，
    /// 这里只需要在连接建立后更新连接列表。
    async fn handle_connection_request(
        connections: Arc<RwLock<HashMap<String, ConnectionInfo>>>,
        agent_id: String,
        address: String,
    ) {
        let conn_info = ConnectionInfo {
            agent_id: agent_id.clone(),
            address,
            connected_at: Utc::now(),
            status: ConnectionStatus::Connected,
        };

        let mut conns = connections.write().await;
        conns.insert(agent_id.clone(), conn_info);

        tracing::info!("Agent {} added to connection list", agent_id);
    }

    /// 处理消息（内部方法）
    ///
    /// 从网络服务器接收消息并处理。
    async fn handle_messages(
        mut message_rx: mpsc::Receiver<(String, Message)>,
        connections: Arc<RwLock<HashMap<String, ConnectionInfo>>>,
    ) {
        tracing::info!("Message handler started");

        while let Some((agent_id, message)) = message_rx.recv().await {
            match message {
                Message::ConnectionRequest { .. } => {
                    // 连接请求已在 NetworkServer 中处理
                    // 这里只需要更新连接列表
                    // 注意：我们需要从某处获取地址信息
                    // 暂时使用 agent_id 作为地址
                    Self::handle_connection_request(
                        connections.clone(),
                        agent_id.clone(),
                        format!("unknown:{}", agent_id),
                    )
                    .await;
                }
                Message::Disconnect { reason } => {
                    tracing::info!("Agent {} disconnected: {}", agent_id, reason);
                    let mut conns = connections.write().await;
                    conns.remove(&agent_id);
                }
                Message::FrameData { .. } => {
                    // 帧数据将由 DisplayManager 处理
                    // 这里暂时忽略
                    tracing::debug!("Received frame data from agent {}", agent_id);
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
