// 认证管理器 - 管理连接认证和授权

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 接受模式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AcceptanceMode {
    /// 自动接受所有连接
    Auto,
    /// 手动确认每个连接
    Manual,
}

/// 连接请求信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionRequest {
    /// 被控端 ID
    pub agent_id: String,
    /// 连接地址
    pub address: String,
    /// 提供的密码（如果有）
    pub password: Option<String>,
    /// 请求时间
    pub requested_at: chrono::DateTime<chrono::Utc>,
}

/// 认证结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthResult {
    /// 接受连接
    Accept,
    /// 拒绝连接
    Reject(String),
    /// 等待手动确认
    Pending,
}

/// 认证管理器
pub struct AuthManager {
    /// 接受模式
    acceptance_mode: Arc<RwLock<AcceptanceMode>>,
    /// 密码保护（None 表示无密码）
    password: Arc<RwLock<Option<String>>>,
    /// 待处理的连接请求 (agent_id -> ConnectionRequest)
    pending_requests: Arc<RwLock<HashMap<String, ConnectionRequest>>>,
}

impl AuthManager {
    /// 创建新的认证管理器
    pub fn new() -> Self {
        Self {
            acceptance_mode: Arc::new(RwLock::new(AcceptanceMode::Auto)),
            password: Arc::new(RwLock::new(None)),
            pending_requests: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 设置接受模式
    ///
    /// # 参数
    ///
    /// * `mode` - 接受模式（自动/手动）
    pub async fn set_acceptance_mode(&self, mode: AcceptanceMode) {
        let mut acceptance_mode = self.acceptance_mode.write().await;
        *acceptance_mode = mode;
        tracing::info!("Acceptance mode set to: {:?}", mode);
    }

    /// 获取接受模式
    pub async fn get_acceptance_mode(&self) -> AcceptanceMode {
        let mode = self.acceptance_mode.read().await;
        *mode
    }

    /// 设置密码保护
    ///
    /// # 参数
    ///
    /// * `password` - 密码（None 表示禁用密码保护）
    pub async fn set_password(&self, password: Option<String>) {
        let mut pwd = self.password.write().await;
        *pwd = password;
        
        if pwd.is_some() {
            tracing::info!("Password protection enabled");
        } else {
            tracing::info!("Password protection disabled");
        }
    }

    /// 验证连接请求
    ///
    /// # 参数
    ///
    /// * `request` - 连接请求信息
    ///
    /// # 返回
    ///
    /// 返回认证结果（接受/拒绝/待处理）
    pub async fn verify_connection(&self, request: ConnectionRequest) -> AuthResult {
        tracing::info!("Verifying connection from agent: {}", request.agent_id);

        // 1. 检查密码
        let password = self.password.read().await;
        if let Some(required_pwd) = password.as_ref() {
            match &request.password {
                Some(provided_pwd) if provided_pwd == required_pwd => {
                    tracing::debug!("Password verification passed");
                }
                Some(_) => {
                    tracing::warn!("Password verification failed for agent: {}", request.agent_id);
                    return AuthResult::Reject("密码错误".to_string());
                }
                None => {
                    tracing::warn!("Password required but not provided by agent: {}", request.agent_id);
                    return AuthResult::Reject("需要密码".to_string());
                }
            }
        }
        drop(password);

        // 2. 检查接受模式
        let mode = self.acceptance_mode.read().await;
        match *mode {
            AcceptanceMode::Auto => {
                tracing::info!("Auto-accepting connection from agent: {}", request.agent_id);
                AuthResult::Accept
            }
            AcceptanceMode::Manual => {
                tracing::info!("Manual confirmation required for agent: {}", request.agent_id);
                
                // 添加到待处理列表
                let mut pending = self.pending_requests.write().await;
                pending.insert(request.agent_id.clone(), request);
                
                AuthResult::Pending
            }
        }
    }

    /// 手动接受连接请求
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    pub async fn accept_request(&self, agent_id: &str) -> Result<()> {
        let mut pending = self.pending_requests.write().await;
        
        if pending.remove(agent_id).is_some() {
            tracing::info!("Manually accepted connection from agent: {}", agent_id);
            Ok(())
        } else {
            Err(anyhow!("No pending request from agent: {}", agent_id))
        }
    }

    /// 手动拒绝连接请求
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    /// * `reason` - 拒绝原因
    pub async fn reject_request(&self, agent_id: &str, reason: String) -> Result<()> {
        let mut pending = self.pending_requests.write().await;
        
        if pending.remove(agent_id).is_some() {
            tracing::info!("Manually rejected connection from agent: {} (reason: {})", agent_id, reason);
            Ok(())
        } else {
            Err(anyhow!("No pending request from agent: {}", agent_id))
        }
    }

    /// 获取待处理的连接请求列表
    pub async fn get_pending_requests(&self) -> Vec<ConnectionRequest> {
        let pending = self.pending_requests.read().await;
        pending.values().cloned().collect()
    }

    /// 清除待处理的连接请求
    ///
    /// # 参数
    ///
    /// * `agent_id` - 被控端 ID
    pub async fn clear_pending_request(&self, agent_id: &str) {
        let mut pending = self.pending_requests.write().await;
        pending.remove(agent_id);
    }
}

impl Default for AuthManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_auth_manager_new() {
        let manager = AuthManager::new();
        assert_eq!(manager.get_acceptance_mode().await, AcceptanceMode::Auto);
    }

    #[tokio::test]
    async fn test_set_acceptance_mode() {
        let manager = AuthManager::new();
        
        manager.set_acceptance_mode(AcceptanceMode::Manual).await;
        assert_eq!(manager.get_acceptance_mode().await, AcceptanceMode::Manual);
        
        manager.set_acceptance_mode(AcceptanceMode::Auto).await;
        assert_eq!(manager.get_acceptance_mode().await, AcceptanceMode::Auto);
    }

    #[tokio::test]
    async fn test_password_protection() {
        let manager = AuthManager::new();
        
        // 设置密码
        manager.set_password(Some("test123".to_string())).await;
        
        // 正确密码
        let request = ConnectionRequest {
            agent_id: "agent-1".to_string(),
            address: "192.168.1.100".to_string(),
            password: Some("test123".to_string()),
            requested_at: chrono::Utc::now(),
        };
        let result = manager.verify_connection(request).await;
        assert_eq!(result, AuthResult::Accept);
        
        // 错误密码
        let request = ConnectionRequest {
            agent_id: "agent-2".to_string(),
            address: "192.168.1.101".to_string(),
            password: Some("wrong".to_string()),
            requested_at: chrono::Utc::now(),
        };
        let result = manager.verify_connection(request).await;
        assert!(matches!(result, AuthResult::Reject(_)));
        
        // 无密码
        let request = ConnectionRequest {
            agent_id: "agent-3".to_string(),
            address: "192.168.1.102".to_string(),
            password: None,
            requested_at: chrono::Utc::now(),
        };
        let result = manager.verify_connection(request).await;
        assert!(matches!(result, AuthResult::Reject(_)));
    }

    #[tokio::test]
    async fn test_manual_mode() {
        let manager = AuthManager::new();
        manager.set_acceptance_mode(AcceptanceMode::Manual).await;
        
        // 连接请求应该进入待处理状态
        let request = ConnectionRequest {
            agent_id: "agent-1".to_string(),
            address: "192.168.1.100".to_string(),
            password: None,
            requested_at: chrono::Utc::now(),
        };
        let result = manager.verify_connection(request).await;
        assert_eq!(result, AuthResult::Pending);
        
        // 检查待处理列表
        let pending = manager.get_pending_requests().await;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].agent_id, "agent-1");
        
        // 手动接受
        manager.accept_request("agent-1").await.unwrap();
        let pending = manager.get_pending_requests().await;
        assert_eq!(pending.len(), 0);
    }

    #[tokio::test]
    async fn test_manual_reject() {
        let manager = AuthManager::new();
        manager.set_acceptance_mode(AcceptanceMode::Manual).await;
        
        let request = ConnectionRequest {
            agent_id: "agent-1".to_string(),
            address: "192.168.1.100".to_string(),
            password: None,
            requested_at: chrono::Utc::now(),
        };
        manager.verify_connection(request).await;
        
        // 手动拒绝
        manager.reject_request("agent-1", "不允许连接".to_string()).await.unwrap();
        let pending = manager.get_pending_requests().await;
        assert_eq!(pending.len(), 0);
    }
}
