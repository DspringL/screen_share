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
    let mut manager = state.manager.lock().await;
    manager.clear_session_history().await.map_err(|e| e.to_string())?;
    tracing::info!("Session history cleared");
    Ok(())
}

/// 删除单条会话历史
#[tauri::command]
pub async fn remove_session_history(
    address: String,
    state: State<'_, AgentState>,
) -> Result<(), String> {
    tracing::info!("Command: remove_session_history({})", address);
    let mut manager = state.manager.lock().await;
    manager.remove_session_history_entry(&address).await.map_err(|e| e.to_string())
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

// ============================================================================
// 主控端命令接口
// ============================================================================

use crate::controller::auth_manager::AcceptanceMode;
use crate::controller::ControllerManager;
use crate::network::protocol::QualityLevel;

/// 全局 ControllerManager 状态
pub struct ControllerState {
    pub manager: Arc<Mutex<ControllerManager>>,
}

/// 主控端连接信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControllerConnectionInfo {
    pub agent_id: String,
    pub address: String,
    pub display_name: String,
    pub status: String,
    pub connected_at: String,
}

/// 启动主控端服务器
///
/// # 参数
///
/// - `port`: 服务器监听端口
///
/// # 返回
///
/// - `Ok(())`: 启动成功
/// - `Err(String)`: 启动失败，返回错误信息
#[tauri::command]
pub async fn start_server(
    port: u16,
    state: State<'_, ControllerState>,
    app: AppHandle,
) -> Result<(), String> {
    tracing::info!("Command: start_server on port {}", port);

    let manager = state.manager.lock().await;
    manager.start().await.map_err(|e| e.to_string())?;

    if let Some(mut frame_rx) = manager.take_frame_receiver().await {
        let app_handle = app.clone();
        tokio::spawn(async move {
            let mut frame_count = 0u64;
            let mut known_agents: std::collections::HashSet<String> = std::collections::HashSet::new();

            while let Some((agent_id, frame_data, is_keyframe)) = frame_rx.recv().await {
                frame_count += 1;

                // 新 agent 第一帧到达时，立即发送 agent-connected 事件
                // 确保前端 VideoCell 在关键帧到达前就已挂载
                if known_agents.insert(agent_id.clone()) {
                    tracing::info!("New agent first frame, emitting agent-connected: {}", agent_id);
                    let _ = app_handle.emit("agent-connected", &agent_id);
                }

                if frame_count == 1 || is_keyframe {
                    tracing::info!(
                        "Pushing frame to frontend: agent={}, size={}B, keyframe={}, total={}, first_bytes={:02X?}",
                        agent_id, frame_data.len(), is_keyframe, frame_count,
                        &frame_data[..frame_data.len().min(8)]
                    );
                } else if frame_count.is_multiple_of(100) {
                    tracing::debug!("Frame push progress: agent={}, total={}", agent_id, frame_count);
                }
                use base64::Engine;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&frame_data);
                let _ = app_handle.emit("frame-received", serde_json::json!({
                    "agentId": agent_id,
                    "frameData": b64,
                    "isKeyframe": is_keyframe,
                    "encoding": "h264_base64"
                }));
            }
            tracing::info!("Frame push task ended, total frames pushed: {}", frame_count);
        });
    }

    tracing::info!("Server started successfully");
    Ok(())
}

/// 停止主控端服务器
///
/// # 返回
///
/// - `Ok(())`: 停止成功
/// - `Err(String)`: 停止失败，返回错误信息
#[tauri::command]
pub async fn stop_server(state: State<'_, ControllerState>) -> Result<(), String> {
    tracing::info!("Command: stop_server");

    let manager = state.manager.lock().await;
    manager.stop().await.map_err(|e| e.to_string())?;

    tracing::info!("Server stopped successfully");
    Ok(())
}

/// 断开指定被控端
///
/// # 参数
///
/// - `agent_id`: 被控端 ID
///
/// # 返回
///
/// - `Ok(())`: 断开成功
/// - `Err(String)`: 断开失败，返回错误信息
#[tauri::command]
pub async fn disconnect_agent(
    agent_id: String,
    state: State<'_, ControllerState>,
    app: AppHandle,
) -> Result<(), String> {
    tracing::info!("Command: disconnect_agent {}", agent_id);

    let manager = state.manager.lock().await;
    manager
        .disconnect_agent(&agent_id)
        .await
        .map_err(|e| e.to_string())?;

    // 推送断开事件
    let _ = app.emit("agent-disconnected", agent_id);

    tracing::info!("Agent disconnected successfully");
    Ok(())
}

/// 设置画质级别
///
/// # 参数
///
/// - `level`: 画质级别（Smooth/Balanced/Original）
///
/// # 返回
///
/// - `Ok(())`: 设置成功
/// - `Err(String)`: 设置失败，返回错误信息
#[tauri::command]
pub async fn set_quality_level(
    level: String,
    state: State<'_, ControllerState>,
) -> Result<(), String> {
    tracing::info!("Command: set_quality_level to {}", level);

    let quality_level = match level.as_str() {
        "Smooth" => QualityLevel::Smooth,
        "Balanced" => QualityLevel::Balanced,
        "Original" => QualityLevel::Original,
        _ => return Err(format!("Invalid quality level: {}", level)),
    };

    let manager = state.manager.lock().await;
    manager
        .set_quality_level(quality_level)
        .await
        .map_err(|e| e.to_string())?;

    tracing::info!("Quality level set successfully");
    Ok(())
}

/// 设置接受模式
///
/// # 参数
///
/// - `mode`: 接受模式（Auto/Manual）
///
/// # 返回
///
/// - `Ok(())`: 设置成功
/// - `Err(String)`: 设置失败，返回错误信息
#[tauri::command]
pub async fn set_acceptance_mode(
    mode: String,
    state: State<'_, ControllerState>,
) -> Result<(), String> {
    tracing::info!("Command: set_acceptance_mode to {}", mode);

    let acceptance_mode = match mode.as_str() {
        "Auto" => AcceptanceMode::Auto,
        "Manual" => AcceptanceMode::Manual,
        _ => return Err(format!("Invalid acceptance mode: {}", mode)),
    };

    let manager = state.manager.lock().await;
    let conn_mgr = manager.get_connection_manager().await;
    conn_mgr.set_acceptance_mode(acceptance_mode).await;

    tracing::info!("Acceptance mode set successfully");
    Ok(())
}

/// 设置密码保护
///
/// # 参数
///
/// - `password`: 密码（空字符串表示禁用密码保护）
///
/// # 返回
///
/// - `Ok(())`: 设置成功
/// - `Err(String)`: 设置失败，返回错误信息
#[tauri::command]
pub async fn set_password(
    password: String,
    state: State<'_, ControllerState>,
) -> Result<(), String> {
    tracing::info!("Command: set_password");

    let pwd = if password.is_empty() {
        None
    } else {
        Some(password)
    };

    let manager = state.manager.lock().await;
    let conn_mgr = manager.get_connection_manager().await;
    conn_mgr.set_password(pwd).await;

    tracing::info!("Password set successfully");
    Ok(())
}

/// 设置被控端别名
///
/// # 参数
///
/// - `agent_id`: 被控端 ID
/// - `alias`: 别名
///
/// # 返回
///
/// - `Ok(())`: 设置成功
/// - `Err(String)`: 设置失败，返回错误信息
#[tauri::command]
pub async fn set_alias(
    agent_id: String,
    alias: String,
    state: State<'_, ControllerState>,
) -> Result<(), String> {
    tracing::info!("Command: set_alias for {} to {}", agent_id, alias);

    let manager = state.manager.lock().await;
    manager
        .set_alias(agent_id, alias)
        .await
        .map_err(|e| e.to_string())?;

    tracing::info!("Alias set successfully");
    Ok(())
}

/// 获取已连接的被控端列表
///
/// # 返回
///
/// - `Ok(Vec<ControllerConnectionInfo>)`: 连接列表
/// - `Err(String)`: 获取失败，返回错误信息
#[tauri::command]
pub async fn get_connected_agents(
    state: State<'_, ControllerState>,
) -> Result<Vec<ControllerConnectionInfo>, String> {
    tracing::debug!("Command: get_connected_agents");

    let manager = state.manager.lock().await;
    let connections = manager.get_connected_agents().await;

    let mut result = Vec::new();
    for conn in connections {
        let display_name = manager.get_display_name(&conn.agent_id).await;
        result.push(ControllerConnectionInfo {
            agent_id: conn.agent_id,
            address: conn.address,
            display_name,
            status: format!("{:?}", conn.status),
            connected_at: conn.connected_at.to_rfc3339(),
        });
    }

    Ok(result)
}

/// 接受待处理的连接请求
///
/// # 参数
///
/// - `agent_id`: 被控端 ID
///
/// # 返回
///
/// - `Ok(())`: 接受成功
/// - `Err(String)`: 接受失败，返回错误信息
#[tauri::command]
pub async fn accept_pending_request(
    agent_id: String,
    state: State<'_, ControllerState>,
    app: AppHandle,
) -> Result<(), String> {
    tracing::info!("Command: accept_pending_request for {}", agent_id);

    let manager = state.manager.lock().await;
    let conn_mgr = manager.get_connection_manager().await;
    conn_mgr
        .accept_pending_request(&agent_id)
        .await
        .map_err(|e| e.to_string())?;

    // 推送连接事件
    let _ = app.emit("agent-connected", agent_id);

    tracing::info!("Pending request accepted");
    Ok(())
}

/// 拒绝待处理的连接请求
///
/// # 参数
///
/// - `agent_id`: 被控端 ID
/// - `reason`: 拒绝原因
///
/// # 返回
///
/// - `Ok(())`: 拒绝成功
/// - `Err(String)`: 拒绝失败，返回错误信息
#[tauri::command]
pub async fn reject_pending_request(
    agent_id: String,
    reason: String,
    state: State<'_, ControllerState>,
) -> Result<(), String> {
    tracing::info!("Command: reject_pending_request for {}", agent_id);

    let manager = state.manager.lock().await;
    let conn_mgr = manager.get_connection_manager().await;
    conn_mgr
        .reject_pending_request(&agent_id, reason)
        .await
        .map_err(|e| e.to_string())?;

    tracing::info!("Pending request rejected");
    Ok(())
}


// ============================================================================
// 配置管理命令
// ============================================================================

use crate::config::{AgentConfig, ControllerConfig};

/// 加载主控端配置
#[tauri::command]
pub async fn load_controller_config() -> Result<ControllerConfig, String> {
    tracing::info!("Command: load_controller_config");
    
    ControllerConfig::load()
        .await
        .map_err(|e| e.to_string())
}

/// 保存主控端配置
#[tauri::command]
pub async fn save_controller_config(config: ControllerConfig) -> Result<(), String> {
    tracing::info!("Command: save_controller_config");
    
    config.save().await.map_err(|e| e.to_string())
}

/// 加载被控端配置
#[tauri::command]
pub async fn load_agent_config() -> Result<AgentConfig, String> {
    tracing::info!("Command: load_agent_config");
    
    AgentConfig::load()
        .await
        .map_err(|e| e.to_string())
}

/// 保存被控端配置
#[tauri::command]
pub async fn save_agent_config(config: AgentConfig) -> Result<(), String> {
    tracing::info!("Command: save_agent_config");
    
    config.save().await.map_err(|e| e.to_string())
}

/// 保存日志内容到文件（桌面）
#[tauri::command]
pub async fn save_log_file(content: String, role: Option<String>) -> Result<String, String> {
    let desktop = dirs::desktop_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    
    let role_str = role.as_deref().unwrap_or("app");
    let filename = format!(
        "screenshare-{}-{}.txt",
        role_str,
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    );
    let path = desktop.join(&filename);
    
    tokio::fs::write(&path, content)
        .await
        .map_err(|e| e.to_string())?;
    
    tracing::info!("Log saved to: {:?}", path);
    Ok(path.to_string_lossy().to_string())
}

/// 切换开发者工具（仅开发模式）
#[tauri::command]
pub fn toggle_devtools(#[allow(unused_variables)] app: AppHandle) {
    #[cfg(debug_assertions)]
    {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("main") {
            if window.is_devtools_open() {
                window.close_devtools();
            } else {
                window.open_devtools();
            }
        }
    }
}

/// 设置被控端模拟画面模式（仅调试用）
/// - mock=true: 推送带实时时间的测试图像
/// - mock=false: 恢复真实屏幕捕获
#[tauri::command]
pub async fn set_mock_capture(
    mock: bool,
    state: State<'_, AgentState>,
) -> Result<(), String> {
    tracing::info!("Command: set_mock_capture({})", mock);
    let manager = state.manager.lock().await;
    manager.set_mock_capture(mock);
    Ok(())
}

/// 获取本机第一张物理网卡的 IPv4 地址
///
/// 过滤规则：
/// - 排除 loopback（127.x.x.x）
/// - 排除虚拟网卡（名称含 vmnet/vbox/docker/br-/virbr/utun/awdl/llw/anpi）
/// - 取第一个符合条件的 IPv4 地址
#[tauri::command]
pub fn get_local_ip() -> String {
    use std::net::IpAddr;

    // 虚拟/隧道网卡名称关键词（小写匹配）
    let virtual_keywords = ["vmnet", "vbox", "docker", "br-", "virbr", "utun", "awdl", "llw", "anpi", "lo"];

    if let Ok(interfaces) = local_ip_address::list_afinet_netifas() {
        for (name, addr) in &interfaces {
            let name_lower = name.to_lowercase();
            // 跳过虚拟/隧道网卡
            if virtual_keywords.iter().any(|kw| name_lower.contains(kw)) {
                continue;
            }
            // 只取 IPv4，排除 loopback
            if let IpAddr::V4(ipv4) = addr {
                if !ipv4.is_loopback() {
                    tracing::info!("本机 IP: {} (网卡: {})", ipv4, name);
                    return ipv4.to_string();
                }
            }
        }
    }

    // 降级：返回 127.0.0.1
    tracing::warn!("未找到物理网卡 IP，降级使用 127.0.0.1");
    "127.0.0.1".to_string()
}

/// 调整窗口大小并设置是否可调整
#[tauri::command]
pub async fn set_window_size(
    app: AppHandle,
    width: u32,
    height: u32,
    min_width: u32,
    min_height: u32,
    resizable: bool,
) -> Result<(), String> {
    use tauri::{LogicalSize, Manager};

    let window = app
        .get_webview_window("main")
        .ok_or("找不到主窗口")?;

    // 先解除 resizable 限制
    window.set_resizable(true).map_err(|e| e.to_string())?;

    if resizable {
        // 功能页：清除 max 限制，设置 min 和目标尺寸
        window.set_max_size::<LogicalSize<u32>>(None).map_err(|e| e.to_string())?;
        window.set_min_size(Some(LogicalSize::new(min_width, min_height))).map_err(|e| e.to_string())?;
        window.set_size(LogicalSize::new(width, height)).map_err(|e| e.to_string())?;
    } else {
        // 首页：锁定尺寸
        window.set_size(LogicalSize::new(width, height)).map_err(|e| e.to_string())?;
        window.set_min_size(Some(LogicalSize::new(min_width, min_height))).map_err(|e| e.to_string())?;
        window.set_max_size(Some(LogicalSize::new(width, height))).map_err(|e| e.to_string())?;
        window.set_resizable(false).map_err(|e| e.to_string())?;
    }

    window.center().map_err(|e| e.to_string())?;
    Ok(())
}
