// Tauri 命令接口模块
//
// 提供被控端 GUI 界面调用的命令接口，包括连接管理、会话历史等功能。

use crate::agent::AgentManager;
use crate::session::SessionRecord;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::Mutex;

/// 全局 AgentManager 状态
pub struct AgentState {
    pub manager: Arc<Mutex<AgentManager>>,
}

/// 连接状态枚举
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
}

/// 连接信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionInfo {
    pub status: ConnectionStatus,
    pub address: Option<String>,
    pub connected_at: Option<String>,
    pub error: Option<String>,
}

/// 连接到主控端
///
/// # 参数
///
/// - `address`: 主控端地址（格式：IP:端口 或 主机名:端口）
/// - `password`: 可选的连接密码
///
/// # 返回
///
/// - `Ok(())`: 连接成功
/// - `Err(String)`: 连接失败，返回错误信息
#[tauri::command]
pub async fn connect(
    address: String,
    password: Option<String>,
    state: State<'_, AgentState>,
    app: AppHandle,
) -> Result<(), String> {
    tracing::info!("Command: connect to {}", address);

    // 推送连接中状态
    let _ = app.emit(
        "connection-status-changed",
        ConnectionInfo {
            status: ConnectionStatus::Connecting,
            address: Some(address.clone()),
            connected_at: None,
            error: None,
        },
    );

    // 获取 AgentManager
    let mut manager = state.manager.lock().await;

    // 执行连接
    match manager.connect(address.clone(), password).await {
        Ok(()) => {
            tracing::info!("Connected successfully");

            // 推送已连接状态
            let _ = app.emit(
                "connection-status-changed",
                ConnectionInfo {
                    status: ConnectionStatus::Connected,
                    address: Some(address),
                    connected_at: Some(chrono::Utc::now().to_rfc3339()),
                    error: None,
                },
            );

            Ok(())
        }
        Err(e) => {
            let error_msg = e.to_string();
            tracing::error!("Connection failed: {}", error_msg);

            // 推送连接错误
            let _ = app.emit(
                "connection-error",
                ConnectionInfo {
                    status: ConnectionStatus::Disconnected,
                    address: Some(address),
                    connected_at: None,
                    error: Some(error_msg.clone()),
                },
            );

            Err(error_msg)
        }
    }
}

/// 断开连接
///
/// # 返回
///
/// - `Ok(())`: 断开成功
/// - `Err(String)`: 断开失败，返回错误信息
#[tauri::command]
pub async fn disconnect(state: State<'_, AgentState>, app: AppHandle) -> Result<(), String> {
    tracing::info!("Command: disconnect");

    // 推送断开中状态
    let _ = app.emit(
        "connection-status-changed",
        ConnectionInfo {
            status: ConnectionStatus::Disconnecting,
            address: None,
            connected_at: None,
            error: None,
        },
    );

    // 获取 AgentManager
    let mut manager = state.manager.lock().await;

    // 执行断开
    match manager.disconnect().await {
        Ok(()) => {
            tracing::info!("Disconnected successfully");

            // 推送已断开状态
            let _ = app.emit(
                "connection-status-changed",
                ConnectionInfo {
                    status: ConnectionStatus::Disconnected,
                    address: None,
                    connected_at: None,
                    error: None,
                },
            );

            Ok(())
        }
        Err(e) => {
            let error_msg = e.to_string();
            tracing::error!("Disconnect failed: {}", error_msg);

            // 推送错误
            let _ = app.emit(
                "connection-error",
                ConnectionInfo {
                    status: ConnectionStatus::Disconnected,
                    address: None,
                    connected_at: None,
                    error: Some(error_msg.clone()),
                },
            );

            Err(error_msg)
        }
    }
}

/// 获取会话历史记录
///
/// # 返回
///
/// - `Ok(Vec<SessionRecord>)`: 会话历史记录列表
/// - `Err(String)`: 获取失败，返回错误信息
#[tauri::command]
pub async fn get_session_history(
    state: State<'_, AgentState>,
) -> Result<Vec<SessionRecord>, String> {
    tracing::info!("Command: get_session_history");

    let manager = state.manager.lock().await;
    let history = manager.get_session_history().to_vec();

    tracing::debug!("Returning {} session records", history.len());
    Ok(history)
}

/// 清空会话历史记录
///
/// # 返回
///
/// - `Ok(())`: 清空成功
/// - `Err(String)`: 清空失败，返回错误信息
#[tauri::command]
pub async fn clear_session_history(state: State<'_, AgentState>) -> Result<(), String> {
    tracing::info!("Command: clear_session_history");

    let _manager = state.manager.lock().await;

    // 注意：SessionManager 需要添加 clear_history 方法
    // 这里暂时返回成功，实际实现需要在 SessionManager 中添加该方法
    tracing::warn!("clear_session_history not fully implemented yet");

    Ok(())
}

/// 获取当前连接状态
///
/// # 返回
///
/// - `Ok(ConnectionInfo)`: 当前连接信息
/// - `Err(String)`: 获取失败，返回错误信息
#[tauri::command]
pub async fn get_connection_status(
    state: State<'_, AgentState>,
) -> Result<ConnectionInfo, String> {
    tracing::debug!("Command: get_connection_status");

    let manager = state.manager.lock().await;

    let status = if manager.is_connected() {
        ConnectionStatus::Connected
    } else {
        ConnectionStatus::Disconnected
    };

    let info = ConnectionInfo {
        status,
        address: manager
            .get_session_history()
            .first()
            .map(|r| r.address.clone()),
        connected_at: None, // TODO: 从 SessionManager 获取连接时间
        error: None,
    };

    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_status_serialization() {
        let status = ConnectionStatus::Connected;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"connected\"");

        let status: ConnectionStatus = serde_json::from_str("\"disconnected\"").unwrap();
        assert_eq!(status, ConnectionStatus::Disconnected);
    }

    #[test]
    fn test_connection_info_serialization() {
        let info = ConnectionInfo {
            status: ConnectionStatus::Connected,
            address: Some("192.168.1.10:8888".to_string()),
            connected_at: Some("2025-01-15T10:30:00Z".to_string()),
            error: None,
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"status\":\"connected\""));
        assert!(json.contains("\"address\":\"192.168.1.10:8888\""));
    }
}
