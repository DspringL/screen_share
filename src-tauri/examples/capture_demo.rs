//! 屏幕捕获演示程序
//!
//! 这个示例程序演示如何使用屏幕捕获模块捕获和编码屏幕画面。
//!
//! 运行方式：
//! ```bash
//! cargo run --example capture_demo
//! ```

use screenshare_lib::capture::{CaptureManager, QualityLevel};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    println!("=== 屏幕捕获演示程序 ===\n");

    // 创建捕获管理器
    println!("正在初始化屏幕捕获器...");
    let mut manager = CaptureManager::new()?;
    
    // 获取显示器信息
    let display_info = manager.get_display_info();
    println!("✓ 捕获器初始化成功");
    println!("  显示器: {}", display_info.name);
    println!("  分辨率: {}x{}", display_info.width, display_info.height);
    println!();

    // 配置捕获参数
    println!("配置捕获参数...");
    manager.set_capture_rate(24);
    manager.set_quality_level(QualityLevel::Balanced);
    println!("  帧率: {} fps", manager.get_capture_rate());
    println!("  画质: {:?}", manager.get_quality_level());
    println!("  帧间隔: {} ms", manager.frame_interval_ms());
    println!();

    // 启动捕获
    println!("启动屏幕捕获...");
    let (frame_tx, mut frame_rx) = tokio::sync::mpsc::channel(100);
    manager.start_capture(frame_tx).await?;
    println!("✓ 捕获已启动");
    println!();

    // 接收并统计编码帧
    println!("开始接收编码帧...");
    let mut total_raw_size = 0u64;
    let mut total_encoded_size = 0u64;
    
    for i in 1..=10 {
        if let Some(encoded_frame) = frame_rx.recv().await {
            // 估算原始帧大小（RGBA 格式）
            let raw_size = (display_info.width * display_info.height * 4) as u64;
            total_raw_size += raw_size;
            total_encoded_size += encoded_frame.data.len() as u64;
            
            let compression_ratio = raw_size as f32 / encoded_frame.data.len() as f32;
            
            println!(
                "帧 {:2}: {} KB -> {} KB (压缩比: {:.1}x), 时间戳: {}",
                i,
                raw_size / 1024,
                encoded_frame.data.len() / 1024,
                compression_ratio,
                encoded_frame.timestamp
            );
        } else {
            eprintln!("警告：帧 {} 接收失败", i);
            break;
        }
    }

    println!();
    println!("统计信息:");
    println!("  总原始大小: {} MB", total_raw_size / 1024 / 1024);
    println!("  总编码大小: {} MB", total_encoded_size / 1024 / 1024);
    println!("  平均压缩比: {:.1}x", total_raw_size as f32 / total_encoded_size as f32);
    println!();

    // 停止捕获
    println!("停止屏幕捕获...");
    manager.stop_capture().await?;
    println!("✓ 捕获已停止");
    println!();

    println!("✓ 屏幕捕获演示完成");

    Ok(())
}
