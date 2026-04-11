// WebSocket 传输层集成测试

use screenshare_lib::network::protocol::{Message, QualityLevel};
use screenshare_lib::network::{NetworkClient, NetworkServer};
use std::time::Duration;
use tokio::time::sleep;

/// 测试基本的连接建立和断开
#[tokio::test]
async fn test_basic_connection() {
    // 初始化日志
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    // 启动服务器
    let mut server = NetworkServer::new(18888);
    server.start().await.expect("Failed to start server");

    // 等待服务器启动
    sleep(Duration::from_millis(100)).await;

    // 创建客户端并连接
    let mut client = NetworkClient::new("test-agent-1".to_string());
    let result = client.connect("127.0.0.1:18888", None).await;
    assert!(result.is_ok(), "Client should connect successfully");

    // 等待连接建立
    sleep(Duration::from_millis(100)).await;

    // 验证服务器端有连接
    let agents = server.get_connected_agents().await;
    assert_eq!(agents.len(), 1, "Server should have 1 connected agent");
    assert_eq!(agents[0], "test-agent-1");

    // 断开客户端
    client.disconnect().await.expect("Failed to disconnect");

    // 等待断开完成
    sleep(Duration::from_millis(100)).await;

    // 停止服务器
    server.stop().await.expect("Failed to stop server");
}

/// 测试密码认证（当前实现自动接受，未来需要实现密码验证）
#[tokio::test]
async fn test_connection_with_password() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    let mut server = NetworkServer::new(18889);
    server.start().await.expect("Failed to start server");
    sleep(Duration::from_millis(100)).await;

    let mut client = NetworkClient::new("test-agent-2".to_string());
    let result = client
        .connect("127.0.0.1:18889", Some("password123".to_string()))
        .await;
    
    // 当前实现自动接受所有连接
    assert!(result.is_ok(), "Client should connect with password");

    client.disconnect().await.expect("Failed to disconnect");
    sleep(Duration::from_millis(100)).await;
    server.stop().await.expect("Failed to stop server");
}

/// 测试多个客户端同时连接
#[tokio::test]
async fn test_multiple_clients() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    let mut server = NetworkServer::new(18890);
    server.start().await.expect("Failed to start server");
    sleep(Duration::from_millis(100)).await;

    // 连接多个客户端
    let mut client1 = NetworkClient::new("agent-1".to_string());
    let mut client2 = NetworkClient::new("agent-2".to_string());
    let mut client3 = NetworkClient::new("agent-3".to_string());

    client1
        .connect("127.0.0.1:18890", None)
        .await
        .expect("Client 1 failed to connect");
    client2
        .connect("127.0.0.1:18890", None)
        .await
        .expect("Client 2 failed to connect");
    client3
        .connect("127.0.0.1:18890", None)
        .await
        .expect("Client 3 failed to connect");

    sleep(Duration::from_millis(200)).await;

    // 验证所有客户端都已连接
    let agents = server.get_connected_agents().await;
    assert_eq!(agents.len(), 3, "Server should have 3 connected agents");

    // 断开所有客户端
    client1.disconnect().await.expect("Failed to disconnect");
    client2.disconnect().await.expect("Failed to disconnect");
    client3.disconnect().await.expect("Failed to disconnect");

    sleep(Duration::from_millis(200)).await;
    server.stop().await.expect("Failed to stop server");
}

/// 测试帧数据发送
#[tokio::test]
async fn test_frame_data_transmission() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    let mut server = NetworkServer::new(18891);
    let mut message_rx = server
        .take_message_receiver()
        .expect("Failed to get message receiver");
    server.start().await.expect("Failed to start server");
    sleep(Duration::from_millis(100)).await;

    let mut client = NetworkClient::new("test-agent-frame".to_string());
    client
        .connect("127.0.0.1:18891", None)
        .await
        .expect("Failed to connect");

    sleep(Duration::from_millis(100)).await;

    // 发送帧数据
    let frame_data = vec![1, 2, 3, 4, 5];
    client
        .send_frame(1, 1000, frame_data.clone())
        .await
        .expect("Failed to send frame");

    // 接收消息
    let (agent_id, message) = tokio::time::timeout(Duration::from_secs(2), message_rx.recv())
        .await
        .expect("Timeout waiting for message")
        .expect("Failed to receive message");

    assert_eq!(agent_id, "test-agent-frame");
    match message {
        Message::FrameData {
            agent_id,
            sequence,
            timestamp,
            data,
        } => {
            assert_eq!(agent_id, "test-agent-frame");
            assert_eq!(sequence, 1);
            assert_eq!(timestamp, 1000);
            assert_eq!(data, frame_data);
        }
        _ => panic!("Expected FrameData message"),
    }

    client.disconnect().await.expect("Failed to disconnect");
    sleep(Duration::from_millis(100)).await;
    server.stop().await.expect("Failed to stop server");
}

/// 测试服务器向客户端发送消息
#[tokio::test]
async fn test_server_send_message() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    let mut server = NetworkServer::new(18892);
    server.start().await.expect("Failed to start server");
    sleep(Duration::from_millis(100)).await;

    let mut client = NetworkClient::new("test-agent-quality".to_string());
    client
        .connect("127.0.0.1:18892", None)
        .await
        .expect("Failed to connect");

    sleep(Duration::from_millis(100)).await;

    // 服务器发送画质设置消息
    let quality_msg = Message::SetQualityLevel {
        level: QualityLevel::Smooth,
    };
    server
        .send_message("test-agent-quality", &quality_msg)
        .await
        .expect("Failed to send message");

    // 注意：客户端需要实现接收消息的逻辑才能验证
    // 这里只验证发送不会出错

    sleep(Duration::from_millis(100)).await;

    client.disconnect().await.expect("Failed to disconnect");
    sleep(Duration::from_millis(100)).await;
    server.stop().await.expect("Failed to stop server");
}

/// 测试服务器断开客户端
#[tokio::test]
async fn test_server_disconnect_agent() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    let mut server = NetworkServer::new(18893);
    server.start().await.expect("Failed to start server");
    sleep(Duration::from_millis(100)).await;

    let mut client = NetworkClient::new("test-agent-disconnect".to_string());
    client
        .connect("127.0.0.1:18893", None)
        .await
        .expect("Failed to connect");

    sleep(Duration::from_millis(100)).await;

    // 验证客户端已连接
    let agents = server.get_connected_agents().await;
    assert_eq!(agents.len(), 1);

    // 服务器断开客户端
    server
        .disconnect_agent("test-agent-disconnect")
        .await
        .expect("Failed to disconnect agent");

    sleep(Duration::from_millis(200)).await;

    // 验证客户端已断开
    let agents = server.get_connected_agents().await;
    assert_eq!(agents.len(), 0, "Agent should be disconnected");

    // 清理
    let _ = client.disconnect().await;
    server.stop().await.expect("Failed to stop server");
}

/// 测试广播消息
#[tokio::test]
async fn test_broadcast_message() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .try_init();

    let mut server = NetworkServer::new(18894);
    server.start().await.expect("Failed to start server");
    sleep(Duration::from_millis(100)).await;

    // 连接多个客户端
    let mut client1 = NetworkClient::new("agent-broadcast-1".to_string());
    let mut client2 = NetworkClient::new("agent-broadcast-2".to_string());

    client1
        .connect("127.0.0.1:18894", None)
        .await
        .expect("Failed to connect");
    client2
        .connect("127.0.0.1:18894", None)
        .await
        .expect("Failed to connect");

    sleep(Duration::from_millis(100)).await;

    // 广播画质设置消息
    let quality_msg = Message::SetQualityLevel {
        level: QualityLevel::Balanced,
    };
    server
        .broadcast_message(&quality_msg)
        .await
        .expect("Failed to broadcast message");

    sleep(Duration::from_millis(100)).await;

    // 清理
    client1.disconnect().await.expect("Failed to disconnect");
    client2.disconnect().await.expect("Failed to disconnect");
    sleep(Duration::from_millis(100)).await;
    server.stop().await.expect("Failed to stop server");
}
