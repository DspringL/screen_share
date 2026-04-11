// ConnectionManager 集成测试

use screenshare_lib::ConnectionManager;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_connection_manager_start_stop() {
    // 创建连接管理器
    let mut manager = ConnectionManager::new(18888);

    // 启动服务器
    let result = manager.start().await;
    assert!(result.is_ok(), "Failed to start server: {:?}", result.err());

    // 等待一小段时间确保服务器启动
    sleep(Duration::from_millis(100)).await;

    // 验证没有连接的被控端
    let agents = manager.get_connected_agents().await;
    assert_eq!(agents.len(), 0, "Should have no connected agents initially");

    // 停止服务器
    let result = manager.stop().await;
    assert!(result.is_ok(), "Failed to stop server: {:?}", result.err());
}

#[tokio::test]
async fn test_connection_manager_multiple_instances() {
    // 测试可以创建多个管理器实例（使用不同端口）
    let mut manager1 = ConnectionManager::new(18889);
    let mut manager2 = ConnectionManager::new(18890);

    // 启动两个服务器
    assert!(manager1.start().await.is_ok());
    assert!(manager2.start().await.is_ok());

    sleep(Duration::from_millis(100)).await;

    // 停止两个服务器
    assert!(manager1.stop().await.is_ok());
    assert!(manager2.stop().await.is_ok());
}

#[tokio::test]
async fn test_connection_manager_disconnect_nonexistent_agent() {
    let mut manager = ConnectionManager::new(18891);
    manager.start().await.unwrap();

    // 尝试断开不存在的被控端
    let result = manager.disconnect_agent("nonexistent-agent").await;
    assert!(result.is_err(), "Should fail to disconnect nonexistent agent");

    manager.stop().await.unwrap();
}
