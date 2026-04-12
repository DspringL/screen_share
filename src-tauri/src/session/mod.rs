// 会话管理模块

#[cfg(test)]
pub mod property_tests;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 会话记录
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionRecord {
    /// 主控端地址
    pub address: String,
    /// 最后连接时间
    pub last_connected: DateTime<Utc>,
}

impl SessionRecord {
    /// 创建新的会话记录
    pub fn new(address: String) -> Self {
        Self {
            address,
            last_connected: Utc::now(),
        }
    }
}

/// 当前会话信息
#[derive(Debug, Clone)]
pub struct Session {
    /// 主控端地址
    pub address: String,
    /// 连接建立时间
    pub connected_at: DateTime<Utc>,
    /// 密码（如果有）
    pub password: Option<String>,
}

/// 会话管理器
///
/// 负责管理被控端的连接会话和历史记录。
pub struct SessionManager {
    /// 当前会话
    current_session: Option<Session>,
    /// 会话历史记录（最多 10 条）
    session_history: Vec<SessionRecord>,
    /// 最大历史记录数
    max_history_size: usize,
    /// 存储文件路径
    storage_path: PathBuf,
}

impl SessionManager {
    /// 创建新的会话管理器
    ///
    /// # 参数
    ///
    /// - `storage_path`: 历史记录存储文件路径
    pub fn new(storage_path: PathBuf) -> Self {
        Self {
            current_session: None,
            session_history: Vec::new(),
            max_history_size: 10,
            storage_path,
        }
    }

    /// 使用默认存储路径创建会话管理器
    pub fn with_default_storage() -> Result<Self> {
        let storage_path = Self::default_storage_path()?;
        Ok(Self::new(storage_path))
    }

    /// 获取默认存储路径
    fn default_storage_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Failed to get config directory")?;
        
        let app_dir = config_dir.join("screenshare");
        std::fs::create_dir_all(&app_dir)
            .context("Failed to create app config directory")?;
        
        Ok(app_dir.join("session_history.json"))
    }

    /// 连接到主控端
    ///
    /// 建立新的会话连接。如果已有活动会话，将先断开。
    ///
    /// # 参数
    ///
    /// - `address`: 主控端地址
    /// - `password`: 可选的连接密码
    pub async fn connect(&mut self, address: String, password: Option<String>) -> Result<()> {
        // 如果已有活动会话，先断开
        if self.current_session.is_some() {
            tracing::warn!("Disconnecting existing session before connecting to new address");
            self.disconnect().await?;
        }

        tracing::info!("Connecting to {}", address);

        // 创建新会话
        let session = Session {
            address: address.clone(),
            connected_at: Utc::now(),
            password,
        };

        self.current_session = Some(session);

        tracing::info!("Session established with {}", address);

        // 保存到历史记录
        self.save_session(address).await?;

        Ok(())
    }

    /// 断开当前连接
    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(session) = self.current_session.take() {
            tracing::info!("Disconnecting from {}", session.address);
            // TODO: 实际的网络断开逻辑将在集成时添加
            Ok(())
        } else {
            anyhow::bail!("No active session to disconnect")
        }
    }

    /// 获取会话历史记录
    pub fn get_session_history(&self) -> &[SessionRecord] {
        &self.session_history
    }

    /// 保存会话到历史记录
    ///
    /// 如果地址已存在，更新其时间戳；否则添加新记录。
    /// 保持历史记录数量不超过最大限制。
    pub async fn save_session(&mut self, address: String) -> Result<()> {
        tracing::debug!("Saving session to history: {}", address);

        // 检查地址是否已存在
        if let Some(existing) = self.session_history.iter_mut().find(|r| r.address == address) {
            // 更新时间戳
            existing.last_connected = Utc::now();
            tracing::debug!("Updated existing session record");
        } else {
            // 添加新记录
            let record = SessionRecord::new(address);
            self.session_history.push(record);
            tracing::debug!("Added new session record");
        }

        // 按时间排序（最新的在前）
        self.session_history.sort_by(|a, b| b.last_connected.cmp(&a.last_connected));

        // 限制历史记录数量
        if self.session_history.len() > self.max_history_size {
            self.session_history.truncate(self.max_history_size);
            tracing::debug!("Truncated history to {} records", self.max_history_size);
        }

        // 持久化到文件
        self.save_history_to_file().await?;

        Ok(())
    }

    /// 加载历史记录
    pub async fn load_history(&mut self) -> Result<()> {
        tracing::info!("Loading session history from {:?}", self.storage_path);

        if !self.storage_path.exists() {
            tracing::info!("History file does not exist, starting with empty history");
            return Ok(());
        }

        let content = tokio::fs::read_to_string(&self.storage_path)
            .await
            .context("Failed to read history file")?;

        let history: Vec<SessionRecord> = serde_json::from_str(&content)
            .context("Failed to parse history file")?;

        self.session_history = history;

        tracing::info!("Loaded {} session records", self.session_history.len());

        Ok(())
    }

    /// 保存历史记录到文件
    async fn save_history_to_file(&self) -> Result<()> {
        tracing::debug!("Saving history to file: {:?}", self.storage_path);

        let content = serde_json::to_string_pretty(&self.session_history)
            .context("Failed to serialize history")?;

        tokio::fs::write(&self.storage_path, content)
            .await
            .context("Failed to write history file")?;

        tracing::debug!("History saved successfully");

        Ok(())
    }

    /// 获取当前会话
    pub fn get_current_session(&self) -> Option<&Session> {
        self.current_session.as_ref()
    }

    /// 检查是否有活动会话
    pub fn is_connected(&self) -> bool {
        self.current_session.is_some()
    }

    /// 清除所有历史记录
    pub async fn clear_history(&mut self) -> Result<()> {
        tracing::info!("Clearing session history");
        
        self.session_history.clear();
        self.save_history_to_file().await?;
        
        Ok(())
    }

    /// 删除指定地址的历史记录
    pub async fn remove_history_entry(&mut self, address: &str) -> Result<()> {
        tracing::info!("Removing history entry: {}", address);
        
        self.session_history.retain(|r| r.address != address);
        self.save_history_to_file().await?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_manager() -> (SessionManager, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path().join("test_history.json");
        let manager = SessionManager::new(storage_path);
        (manager, temp_dir)
    }

    #[tokio::test]
    async fn test_session_manager_creation() {
        let (manager, _temp_dir) = create_test_manager();
        assert!(!manager.is_connected());
        assert_eq!(manager.get_session_history().len(), 0);
    }

    #[tokio::test]
    async fn test_connect_and_disconnect() {
        let (mut manager, _temp_dir) = create_test_manager();

        // 连接
        manager.connect("192.168.1.10:8888".to_string(), None)
            .await
            .unwrap();
        
        assert!(manager.is_connected());
        assert_eq!(manager.get_current_session().unwrap().address, "192.168.1.10:8888");

        // 断开
        manager.disconnect().await.unwrap();
        assert!(!manager.is_connected());
    }

    #[tokio::test]
    async fn test_session_history() {
        let (mut manager, _temp_dir) = create_test_manager();

        // 添加多个会话
        manager.save_session("192.168.1.10:8888".to_string()).await.unwrap();
        manager.save_session("192.168.1.20:8888".to_string()).await.unwrap();
        manager.save_session("192.168.1.30:8888".to_string()).await.unwrap();

        let history = manager.get_session_history();
        assert_eq!(history.len(), 3);
    }

    #[tokio::test]
    async fn test_duplicate_address_updates_timestamp() {
        let (mut manager, _temp_dir) = create_test_manager();

        // 添加相同地址两次
        manager.save_session("192.168.1.10:8888".to_string()).await.unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        manager.save_session("192.168.1.10:8888".to_string()).await.unwrap();

        let history = manager.get_session_history();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].address, "192.168.1.10:8888");
    }

    #[tokio::test]
    async fn test_history_limit() {
        let (mut manager, _temp_dir) = create_test_manager();

        // 添加超过 10 条记录
        for i in 1..=15 {
            let address = format!("192.168.1.{}:8888", i);
            manager.save_session(address).await.unwrap();
        }

        let history = manager.get_session_history();
        assert_eq!(history.len(), 10);
    }

    #[tokio::test]
    async fn test_history_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path().join("test_history.json");

        // 创建管理器并添加历史记录
        {
            let mut manager = SessionManager::new(storage_path.clone());
            manager.save_session("192.168.1.10:8888".to_string()).await.unwrap();
            manager.save_session("192.168.1.20:8888".to_string()).await.unwrap();
        }

        // 创建新管理器并加载历史记录
        {
            let mut manager = SessionManager::new(storage_path);
            manager.load_history().await.unwrap();
            
            let history = manager.get_session_history();
            assert_eq!(history.len(), 2);
            assert!(history.iter().any(|r| r.address == "192.168.1.10:8888"));
            assert!(history.iter().any(|r| r.address == "192.168.1.20:8888"));
        }
    }

    #[tokio::test]
    async fn test_clear_history() {
        let (mut manager, _temp_dir) = create_test_manager();

        // 添加历史记录
        manager.save_session("192.168.1.10:8888".to_string()).await.unwrap();
        manager.save_session("192.168.1.20:8888".to_string()).await.unwrap();
        assert_eq!(manager.get_session_history().len(), 2);

        // 清除历史
        manager.clear_history().await.unwrap();
        assert_eq!(manager.get_session_history().len(), 0);
    }

    #[tokio::test]
    async fn test_remove_history_entry() {
        let (mut manager, _temp_dir) = create_test_manager();

        // 添加历史记录
        manager.save_session("192.168.1.10:8888".to_string()).await.unwrap();
        manager.save_session("192.168.1.20:8888".to_string()).await.unwrap();
        assert_eq!(manager.get_session_history().len(), 2);

        // 删除一条记录
        manager.remove_history_entry("192.168.1.10:8888").await.unwrap();
        
        let history = manager.get_session_history();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].address, "192.168.1.20:8888");
    }
}
