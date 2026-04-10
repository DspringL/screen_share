// 网络协议定义

use serde::{Deserialize, Serialize};

/// 协议消息类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    /// 连接请求
    ConnectionRequest {
        agent_id: String,
        password: Option<String>,
    },
    /// 连接响应
    ConnectionResponse {
        accepted: bool,
        reason: Option<String>,
    },
    /// 断开连接
    Disconnect {
        reason: String,
    },
    /// 帧数据
    FrameData {
        agent_id: String,
        sequence: u64,
        timestamp: u64,
        #[serde(with = "serde_bytes")]
        data: Vec<u8>,
    },
    /// 设置画质级别
    SetQualityLevel {
        level: String,
    },
    /// 心跳
    Ping,
    Pong,
}

/// 协议魔数
pub const PROTOCOL_MAGIC: u16 = 0x5353; // "SS" for Screen Sharing

/// 消息类型枚举值
#[repr(u8)]
pub enum MessageType {
    ConnectionRequest = 1,
    ConnectionResponse = 2,
    Disconnect = 3,
    FrameData = 4,
    SetQualityLevel = 5,
    Ping = 6,
    Pong = 7,
}

// 用于序列化 Vec<u8> 的辅助模块
mod serde_bytes {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &Vec<u8>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Vec::<u8>::deserialize(deserializer)
    }
}
