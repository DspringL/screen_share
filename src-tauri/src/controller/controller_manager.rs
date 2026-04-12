// 主控端管理器 - 集成 ConnectionManager 和 DisplayManager

use crate::controller::{AliasManager, ConnectionManager, DisplayManager};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

/// 主控端管理器
///
/// 协调 ConnectionManager 和 DisplayManager，实现完整的主控端功能。
pub struct ControllerManager {
    /// 连接管理器
    connection_manager: Arc<RwLock<ConnectionManager>>,
    /// 显示管理器
    display_manager: Arc<RwLock<DisplayManager>>,
    /// 别名管理器
    alias_manager: Arc<RwLock<AliasManager>>,
    /// 服务器端口
    port: u16,
}

impl ControllerManager {
    /// 创建新的主控端管理器
    ///
    /// # 参数
    ///
    /// * `port` - WebSocket 服务器监听端口
    pub fn new(port: u16) -> Self {
        let connection_manager = ConnectionManager::new(port);
        let display_manager = DisplayManager::new();
        let alias_manager = AliasManager::with_default_storage()
            .unwrap_or_else(|e| {
                tracing::warn!("Failed to create AliasManager with default storage: {}", e);
                // 使用临时路径作为后备
                AliasManager::new(std::env::temp_dir().join("screenshare_aliases.json"))
            });

        Self {
            connection_manager: Arc::new(RwLock::new(connection_manager)),
            display_manager: Arc::new(RwLock::new(display_manager)),
            alias_manager: Arc::new(RwLock::new(alias_manager)),
            port,
        }
    }

    /// 启动主控端服务器
    ///
    /// 启动 WebSocket 服务器并开始接受连接。
    pub async fn start(&self) -> Result<()> {
        tracing::info!("Starting ControllerManager on port {}", self.port);

        // 加载别名历史
        let alias_mgr = self.alias_manager.read().await;
        if let Err(e) = alias_mgr.load_aliases().await {
            tracing::warn!("Failed to load alias history: {}", e);
        }
        drop(alias_mgr);

        // 启动连接管理器
        let mut conn_mgr = self.connection_manager.write().await;
        conn_mgr.start().await?;

        tracing::info!("ControllerManager started successfully");
        Ok(())
    }

    /// 停止主控端服务器
    ///
    /// 停止服务器并断开所有连接。
    pub async fn stop(&self) -> Result<()> {
        tracing::info!("Stopping ControllerManager");

        // 停止连接管理器
        let mut conn_mgr = self.connection_manager.write().await;
        conn_mgr.stop().await?;

        tracing::info!("ControllerManager stopped");
        Ok(())
    }

    /// 处理新连接建立
    ///
    /// 当新的被控端连接时，自动添加视频流并加载别名。
    pub async fn handle_agent_connected(&self, agent_id: String) -> Result<()> {
        tracing::info!("Agent connected: {}", agent_id);

        // 添加视频流
        let display_mgr = self.display_manager.write().await;
        display_mgr.add_stream(agent_id.clone()).await?;
        drop(display_mgr);

        // 加载别名（如果存在）
        let alias_mgr = self.alias_manager.read().await;
        if let Some(alias) = alias_mgr.get_alias(&agent_id).await {
            tracing::info!("Loaded alias for agent {}: {}", agent_id, alias);
        }

        tracing::info!("Video stream added for agent: {}", agent_id);
        Ok(())
    }

    /// 处理连接断开
    ///
    /// 当被控端断开时，自动移除视频流。
    pub async fn handle_agent_disconnected(&self, agent_id: &str) -> Result<()> {
        tracing::info!("Agent disconnected: {}", agent_id);

        // 移除视频流
        let display_mgr = self.display_manager.write().await;
        display_mgr.remove_stream(agent_id).await?;

        tracing::info!("Video stream removed for agent: {}", agent_id);
        Ok(())
    }

    /// 处理接收到的帧数据
    ///
    /// 将接收到的帧数据传递给 DisplayManager 进行解码。
    pub async fn handle_frame_data(
        &self,
        agent_id: &str,
        frame_data: Vec<u8>,
    ) -> Result<()> {
        let display_mgr = self.display_manager.read().await;
        display_mgr.process_frame(agent_id, frame_data).await?;
        Ok(())
    }

    /// 断开指定被控端
    pub async fn disconnect_agent(&self, agent_id: &str) -> Result<()> {
        tracing::info!("Disconnecting agent: {}", agent_id);

        // 先移除视频流
        self.handle_agent_disconnected(agent_id).await?;

        // 再断开网络连接
        let mut conn_mgr = self.connection_manager.write().await;
        conn_mgr.disconnect_agent(agent_id).await?;

        Ok(())
    }

    /// 获取已连接的被控端列表
    pub async fn get_connected_agents(&self) -> Vec<crate::controller::connection_manager::ConnectionInfo> {
        let conn_mgr = self.connection_manager.read().await;
        conn_mgr.get_connected_agents().await
    }

    /// 设置全屏模式
    pub async fn set_fullscreen(&self, agent_id: String) -> Result<()> {
        let display_mgr = self.display_manager.read().await;
        display_mgr.set_fullscreen(agent_id).await
    }

    /// 退出全屏模式
    pub async fn exit_fullscreen(&self) {
        let display_mgr = self.display_manager.read().await;
        display_mgr.exit_fullscreen().await;
    }

    /// 设置画质级别
    pub async fn set_quality_level(&self, level: crate::network::protocol::QualityLevel) -> Result<()> {
        // 更新 DisplayManager 的画质设置
        let display_mgr = self.display_manager.read().await;
        display_mgr.set_quality_level(level).await;

        // 通知所有被控端更新画质
        let conn_mgr = self.connection_manager.read().await;
        conn_mgr.broadcast_quality_level(level).await?;

        Ok(())
    }

    /// 获取网格布局
    pub async fn get_grid_layout(&self) -> crate::controller::display_manager::GridLayout {
        let display_mgr = self.display_manager.read().await;
        display_mgr.calculate_grid_layout().await
    }

    /// 获取最新帧
    pub async fn get_latest_frame(&self, agent_id: &str) -> Option<crate::controller::display_manager::DecodedFrame> {
        let display_mgr = self.display_manager.read().await;
        display_mgr.get_latest_frame(agent_id).await
    }

    /// 设置被控端别名
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    /// * `alias` - 别名
    pub async fn set_alias(&self, agent_id: String, alias: String) -> Result<()> {
        let alias_mgr = self.alias_manager.read().await;
        alias_mgr.set_alias(agent_id.clone(), alias.clone()).await?;
        tracing::info!("Set alias for agent {}: {}", agent_id, alias);
        Ok(())
    }

    /// 获取被控端别名
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    ///
    /// # 返回
    ///
    /// 返回别名（如果存在），否则返回 None
    pub async fn get_alias(&self, agent_id: &str) -> Option<String> {
        let alias_mgr = self.alias_manager.read().await;
        alias_mgr.get_alias(agent_id).await
    }

    /// 获取被控端显示名称
    ///
    /// 如果有别名则返回别名，否则返回 agent_id
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    pub async fn get_display_name(&self, agent_id: &str) -> String {
        let alias_mgr = self.alias_manager.read().await;
        alias_mgr.get_alias(agent_id).await.unwrap_or_else(|| agent_id.to_string())
    }

    /// 获取所有别名
    pub async fn get_all_aliases(&self) -> Vec<crate::controller::alias_manager::AliasRecord> {
        let alias_mgr = self.alias_manager.read().await;
        alias_mgr.get_all_aliases().await
    }

    /// 获取连接管理器（用于命令接口）
    pub async fn get_connection_manager(&self) -> tokio::sync::RwLockReadGuard<'_, ConnectionManager> {
        self.connection_manager.read().await
    }

    /// 取出帧数据接收器（只能调用一次，在 start_server 时使用）
    pub async fn take_frame_receiver(&self) -> Option<mpsc::Receiver<(String, Vec<u8>, bool)>> {
        let mut conn_mgr = self.connection_manager.write().await;
        conn_mgr.take_frame_receiver()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_controller_manager_new() {
        let manager = ControllerManager::new(8888);
        assert_eq!(manager.port, 8888);
    }

    #[tokio::test]
    async fn test_handle_agent_connected() {
        let manager = ControllerManager::new(8888);
        
        // 添加被控端
        let result = manager.handle_agent_connected("agent-1".to_string()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_handle_agent_disconnected() {
        let manager = ControllerManager::new(8888);
        
        // 先添加
        manager.handle_agent_connected("agent-1".to_string()).await.unwrap();
        
        // 再移除
        let result = manager.handle_agent_disconnected("agent-1").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_fullscreen_operations() {
        let manager = ControllerManager::new(8888);
        
        // 添加被控端
        manager.handle_agent_connected("agent-1".to_string()).await.unwrap();
        
        // 设置全屏
        let result = manager.set_fullscreen("agent-1".to_string()).await;
        assert!(result.is_ok());
        
        // 退出全屏
        manager.exit_fullscreen().await;
    }
}
