// Tauri 命令接口的集成测试
//
// 注意：这些测试需要在 Tauri 应用上下文中运行

#[cfg(test)]
mod tests {
    use crate::agent::AgentManager;
    use crate::commands::{AgentState, ConnectionStatus};
    use std::sync::Arc;
    use tokio::sync::Mutex;

    #[tokio::test]
    async fn test_agent_state_creation() {
        let agent_id = "test-agent-001".to_string();
        let manager = AgentManager::new(agent_id).unwrap();
        let state = AgentState {
            manager: Arc::new(Mutex::new(manager)),
        };

        let manager = state.manager.lock().await;
        assert!(!manager.is_connected());
    }

    #[test]
    fn test_connection_status_values() {
        // 测试所有状态值
        let statuses = vec![
            ConnectionStatus::Disconnected,
            ConnectionStatus::Connecting,
            ConnectionStatus::Connected,
            ConnectionStatus::Disconnecting,
        ];

        for status in statuses {
            let json = serde_json::to_string(&status).unwrap();
            let parsed: ConnectionStatus = serde_json::from_str(&json).unwrap();
            assert_eq!(status, parsed);
        }
    }

    #[tokio::test]
    async fn test_get_session_history_empty() {
        let agent_id = "test-agent-002".to_string();
        let manager = AgentManager::new(agent_id).unwrap();
        let state = AgentState {
            manager: Arc::new(Mutex::new(manager)),
        };

        let manager = state.manager.lock().await;
        let history = manager.get_session_history();
        assert_eq!(history.len(), 0);
    }
}
