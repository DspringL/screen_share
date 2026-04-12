// 网络通信模块

pub mod protocol;

use anyhow::{anyhow, Result};
use futures_util::{SinkExt, StreamExt};
use protocol::{Message, Packet};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Mutex, RwLock};
use tokio::time::{interval, timeout};
use tokio_tungstenite::{
    accept_async, connect_async, tungstenite::protocol::Message as WsMessage, MaybeTlsStream,
    WebSocketStream,
};

/// 心跳间隔（秒）
const HEARTBEAT_INTERVAL_SECS: u64 = 30;
/// 心跳超时（秒）
const HEARTBEAT_TIMEOUT_SECS: u64 = 60;

/// WebSocket 连接包装器（客户端）
type WsClientStream = WebSocketStream<MaybeTlsStream<TcpStream>>;
/// WebSocket 连接包装器（服务器端）
type WsServerStream = WebSocketStream<TcpStream>;

/// 网络客户端（被控端使用）
pub struct NetworkClient {
    ws_stream: Option<WsClientStream>,
    agent_id: String,
    heartbeat_handle: Option<tokio::task::JoinHandle<()>>,
    shutdown_tx: Option<mpsc::Sender<()>>,
}

impl NetworkClient {
    /// 创建新的网络客户端
    pub fn new(agent_id: String) -> Self {
        Self {
            ws_stream: None,
            agent_id,
            heartbeat_handle: None,
            shutdown_tx: None,
        }
    }

    /// 连接到主控端
    pub async fn connect(&mut self, address: &str, password: Option<String>) -> Result<()> {
        tracing::info!("Connecting to {}", address);

        // 构建 WebSocket URL
        let url = if address.starts_with("ws://") || address.starts_with("wss://") {
            address.to_string()
        } else {
            format!("ws://{}", address)
        };

        // 建立 WebSocket 连接
        let (ws_stream, _) = connect_async(&url)
            .await
            .map_err(|e| anyhow!("Failed to connect: {}", e))?;

        self.ws_stream = Some(ws_stream);
        tracing::info!("WebSocket connection established");

        // 发送连接请求
        let request = Message::ConnectionRequest {
            agent_id: self.agent_id.clone(),
            password,
        };
        self.send_message(&request).await?;

        // 等待连接响应
        let response = self.receive_message().await?;
        match response {
            Message::ConnectionResponse { accepted, reason } => {
                if accepted {
                    tracing::info!("Connection accepted by controller");
                    // 启动心跳机制
                    self.start_heartbeat();
                    Ok(())
                } else {
                    let reason = reason.unwrap_or_else(|| "Unknown reason".to_string());
                    Err(anyhow!("Connection rejected: {}", reason))
                }
            }
            _ => Err(anyhow!("Unexpected response message")),
        }
    }

    /// 断开连接
    pub async fn disconnect(&mut self) -> Result<()> {
        tracing::info!("Disconnecting");

        // 停止心跳
        self.stop_heartbeat().await;

        // 发送断开消息
        if self.ws_stream.is_some() {
            let disconnect_msg = Message::Disconnect {
                reason: "Client disconnect".to_string(),
            };
            let _ = self.send_message(&disconnect_msg).await;

            // 关闭 WebSocket 连接
            if let Some(mut stream) = self.ws_stream.take() {
                let _ = stream.close(None).await;
            }
        }

        Ok(())
    }

    /// 发送帧数据
    pub async fn send_frame(&mut self, sequence: u64, timestamp: u64, data: Vec<u8>, is_keyframe: bool) -> Result<()> {
        let message = Message::FrameData {
            agent_id: self.agent_id.clone(),
            sequence,
            timestamp,
            is_keyframe,
            data,
        };
        self.send_message(&message).await
    }

    /// 发送心跳 Ping
    pub async fn send_ping(&mut self) -> Result<()> {
        self.send_message(&Message::Ping).await
    }

    /// 发送消息
    async fn send_message(&mut self, message: &Message) -> Result<()> {
        let stream = self
            .ws_stream
            .as_mut()
            .ok_or_else(|| anyhow!("Not connected"))?;

        let packet = Packet::new(message.clone());
        let data = packet.encode()?;

        stream
            .send(WsMessage::Binary(data))
            .await
            .map_err(|e| anyhow!("Failed to send message: {}", e))?;

        Ok(())
    }

    /// 接收消息
    async fn receive_message(&mut self) -> Result<Message> {
        let stream = self
            .ws_stream
            .as_mut()
            .ok_or_else(|| anyhow!("Not connected"))?;

        let msg = stream
            .next()
            .await
            .ok_or_else(|| anyhow!("Connection closed"))??;

        match msg {
            WsMessage::Binary(data) => {
                let packet = Packet::decode(&data)?;
                Ok(packet.message)
            }
            WsMessage::Close(_) => Err(anyhow!("Connection closed by peer")),
            _ => Err(anyhow!("Unexpected message type")),
        }
    }

    /// 启动心跳机制
    fn start_heartbeat(&mut self) {
        let (shutdown_tx, mut shutdown_rx) = mpsc::channel::<()>(1);
        self.shutdown_tx = Some(shutdown_tx);

        // 注意：这里不能直接使用 ws_stream，因为它会在心跳任务中被使用
        // 心跳将通过独立的 Ping 消息发送，不需要在这里处理
        // 实际的心跳发送将在主消息循环中处理

        let handle = tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(HEARTBEAT_INTERVAL_SECS));
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            loop {
                tokio::select! {
                    _ = ticker.tick() => {
                        // 心跳逻辑将在主消息循环中处理
                        tracing::debug!("Heartbeat tick");
                    }
                    _ = shutdown_rx.recv() => {
                        tracing::debug!("Heartbeat task shutting down");
                        break;
                    }
                }
            }
        });

        self.heartbeat_handle = Some(handle);
    }

    /// 停止心跳
    async fn stop_heartbeat(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(()).await;
        }
        if let Some(handle) = self.heartbeat_handle.take() {
            handle.abort();
        }
    }
}

impl Drop for NetworkClient {
    fn drop(&mut self) {
        if let Some(handle) = self.heartbeat_handle.take() {
            handle.abort();
        }
    }
}

/// 连接信息
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub agent_id: String,
    pub address: SocketAddr,
    pub connected_at: chrono::DateTime<chrono::Utc>,
}

/// 网络服务器（主控端使用）
pub struct NetworkServer {
    port: u16,
    connections: Arc<RwLock<HashMap<String, Arc<Mutex<WsServerStream>>>>>,
    listener_handle: Option<tokio::task::JoinHandle<()>>,
    shutdown_tx: Option<mpsc::Sender<()>>,
    message_tx: mpsc::Sender<(String, Message, Option<String>)>,
    message_rx: Option<mpsc::Receiver<(String, Message, Option<String>)>>,
}

impl NetworkServer {
    /// 创建新的网络服务器
    pub fn new(port: u16) -> Self {
        let (message_tx, message_rx) = mpsc::channel::<(String, Message, Option<String>)>(100);
        Self {
            port,
            connections: Arc::new(RwLock::new(HashMap::new())),
            listener_handle: None,
            shutdown_tx: None,
            message_tx,
            message_rx: Some(message_rx),
        }
    }

    /// 启动服务器
    pub async fn start(&mut self) -> Result<()> {
        tracing::info!("Starting server on port {}", self.port);

        let addr = format!("0.0.0.0:{}", self.port);
        let listener = TcpListener::bind(&addr)
            .await
            .map_err(|e| anyhow!("Failed to bind to {}: {}", addr, e))?;

        tracing::info!("Server listening on {}", addr);

        let (shutdown_tx, mut shutdown_rx) = mpsc::channel::<()>(1);
        self.shutdown_tx = Some(shutdown_tx);

        let connections = self.connections.clone();
        let message_tx = self.message_tx.clone();

        let handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    result = listener.accept() => {
                        match result {
                            Ok((stream, addr)) => {
                                tracing::info!("New connection from {}", addr);
                                let connections = connections.clone();
                                let message_tx = message_tx.clone();
                                tokio::spawn(async move {
                                    if let Err(e) = Self::handle_connection(stream, addr, connections, message_tx).await {
                                        tracing::error!("Connection error: {}", e);
                                    }
                                });
                            }
                            Err(e) => {
                                tracing::error!("Failed to accept connection: {}", e);
                            }
                        }
                    }
                    _ = shutdown_rx.recv() => {
                        tracing::info!("Server shutting down");
                        break;
                    }
                }
            }
        });

        self.listener_handle = Some(handle);
        Ok(())
    }

    /// 停止服务器
    pub async fn stop(&mut self) -> Result<()> {
        tracing::info!("Stopping server");

        // 发送关闭信号
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(()).await;
        }

        // 等待监听任务结束
        if let Some(handle) = self.listener_handle.take() {
            handle.abort();
        }

        // 关闭所有连接
        let mut connections = self.connections.write().await;
        for (agent_id, stream) in connections.drain() {
            tracing::info!("Closing connection to agent {}", agent_id);
            let mut stream = stream.lock().await;
            let _ = stream.close(None).await;
        }

        Ok(())
    }

    /// 获取消息接收器
    pub fn take_message_receiver(&mut self) -> Option<mpsc::Receiver<(String, Message, Option<String>)>> {
        self.message_rx.take()
    }

    /// 发送消息给指定被控端
    pub async fn send_message(&self, agent_id: &str, message: &Message) -> Result<()> {
        let connections = self.connections.read().await;
        let stream = connections
            .get(agent_id)
            .ok_or_else(|| anyhow!("Agent {} not connected", agent_id))?;

        let mut stream = stream.lock().await;
        let packet = Packet::new(message.clone());
        let data = packet.encode()?;

        stream
            .send(WsMessage::Binary(data))
            .await
            .map_err(|e| anyhow!("Failed to send message: {}", e))?;

        Ok(())
    }

    /// 广播消息给所有被控端
    pub async fn broadcast_message(&self, message: &Message) -> Result<()> {
        let connections = self.connections.read().await;
        let packet = Packet::new(message.clone());
        let data = packet.encode()?;

        for (agent_id, stream) in connections.iter() {
            let mut stream = stream.lock().await;
            if let Err(e) = stream.send(WsMessage::Binary(data.clone())).await {
                tracing::error!("Failed to send message to agent {}: {}", agent_id, e);
            }
        }

        Ok(())
    }

    /// 断开指定被控端
    pub async fn disconnect_agent(&self, agent_id: &str) -> Result<()> {
        let mut connections = self.connections.write().await;
        if let Some(stream) = connections.remove(agent_id) {
            let mut stream = stream.lock().await;
            let disconnect_msg = Packet::new(Message::Disconnect {
                reason: "Disconnected by controller".to_string(),
            });
            if let Ok(data) = disconnect_msg.encode() {
                let _ = stream.send(WsMessage::Binary(data)).await;
            }
            let _ = stream.close(None).await;
            tracing::info!("Disconnected agent {}", agent_id);
            Ok(())
        } else {
            Err(anyhow!("Agent {} not found", agent_id))
        }
    }

    /// 获取已连接的被控端列表
    pub async fn get_connected_agents(&self) -> Vec<String> {
        let connections = self.connections.read().await;
        connections.keys().cloned().collect()
    }

    /// 处理单个连接
    async fn handle_connection(
        stream: TcpStream,
        addr: SocketAddr,
        connections: Arc<RwLock<HashMap<String, Arc<Mutex<WsServerStream>>>>>,
        message_tx: mpsc::Sender<(String, Message, Option<String>)>,
    ) -> Result<()> {
        // 升级为 WebSocket 连接
        let ws_stream = accept_async(stream)
            .await
            .map_err(|e| anyhow!("WebSocket handshake failed: {}", e))?;

        let ws_stream = Arc::new(Mutex::new(ws_stream));
        let ws_stream_clone = ws_stream.clone();

        // 等待连接请求
        let agent_id = {
            let mut stream = ws_stream.lock().await;
            let msg = timeout(Duration::from_secs(10), stream.next())
                .await
                .map_err(|_| anyhow!("Connection request timeout"))?
                .ok_or_else(|| anyhow!("Connection closed"))??;

            match msg {
                WsMessage::Binary(data) => {
                    let packet = Packet::decode(&data)?;
                    match packet.message {
                        Message::ConnectionRequest { agent_id, password, .. } => {
                            tracing::info!(
                                "Connection request from agent {} at {}",
                                agent_id,
                                addr
                            );

                            // 发送接受响应
                            let response = Packet::new(Message::ConnectionResponse {
                                accepted: true,
                                reason: None,
                            });
                            let response_data = response.encode()?;
                            stream.send(WsMessage::Binary(response_data)).await?;

                            // 转发 ConnectionRequest 给 ConnectionManager，携带真实客户端地址
                            let _ = message_tx.send((
                                agent_id.clone(),
                                Message::ConnectionRequest { agent_id: agent_id.clone(), password },
                                Some(addr.to_string()),
                            )).await;

                            Ok(agent_id)
                        }
                        _ => Err(anyhow!("Expected ConnectionRequest")),
                    }
                }
                _ => Err(anyhow!("Expected binary message")),
            }
        }?;

        // 添加到连接列表
        {
            let mut conns = connections.write().await;
            conns.insert(agent_id.clone(), ws_stream_clone);
        }

        tracing::info!("Agent {} connected from {}", agent_id, addr);

        // 启动心跳监控和消息接收
        let agent_id_clone = agent_id.clone();
        let connections_clone = connections.clone();
        let message_tx_clone = message_tx.clone();
        tokio::spawn(async move {
            if let Err(e) =
                Self::handle_messages(ws_stream, agent_id_clone.clone(), message_tx_clone.clone()).await
            {
                tracing::error!("Message handling error for agent {}: {}", agent_id_clone, e);
            }

            // 连接断开，从列表中移除
            let mut conns = connections_clone.write().await;
            conns.remove(&agent_id_clone);
            tracing::info!("Agent {} disconnected", agent_id_clone);

            // 通知 ConnectionManager 连接已断开
            let _ = message_tx_clone.send((
                agent_id_clone.clone(),
                Message::Disconnect { reason: "Connection closed".to_string() },
                None,
            )).await;
        });

        Ok(())
    }

    /// 处理消息接收和心跳
    async fn handle_messages(
        ws_stream: Arc<Mutex<WsServerStream>>,
        agent_id: String,
        message_tx: mpsc::Sender<(String, Message, Option<String>)>,
    ) -> Result<()> {
        let mut last_heartbeat = tokio::time::Instant::now();
        let mut heartbeat_checker = interval(Duration::from_secs(10));
        heartbeat_checker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                _ = heartbeat_checker.tick() => {
                    // 检查心跳超时
                    if last_heartbeat.elapsed() > Duration::from_secs(HEARTBEAT_TIMEOUT_SECS) {
                        tracing::warn!("Agent {} heartbeat timeout", agent_id);
                        return Err(anyhow!("Heartbeat timeout"));
                    }
                }
                result = async {
                    let mut stream = ws_stream.lock().await;
                    stream.next().await
                } => {
                    match result {
                        Some(Ok(msg)) => {
                            match msg {
                                WsMessage::Binary(data) => {
                                    let packet = Packet::decode(&data)?;
                                    match &packet.message {
                                        Message::Ping => {
                                            // 响应 Pong
                                            last_heartbeat = tokio::time::Instant::now();
                                            let pong = Packet::new(Message::Pong);
                                            let pong_data = pong.encode()?;
                                            let mut stream = ws_stream.lock().await;
                                            stream.send(WsMessage::Binary(pong_data)).await?;
                                            tracing::debug!("Responded to ping from agent {}", agent_id);
                                        }
                                        Message::Pong => {
                                            last_heartbeat = tokio::time::Instant::now();
                                            tracing::debug!("Received pong from agent {}", agent_id);
                                        }
                                        _ => {
                                            // 转发其他消息
                                            message_tx.send((agent_id.clone(), packet.message, None)).await?;
                                        }
                                    }
                                }
                                WsMessage::Close(_) => {
                                    tracing::info!("Agent {} closed connection", agent_id);
                                    return Ok(());
                                }
                                _ => {}
                            }
                        }
                        Some(Err(e)) => {
                            return Err(anyhow!("WebSocket error: {}", e));
                        }
                        None => {
                            tracing::info!("Agent {} connection closed", agent_id);
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
}
