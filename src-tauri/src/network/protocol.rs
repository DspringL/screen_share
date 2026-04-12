// 网络协议定义

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// 协议魔数 - "SS" for Screen Sharing
pub const PROTOCOL_MAGIC: u16 = 0x5353;

/// 协议消息类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
        is_keyframe: bool,
        data: Vec<u8>,
    },
    /// 设置画质级别
    SetQualityLevel {
        level: QualityLevel,
    },
    /// 心跳
    Ping,
    Pong,
}

/// 画质级别
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum QualityLevel {
    /// 流畅模式 - 低带宽优化
    Smooth,
    /// 平衡模式 - 平衡质量和带宽
    Balanced,
    /// 原始质量 - 最高画质
    Original,
}

/// 消息类型枚举值
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    ConnectionRequest = 1,
    ConnectionResponse = 2,
    Disconnect = 3,
    FrameData = 4,
    SetQualityLevel = 5,
    Ping = 6,
    Pong = 7,
}

impl MessageType {
    /// 从 u8 转换为 MessageType
    pub fn from_u8(value: u8) -> Result<Self, ProtocolError> {
        match value {
            1 => Ok(MessageType::ConnectionRequest),
            2 => Ok(MessageType::ConnectionResponse),
            3 => Ok(MessageType::Disconnect),
            4 => Ok(MessageType::FrameData),
            5 => Ok(MessageType::SetQualityLevel),
            6 => Ok(MessageType::Ping),
            7 => Ok(MessageType::Pong),
            _ => Err(ProtocolError::InvalidMessageType(value)),
        }
    }

    /// 转换为 u8
    pub fn to_u8(self) -> u8 {
        self as u8
    }
}

impl Message {
    /// 获取消息类型
    pub fn message_type(&self) -> MessageType {
        match self {
            Message::ConnectionRequest { .. } => MessageType::ConnectionRequest,
            Message::ConnectionResponse { .. } => MessageType::ConnectionResponse,
            Message::Disconnect { .. } => MessageType::Disconnect,
            Message::FrameData { .. } => MessageType::FrameData,
            Message::SetQualityLevel { .. } => MessageType::SetQualityLevel,
            Message::Ping => MessageType::Ping,
            Message::Pong => MessageType::Pong,
        }
    }
}

/// 协议数据包
///
/// 二进制格式：
/// ```text
/// ┌────────────┬────────────┬────────────┬────────────────┐
/// │ Magic (2B) │ Type (1B)  │ Length (4B)│ Payload (N)    │
/// └────────────┴────────────┴────────────┴────────────────┘
/// ```
///
/// - Magic: 0x5353 ("SS" for Screen Sharing) - 大端序
/// - Type: 消息类型枚举值
/// - Length: Payload 长度（大端序）
/// - Payload: 消息内容（使用 bincode 序列化）
#[derive(Debug, Clone)]
pub struct Packet {
    pub message: Message,
}

impl Packet {
    /// 创建新的数据包
    pub fn new(message: Message) -> Self {
        Self { message }
    }

    /// 将数据包编码为二进制格式
    ///
    /// # 错误
    ///
    /// 如果序列化失败，返回 `ProtocolError::SerializationError`
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        // 序列化消息内容
        let payload = bincode::serialize(&self.message)
            .map_err(|e| ProtocolError::SerializationError(e.to_string()))?;

        let payload_len = payload.len() as u32;
        let message_type = self.message.message_type().to_u8();

        // 构建完整数据包
        let mut packet = Vec::with_capacity(2 + 1 + 4 + payload.len());

        // Magic (2 bytes, big-endian)
        packet.extend_from_slice(&PROTOCOL_MAGIC.to_be_bytes());

        // Type (1 byte)
        packet.push(message_type);

        // Length (4 bytes, big-endian)
        packet.extend_from_slice(&payload_len.to_be_bytes());

        // Payload
        packet.extend_from_slice(&payload);

        Ok(packet)
    }

    /// 从二进制数据解码数据包
    ///
    /// # 错误
    ///
    /// - 如果数据长度不足，返回 `ProtocolError::InvalidPacketLength`
    /// - 如果魔数不匹配，返回 `ProtocolError::InvalidMagic`
    /// - 如果消息类型无效，返回 `ProtocolError::InvalidMessageType`
    /// - 如果反序列化失败，返回 `ProtocolError::DeserializationError`
    pub fn decode(data: &[u8]) -> Result<Self, ProtocolError> {
        // 检查最小长度：Magic(2) + Type(1) + Length(4) = 7 bytes
        if data.len() < 7 {
            return Err(ProtocolError::InvalidPacketLength {
                expected: 7,
                actual: data.len(),
            });
        }

        // 解析 Magic
        let magic = u16::from_be_bytes([data[0], data[1]]);
        if magic != PROTOCOL_MAGIC {
            return Err(ProtocolError::InvalidMagic {
                expected: PROTOCOL_MAGIC,
                actual: magic,
            });
        }

        // 解析 Type
        let message_type = MessageType::from_u8(data[2])?;

        // 解析 Length
        let payload_len = u32::from_be_bytes([data[3], data[4], data[5], data[6]]) as usize;

        // 检查数据长度是否匹配
        let expected_total_len = 7 + payload_len;
        if data.len() < expected_total_len {
            return Err(ProtocolError::InvalidPacketLength {
                expected: expected_total_len,
                actual: data.len(),
            });
        }

        // 解析 Payload
        let payload = &data[7..7 + payload_len];
        let message: Message = bincode::deserialize(payload)
            .map_err(|e| ProtocolError::DeserializationError(e.to_string()))?;

        // 验证消息类型是否匹配
        if message.message_type() != message_type {
            return Err(ProtocolError::MessageTypeMismatch {
                header: message_type,
                payload: message.message_type(),
            });
        }

        Ok(Self { message })
    }
}

/// 协议错误类型
#[derive(Debug, Error, Clone, PartialEq)]
pub enum ProtocolError {
    /// 无效的数据包长度
    #[error("Invalid packet length: expected at least {expected}, got {actual}")]
    InvalidPacketLength { expected: usize, actual: usize },

    /// 无效的魔数
    #[error("Invalid magic number: expected 0x{expected:04X}, got 0x{actual:04X}")]
    InvalidMagic { expected: u16, actual: u16 },

    /// 无效的消息类型
    #[error("Invalid message type: {0}")]
    InvalidMessageType(u8),

    /// 消息类型不匹配
    #[error("Message type mismatch: header={header:?}, payload={payload:?}")]
    MessageTypeMismatch {
        header: MessageType,
        payload: MessageType,
    },

    /// 序列化错误
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// 反序列化错误
    #[error("Deserialization error: {0}")]
    DeserializationError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_type_conversion() {
        // 测试所有消息类型的转换
        let types = vec![
            MessageType::ConnectionRequest,
            MessageType::ConnectionResponse,
            MessageType::Disconnect,
            MessageType::FrameData,
            MessageType::SetQualityLevel,
            MessageType::Ping,
            MessageType::Pong,
        ];

        for msg_type in types {
            let byte = msg_type.to_u8();
            let converted = MessageType::from_u8(byte).unwrap();
            assert_eq!(msg_type, converted);
        }
    }

    #[test]
    fn test_invalid_message_type() {
        let result = MessageType::from_u8(99);
        assert!(matches!(result, Err(ProtocolError::InvalidMessageType(99))));
    }

    #[test]
    fn test_packet_encode_decode_ping() {
        let message = Message::Ping;
        let packet = Packet::new(message.clone());

        let encoded = packet.encode().unwrap();
        let decoded = Packet::decode(&encoded).unwrap();

        assert_eq!(decoded.message, message);
    }

    #[test]
    fn test_packet_encode_decode_connection_request() {
        let message = Message::ConnectionRequest {
            agent_id: "test-agent-123".to_string(),
            password: Some("secret".to_string()),
        };
        let packet = Packet::new(message.clone());

        let encoded = packet.encode().unwrap();
        let decoded = Packet::decode(&encoded).unwrap();

        assert_eq!(decoded.message, message);
    }

    #[test]
    fn test_packet_encode_decode_frame_data() {
        let message = Message::FrameData {
            agent_id: "agent-1".to_string(),
            sequence: 42,
            timestamp: 1234567890,
            is_keyframe: true,
            data: vec![1, 2, 3, 4, 5],
        };
        let packet = Packet::new(message.clone());

        let encoded = packet.encode().unwrap();
        let decoded = Packet::decode(&encoded).unwrap();

        assert_eq!(decoded.message, message);
    }

    #[test]
    fn test_packet_decode_invalid_magic() {
        let data = vec![0xFF, 0xFF, 1, 0, 0, 0, 0];
        let result = Packet::decode(&data);

        assert!(matches!(
            result,
            Err(ProtocolError::InvalidMagic { expected: 0x5353, actual: 0xFFFF })
        ));
    }

    #[test]
    fn test_packet_decode_invalid_length() {
        let data = vec![0x53, 0x53, 1]; // 只有 3 字节
        let result = Packet::decode(&data);

        assert!(matches!(
            result,
            Err(ProtocolError::InvalidPacketLength { expected: 7, actual: 3 })
        ));
    }

    #[test]
    fn test_packet_decode_invalid_message_type() {
        let data = vec![0x53, 0x53, 99, 0, 0, 0, 0]; // 无效的消息类型 99
        let result = Packet::decode(&data);

        assert!(matches!(result, Err(ProtocolError::InvalidMessageType(99))));
    }

    #[test]
    fn test_quality_level_serialization() {
        let levels = vec![
            QualityLevel::Smooth,
            QualityLevel::Balanced,
            QualityLevel::Original,
        ];

        for level in levels {
            let message = Message::SetQualityLevel { level };
            let packet = Packet::new(message.clone());

            let encoded = packet.encode().unwrap();
            let decoded = Packet::decode(&encoded).unwrap();

            assert_eq!(decoded.message, message);
        }
    }
}
