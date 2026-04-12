// 配置管理模块

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 主控端配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerConfig {
    /// 服务器端口
    pub port: u16,
    /// 画质级别
    pub quality_level: String,
    /// 接受模式
    pub acceptance_mode: String,
    /// 密码保护是否启用
    pub password_enabled: bool,
    /// 密码（加密存储）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

impl Default for ControllerConfig {
    fn default() -> Self {
        Self {
            port: 8888,
            quality_level: "Balanced".to_string(),
            acceptance_mode: "Auto".to_string(),
            password_enabled: false,
            password: None,
        }
    }
}

impl ControllerConfig {
    /// 加载配置
    pub async fn load() -> Result<Self> {
        let path = Self::config_path()?;
        
        if !path.exists() {
            tracing::info!("Config file not found, using defaults");
            return Ok(Self::default());
        }

        let content = tokio::fs::read_to_string(&path).await?;
        let config: Self = serde_json::from_str(&content)?;
        
        tracing::info!("Loaded controller config from {:?}", path);
        Ok(config)
    }

    /// 保存配置
    pub async fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        
        // 确保目录存在
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let content = serde_json::to_string_pretty(self)?;
        tokio::fs::write(&path, content).await?;
        
        tracing::info!("Saved controller config to {:?}", path);
        Ok(())
    }

    /// 获取配置文件路径
    fn config_path() -> Result<PathBuf> {
        let mut path = dirs::config_local_dir()
            .ok_or_else(|| anyhow::anyhow!("Failed to get config directory"))?;
        path.push("screenshare");
        path.push("controller.json");
        Ok(path)
    }
}

/// 被控端配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// 默认连接地址
    pub default_address: Option<String>,
    /// 自动重连
    pub auto_reconnect: bool,
    /// 捕获帧率
    pub capture_fps: u32,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            default_address: None,
            auto_reconnect: false,
            capture_fps: 30,
        }
    }
}

impl AgentConfig {
    /// 加载配置
    pub async fn load() -> Result<Self> {
        let path = Self::config_path()?;
        
        if !path.exists() {
            tracing::info!("Config file not found, using defaults");
            return Ok(Self::default());
        }

        let content = tokio::fs::read_to_string(&path).await?;
        let config: Self = serde_json::from_str(&content)?;
        
        tracing::info!("Loaded agent config from {:?}", path);
        Ok(config)
    }

    /// 保存配置
    pub async fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        
        // 确保目录存在
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let content = serde_json::to_string_pretty(self)?;
        tokio::fs::write(&path, content).await?;
        
        tracing::info!("Saved agent config to {:?}", path);
        Ok(())
    }

    /// 获取配置文件路径
    fn config_path() -> Result<PathBuf> {
        let mut path = dirs::config_local_dir()
            .ok_or_else(|| anyhow::anyhow!("Failed to get config directory"))?;
        path.push("screenshare");
        path.push("agent.json");
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_controller_config_default() {
        let config = ControllerConfig::default();
        assert_eq!(config.port, 8888);
        assert_eq!(config.quality_level, "Balanced");
        assert_eq!(config.acceptance_mode, "Auto");
        assert!(!config.password_enabled);
    }

    #[tokio::test]
    async fn test_controller_config_serialization() {
        let config = ControllerConfig {
            port: 9999,
            quality_level: "Original".to_string(),
            acceptance_mode: "Manual".to_string(),
            password_enabled: true,
            password: Some("test123".to_string()),
        };

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: ControllerConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.port, 9999);
        assert_eq!(deserialized.quality_level, "Original");
        assert_eq!(deserialized.password, Some("test123".to_string()));
    }

    #[tokio::test]
    async fn test_agent_config_default() {
        let config = AgentConfig::default();
        assert_eq!(config.default_address, None);
        assert!(!config.auto_reconnect);
        assert_eq!(config.capture_fps, 30);
    }

    #[tokio::test]
    async fn test_agent_config_serialization() {
        let config = AgentConfig {
            default_address: Some("192.168.1.10:8888".to_string()),
            auto_reconnect: true,
            capture_fps: 60,
        };

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: AgentConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.default_address, Some("192.168.1.10:8888".to_string()));
        assert!(deserialized.auto_reconnect);
        assert_eq!(deserialized.capture_fps, 60);
    }
}
