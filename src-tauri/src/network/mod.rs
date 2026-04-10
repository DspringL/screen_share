// 网络通信模块

pub mod protocol;

use anyhow::Result;

/// 网络客户端（被控端使用）
pub struct NetworkClient {
    // TODO: WebSocket 连接
}

impl NetworkClient {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn connect(&mut self, address: &str) -> Result<()> {
        tracing::info!("Connecting to {}", address);
        // TODO: 实现 WebSocket 连接
        Ok(())
    }

    pub async fn disconnect(&mut self) -> Result<()> {
        tracing::info!("Disconnecting");
        // TODO: 实现断开连接
        Ok(())
    }

    pub async fn send_frame(&mut self, _data: &[u8]) -> Result<()> {
        // TODO: 发送帧数据
        Ok(())
    }
}

/// 网络服务器（主控端使用）
pub struct NetworkServer {
    port: u16,
}

impl NetworkServer {
    pub fn new(port: u16) -> Self {
        Self { port }
    }

    pub async fn start(&mut self) -> Result<()> {
        tracing::info!("Starting server on port {}", self.port);
        // TODO: 实现 WebSocket 服务器
        Ok(())
    }

    pub async fn stop(&mut self) -> Result<()> {
        tracing::info!("Stopping server");
        // TODO: 实现停止服务器
        Ok(())
    }
}
