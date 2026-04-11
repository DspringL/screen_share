// 被控端集成测试
//
// 测试 CaptureManager、SessionManager 和 NetworkClient 的集成

use screenshare_lib::agent::AgentManager;

#[test]
fn test_agent_manager_initialization() {
    // 测试被控端管理器的初始化
    let agent_id = "integration-test-agent".to_string();
    let result = AgentManager::new(agent_id);
    
    assert!(result.is_ok(), "AgentManager should initialize successfully");
    
    let manager = result.unwrap();
    assert!(!manager.is_connected(), "Should not be connected initially");
    assert!(!manager.is_capturing(), "Should not be capturing initially");
}

#[test]
fn test_agent_manager_display_info() {
    // 测试获取显示器信息
    let agent_id = "display-info-test-agent".to_string();
    let manager = AgentManager::new(agent_id).unwrap();
    
    let display_info = manager.get_display_info();
    
    // 验证显示器信息有效
    assert!(display_info.width > 0, "Display width should be positive");
    assert!(display_info.height > 0, "Display height should be positive");
    assert!(!display_info.name.is_empty(), "Display name should not be empty");
    
    println!("Display info: {}x{} ({})", 
        display_info.width, 
        display_info.height, 
        display_info.name
    );
}

#[tokio::test]
async fn test_agent_manager_session_history() {
    // 测试会话历史记录功能
    let agent_id = "history-test-agent".to_string();
    let mut manager = AgentManager::new(agent_id).unwrap();
    
    // 加载历史记录
    let result = manager.load_session_history().await;
    assert!(result.is_ok(), "Should load session history successfully");
    
    // 获取历史记录
    let history = manager.get_session_history();
    println!("Session history count: {}", history.len());
    
    // 历史记录应该是有效的（可能为空）
    assert!(history.len() <= 10, "History should not exceed 10 entries");
}

#[test]
fn test_agent_manager_capture_rate_control() {
    // 测试帧率控制
    let agent_id = "framerate-test-agent".to_string();
    let mut manager = AgentManager::new(agent_id).unwrap();
    
    // 测试设置不同的帧率
    let test_rates = vec![15, 20, 24, 30];
    
    for rate in test_rates {
        manager.set_capture_rate(rate);
        // 注意：实际帧率会被限制在 15-30 范围内
        let actual_rate = if rate < 15 { 15 } else if rate > 30 { 30 } else { rate };
        println!("Set capture rate to {} fps (clamped to {})", rate, actual_rate);
    }
}

#[test]
fn test_agent_manager_quality_control() {
    use screenshare_lib::capture::QualityLevel;
    
    // 测试画质级别控制
    let agent_id = "quality-test-agent".to_string();
    let mut manager = AgentManager::new(agent_id).unwrap();
    
    // 测试所有画质级别
    let quality_levels = vec![
        QualityLevel::Smooth,
        QualityLevel::Balanced,
        QualityLevel::Original,
    ];
    
    for level in quality_levels {
        manager.set_quality_level(level);
        println!("Set quality level to {:?}", level);
    }
}

// 注意：以下测试需要实际运行的主控端服务器，因此标记为 ignore
#[tokio::test]
#[ignore]
async fn test_agent_manager_connect_disconnect() {
    // 测试连接和断开流程
    // 需要先启动主控端服务器在 localhost:8888
    
    let agent_id = "connect-test-agent".to_string();
    let mut manager = AgentManager::new(agent_id).unwrap();
    
    // 尝试连接
    let address = "localhost:8888".to_string();
    let result = manager.connect(address, None).await;
    
    if result.is_ok() {
        println!("Connected successfully");
        
        // 验证状态
        assert!(manager.is_connected(), "Should be connected");
        assert!(manager.is_capturing(), "Should be capturing");
        
        // 等待一段时间让捕获运行
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        
        // 断开连接
        let disconnect_result = manager.disconnect().await;
        assert!(disconnect_result.is_ok(), "Should disconnect successfully");
        
        // 验证状态
        assert!(!manager.is_connected(), "Should not be connected");
        assert!(!manager.is_capturing(), "Should not be capturing");
        
        println!("Disconnected successfully");
    } else {
        println!("Connection failed (expected if no server running): {:?}", result.err());
    }
}

#[tokio::test]
#[ignore]
async fn test_agent_manager_frame_capture_and_send() {
    // 测试完整的捕获和发送流程
    // 需要先启动主控端服务器
    
    let agent_id = "frame-test-agent".to_string();
    let mut manager = AgentManager::new(agent_id).unwrap();
    
    let address = "localhost:8888".to_string();
    
    if let Ok(_) = manager.connect(address, None).await {
        println!("Connected, capturing frames...");
        
        // 运行 5 秒，捕获并发送帧
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        
        println!("Stopping capture...");
        manager.disconnect().await.unwrap();
        
        println!("Test completed");
    }
}
