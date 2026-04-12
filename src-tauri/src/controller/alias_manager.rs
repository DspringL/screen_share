// 别名管理器 - 管理被控端别名

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 别名记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AliasRecord {
    /// 被控端 ID
    pub agent_id: String,
    /// 别名
    pub alias: String,
    /// 最后更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 别名管理器
pub struct AliasManager {
    /// 别名映射 (agent_id -> alias)
    aliases: Arc<RwLock<HashMap<String, String>>>,
    /// 存储路径
    storage_path: PathBuf,
}

impl AliasManager {
    /// 创建新的别名管理器
    ///
    /// # 参数
    ///
    /// * `storage_path` - 别名历史存储路径
    pub fn new(storage_path: PathBuf) -> Self {
        Self {
            aliases: Arc::new(RwLock::new(HashMap::new())),
            storage_path,
        }
    }

    /// 使用默认存储路径创建别名管理器
    pub fn with_default_storage() -> Result<Self> {
        let storage_path = Self::default_storage_path()?;
        Ok(Self::new(storage_path))
    }

    /// 获取默认存储路径
    fn default_storage_path() -> Result<PathBuf> {
        let mut path = dirs::data_local_dir()
            .ok_or_else(|| anyhow::anyhow!("Failed to get local data directory"))?;
        path.push("screenshare");
        path.push("aliases.json");
        Ok(path)
    }

    /// 设置别名
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    /// * `alias` - 别名
    pub async fn set_alias(&self, agent_id: String, alias: String) -> Result<()> {
        tracing::info!("Setting alias for agent {}: {}", agent_id, alias);
        
        let mut aliases = self.aliases.write().await;
        aliases.insert(agent_id, alias);
        
        // 保存到文件
        drop(aliases);
        self.save_aliases().await?;
        
        Ok(())
    }

    /// 获取别名
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    ///
    /// # 返回
    ///
    /// 返回别名，如果不存在则返回 None
    pub async fn get_alias(&self, agent_id: &str) -> Option<String> {
        let aliases = self.aliases.read().await;
        aliases.get(agent_id).cloned()
    }

    /// 移除别名
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    pub async fn remove_alias(&self, agent_id: &str) -> Result<()> {
        tracing::info!("Removing alias for agent: {}", agent_id);
        
        let mut aliases = self.aliases.write().await;
        aliases.remove(agent_id);
        
        // 保存到文件
        drop(aliases);
        self.save_aliases().await?;
        
        Ok(())
    }

    /// 获取所有别名记录
    pub async fn get_all_aliases(&self) -> Vec<AliasRecord> {
        let aliases = self.aliases.read().await;
        let now = chrono::Utc::now();
        
        aliases
            .iter()
            .map(|(agent_id, alias)| AliasRecord {
                agent_id: agent_id.clone(),
                alias: alias.clone(),
                updated_at: now,
            })
            .collect()
    }

    /// 加载别名历史
    pub async fn load_aliases(&self) -> Result<()> {
        if !self.storage_path.exists() {
            tracing::info!("Alias storage file does not exist, starting with empty aliases");
            return Ok(());
        }

        let content = tokio::fs::read_to_string(&self.storage_path).await?;
        let records: Vec<AliasRecord> = serde_json::from_str(&content)?;

        let mut aliases = self.aliases.write().await;
        for record in records {
            aliases.insert(record.agent_id, record.alias);
        }

        tracing::info!("Loaded {} aliases from storage", aliases.len());
        Ok(())
    }

    /// 保存别名历史
    async fn save_aliases(&self) -> Result<()> {
        // 确保目录存在
        if let Some(parent) = self.storage_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let aliases = self.aliases.read().await;
        let now = chrono::Utc::now();
        
        let records: Vec<AliasRecord> = aliases
            .iter()
            .map(|(agent_id, alias)| AliasRecord {
                agent_id: agent_id.clone(),
                alias: alias.clone(),
                updated_at: now,
            })
            .collect();

        let content = serde_json::to_string_pretty(&records)?;
        tokio::fs::write(&self.storage_path, content).await?;

        tracing::debug!("Saved {} aliases to storage", records.len());
        Ok(())
    }

    /// 清空所有别名
    pub async fn clear_aliases(&self) -> Result<()> {
        tracing::info!("Clearing all aliases");
        
        let mut aliases = self.aliases.write().await;
        aliases.clear();
        
        // 保存到文件
        drop(aliases);
        self.save_aliases().await?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_alias_manager_new() {
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().join("aliases.json");
        let manager = AliasManager::new(storage_path);
        
        let aliases = manager.get_all_aliases().await;
        assert_eq!(aliases.len(), 0);
    }

    #[tokio::test]
    async fn test_set_and_get_alias() {
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().join("aliases.json");
        let manager = AliasManager::new(storage_path);
        
        // 设置别名
        manager.set_alias("agent-1".to_string(), "办公室电脑".to_string()).await.unwrap();
        
        // 获取别名
        let alias = manager.get_alias("agent-1").await;
        assert_eq!(alias, Some("办公室电脑".to_string()));
        
        // 不存在的别名
        let alias = manager.get_alias("agent-2").await;
        assert_eq!(alias, None);
    }

    #[tokio::test]
    async fn test_remove_alias() {
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().join("aliases.json");
        let manager = AliasManager::new(storage_path);
        
        manager.set_alias("agent-1".to_string(), "测试".to_string()).await.unwrap();
        assert!(manager.get_alias("agent-1").await.is_some());
        
        manager.remove_alias("agent-1").await.unwrap();
        assert!(manager.get_alias("agent-1").await.is_none());
    }

    #[tokio::test]
    async fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().join("aliases.json");
        
        // 创建管理器并设置别名
        {
            let manager = AliasManager::new(storage_path.clone());
            manager.set_alias("agent-1".to_string(), "电脑1".to_string()).await.unwrap();
            manager.set_alias("agent-2".to_string(), "电脑2".to_string()).await.unwrap();
        }
        
        // 创建新管理器并加载
        {
            let manager = AliasManager::new(storage_path);
            manager.load_aliases().await.unwrap();
            
            assert_eq!(manager.get_alias("agent-1").await, Some("电脑1".to_string()));
            assert_eq!(manager.get_alias("agent-2").await, Some("电脑2".to_string()));
        }
    }

    #[tokio::test]
    async fn test_get_all_aliases() {
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().join("aliases.json");
        let manager = AliasManager::new(storage_path);
        
        manager.set_alias("agent-1".to_string(), "电脑1".to_string()).await.unwrap();
        manager.set_alias("agent-2".to_string(), "电脑2".to_string()).await.unwrap();
        
        let aliases = manager.get_all_aliases().await;
        assert_eq!(aliases.len(), 2);
    }

    #[tokio::test]
    async fn test_clear_aliases() {
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().join("aliases.json");
        let manager = AliasManager::new(storage_path);
        
        manager.set_alias("agent-1".to_string(), "电脑1".to_string()).await.unwrap();
        manager.set_alias("agent-2".to_string(), "电脑2".to_string()).await.unwrap();
        
        manager.clear_aliases().await.unwrap();
        
        let aliases = manager.get_all_aliases().await;
        assert_eq!(aliases.len(), 0);
    }
}
