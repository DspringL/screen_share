// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod agent;
mod capture;
mod codec;
mod commands;
mod network;
mod session;

use agent::AgentManager;
use commands::AgentState;

fn main() {
    // 初始化日志系统
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "screenshare=debug,info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting ScreenShare application");

    // 生成唯一的 Agent ID（基于主机名和时间戳）
    let agent_id = generate_agent_id();
    tracing::info!("Agent ID: {}", agent_id);

    // 创建 AgentManager
    let manager = match AgentManager::new(agent_id) {
        Ok(m) => m,
        Err(e) => {
            tracing::error!("Failed to create AgentManager: {}", e);
            eprintln!("Failed to initialize: {}", e);
            std::process::exit(1);
        }
    };

    // 包装为共享状态
    let agent_state = AgentState {
        manager: Arc::new(Mutex::new(manager)),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(agent_state)
        .invoke_handler(tauri::generate_handler![
            commands::connect,
            commands::disconnect,
            commands::get_session_history,
            commands::clear_session_history,
            commands::get_connection_status,
        ])
        .setup(|app| {
            // 应用启动时加载会话历史
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Some(state) = app_handle.try_state::<AgentState>() {
                    let mut manager = state.manager.lock().await;
                    if let Err(e) = manager.load_session_history().await {
                        tracing::error!("Failed to load session history: {}", e);
                    } else {
                        tracing::info!("Session history loaded successfully");
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// 生成唯一的 Agent ID
///
/// 格式：hostname-timestamp
fn generate_agent_id() -> String {
    let hostname = hostname::get()
        .ok()
        .and_then(|h| h.into_string().ok())
        .unwrap_or_else(|| "unknown".to_string());

    let timestamp = chrono::Utc::now().timestamp();

    format!("{}-{}", hostname, timestamp)
}
