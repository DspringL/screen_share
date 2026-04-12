// CLI 模式入口点 - 独立于 Tauri 的命令行工具
// 这些模块包含完整的公开 API，部分在 CLI 中未直接调用，属于预留接口
#![allow(dead_code, unused_imports)]

mod agent;
mod capture;
mod codec;
mod config;
mod controller;
mod error;
mod logging;
mod network;
mod session;

use agent::AgentManager;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "screenshare-agent-cli")]
#[command(about = "ScreenShare 被控端 CLI 模式", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// 主控端地址 (格式: IP:PORT 或 HOST:PORT)
    #[arg(short, long)]
    address: Option<String>,

    /// 连接密码
    #[arg(short, long)]
    password: Option<String>,

    /// 画质级别 [可选值: smooth, balanced, original]
    #[arg(short, long, default_value = "balanced")]
    quality: String,

    /// 配置文件路径
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// 日志级别 [可选值: error, warn, info, debug, trace]
    #[arg(short, long, default_value = "info")]
    log_level: String,

    /// 详细输出模式
    #[arg(short, long)]
    verbose: bool,

    /// JSON 格式输出
    #[arg(short, long)]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// 连接到主控端
    Connect {
        /// 主控端地址
        address: String,
        /// 连接密码
        #[arg(short, long)]
        password: Option<String>,
    },
    /// 生成示例配置文件
    GenerateConfig {
        /// 输出文件路径（默认输出到 stdout）
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // 初始化日志系统
    let log_level = if cli.verbose { "debug" } else { &cli.log_level };

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("screenshare={},info", log_level).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting ScreenShare Agent CLI v{}", env!("CARGO_PKG_VERSION"));

    match cli.command {
        Some(Commands::Connect { address, password }) => {
            run_connect(address, password).await?;
        }
        Some(Commands::GenerateConfig { output }) => {
            let sample = generate_sample_config();
            if let Some(path) = output {
                std::fs::write(&path, &sample)?;
                println!("示例配置文件已生成: {}", path.display());
            } else {
                println!("{}", sample);
            }
        }
        None => {
            // 直接连接模式（--address 参数）
            if let Some(address) = cli.address {
                run_connect(address, cli.password).await?;
            } else {
                eprintln!("错误: 请提供主控端地址（--address）或使用子命令");
                eprintln!("使用 --help 查看帮助信息");
                std::process::exit(1);
            }
        }
    }

    Ok(())
}

/// 执行连接并保持运行，直到用户按 Ctrl+C
async fn run_connect(address: String, password: Option<String>) -> anyhow::Result<()> {
    let hostname = hostname::get()
        .ok()
        .and_then(|h| h.into_string().ok())
        .unwrap_or_else(|| "cli-agent".to_string());
    let agent_id = format!("{}-cli-{}", hostname, chrono::Utc::now().timestamp());

    let mut manager = AgentManager::new(agent_id)
        .map_err(|e| anyhow::anyhow!("初始化失败: {}", e))?;
    let _ = manager.load_session_history().await;

    // 自动重连循环
    let mut retry_count = 0u32;
    loop {
        println!("[{}] 正在连接到 {}...", now(), address);
        tracing::info!("Connecting to {}... (attempt {})", address, retry_count + 1);

        match manager.connect(address.clone(), password.clone()).await {
            Ok(()) => {
                retry_count = 0;
                println!("[{}] 连接成功，屏幕共享已开始", now());
                println!("[{}] 按 Ctrl+C 断开连接", now());

                // 等待 Ctrl+C 或连接断开
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {
                        println!("\n[{}] 正在断开连接...", now());
                        let _ = manager.disconnect().await;
                        println!("[{}] 已断开连接", now());
                        return Ok(());
                    }
                    _ = wait_for_disconnect(&manager) => {
                        println!("[{}] 连接已断开，5 秒后自动重连...", now());
                        tracing::warn!("Connection lost, reconnecting in 5s...");
                        let _ = manager.disconnect().await;
                    }
                }
            }
            Err(e) => {
                retry_count += 1;
                let wait_secs = (retry_count * 2).min(30);
                eprintln!("[{}] 连接失败: {} ({}秒后重试，第{}次)", now(), e, wait_secs, retry_count);
                tracing::error!("Connection failed: {}, retry in {}s", e, wait_secs);

                // 检查是否收到 Ctrl+C
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {
                        println!("\n[{}] 已取消", now());
                        return Ok(());
                    }
                    _ = tokio::time::sleep(std::time::Duration::from_secs(wait_secs as u64)) => {}
                }
            }
        }
    }
}

/// 等待连接断开（通过检测心跳任务是否结束）
async fn wait_for_disconnect(manager: &AgentManager) {
    // 每秒检查一次连接状态
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        if !manager.is_frame_sender_running() {
            break;
        }
    }
}

/// 返回当前时间字符串
fn now() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}

fn generate_sample_config() -> String {
    r#"# ScreenShare Agent CLI 配置文件

# 主控端地址
controller_address = "192.168.1.10:8888"

# 连接密码（可选）
# password = "your_password_here"

# 画质级别：smooth, balanced, original
quality_level = "balanced"

# 日志级别：error, warn, info, debug, trace
log_level = "info"
"#
    .to_string()
}
