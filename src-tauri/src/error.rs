// 错误类型定义

use std::fmt;

/// 协议错误类型
#[derive(Debug)]
pub enum ProtocolError {
    /// 无效的消息类型
    InvalidMessageType(u8),
    /// 无效的魔数
    InvalidMagic([u8; 4]),
    /// 消息长度不匹配
    InvalidLength { expected: usize, actual: usize },
    /// 序列化错误
    SerializationError(String),
    /// 反序列化错误
    DeserializationError(String),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMessageType(t) => write!(f, "无效的消息类型: {}", t),
            Self::InvalidMagic(magic) => write!(f, "无效的魔数: {:?}", magic),
            Self::InvalidLength { expected, actual } => {
                write!(f, "消息长度不匹配: 期望 {}, 实际 {}", expected, actual)
            }
            Self::SerializationError(msg) => write!(f, "序列化错误: {}", msg),
            Self::DeserializationError(msg) => write!(f, "反序列化错误: {}", msg),
        }
    }
}

impl std::error::Error for ProtocolError {}

/// 网络错误类型
#[derive(Debug)]
pub enum NetworkError {
    /// 连接失败
    ConnectionFailed(String),
    /// 连接超时
    ConnectionTimeout,
    /// 连接已断开
    Disconnected,
    /// 发送失败
    SendFailed(String),
    /// 接收失败
    ReceiveFailed(String),
    /// 心跳超时
    HeartbeatTimeout,
    /// 协议错误
    Protocol(ProtocolError),
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConnectionFailed(msg) => write!(f, "连接失败: {}", msg),
            Self::ConnectionTimeout => write!(f, "连接超时"),
            Self::Disconnected => write!(f, "连接已断开"),
            Self::SendFailed(msg) => write!(f, "发送失败: {}", msg),
            Self::ReceiveFailed(msg) => write!(f, "接收失败: {}", msg),
            Self::HeartbeatTimeout => write!(f, "心跳超时"),
            Self::Protocol(err) => write!(f, "协议错误: {}", err),
        }
    }
}

impl std::error::Error for NetworkError {}

impl From<ProtocolError> for NetworkError {
    fn from(err: ProtocolError) -> Self {
        Self::Protocol(err)
    }
}

/// 捕获错误类型
#[derive(Debug)]
pub enum CaptureError {
    /// 初始化失败
    InitializationFailed(String),
    /// 捕获失败
    CaptureFailed(String),
    /// 不支持的平台
    UnsupportedPlatform,
    /// 显示器未找到
    DisplayNotFound,
    /// 权限不足
    PermissionDenied,
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InitializationFailed(msg) => write!(f, "初始化失败: {}", msg),
            Self::CaptureFailed(msg) => write!(f, "捕获失败: {}", msg),
            Self::UnsupportedPlatform => write!(f, "不支持的平台"),
            Self::DisplayNotFound => write!(f, "显示器未找到"),
            Self::PermissionDenied => write!(f, "权限不足，请授予屏幕录制权限"),
        }
    }
}

impl std::error::Error for CaptureError {}

/// 编解码错误类型
#[derive(Debug)]
pub enum CodecError {
    /// 编码器初始化失败
    EncoderInitFailed(String),
    /// 解码器初始化失败
    DecoderInitFailed(String),
    /// 编码失败
    EncodeFailed(String),
    /// 解码失败
    DecodeFailed(String),
    /// 不支持的格式
    UnsupportedFormat(String),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EncoderInitFailed(msg) => write!(f, "编码器初始化失败: {}", msg),
            Self::DecoderInitFailed(msg) => write!(f, "解码器初始化失败: {}", msg),
            Self::EncodeFailed(msg) => write!(f, "编码失败: {}", msg),
            Self::DecodeFailed(msg) => write!(f, "解码失败: {}", msg),
            Self::UnsupportedFormat(fmt) => write!(f, "不支持的格式: {}", fmt),
        }
    }
}

impl std::error::Error for CodecError {}

/// 会话错误类型
#[derive(Debug)]
pub enum SessionError {
    /// 会话未找到
    NotFound,
    /// 会话已存在
    AlreadyExists,
    /// 会话已过期
    Expired,
    /// 持久化失败
    PersistenceFailed(String),
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "会话未找到"),
            Self::AlreadyExists => write!(f, "会话已存在"),
            Self::Expired => write!(f, "会话已过期"),
            Self::PersistenceFailed(msg) => write!(f, "持久化失败: {}", msg),
        }
    }
}

impl std::error::Error for SessionError {}

/// 认证错误类型
#[derive(Debug)]
pub enum AuthError {
    /// 密码错误
    InvalidPassword,
    /// 密码未提供
    PasswordRequired,
    /// 连接被拒绝
    ConnectionRejected(String),
    /// 等待确认
    PendingConfirmation,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPassword => write!(f, "密码错误"),
            Self::PasswordRequired => write!(f, "需要密码"),
            Self::ConnectionRejected(reason) => write!(f, "连接被拒绝: {}", reason),
            Self::PendingConfirmation => write!(f, "等待手动确认"),
        }
    }
}

impl std::error::Error for AuthError {}

/// 应用程序错误类型（统一错误类型）
#[derive(Debug)]
pub enum AppError {
    /// 网络错误
    Network(NetworkError),
    /// 捕获错误
    Capture(CaptureError),
    /// 编解码错误
    Codec(CodecError),
    /// 会话错误
    Session(SessionError),
    /// 认证错误
    Auth(AuthError),
    /// 配置错误
    Config(String),
    /// IO 错误
    Io(std::io::Error),
    /// 其他错误
    Other(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(err) => write!(f, "网络错误: {}", err),
            Self::Capture(err) => write!(f, "捕获错误: {}", err),
            Self::Codec(err) => write!(f, "编解码错误: {}", err),
            Self::Session(err) => write!(f, "会话错误: {}", err),
            Self::Auth(err) => write!(f, "认证错误: {}", err),
            Self::Config(msg) => write!(f, "配置错误: {}", msg),
            Self::Io(err) => write!(f, "IO 错误: {}", err),
            Self::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl From<NetworkError> for AppError {
    fn from(err: NetworkError) -> Self {
        Self::Network(err)
    }
}

impl From<CaptureError> for AppError {
    fn from(err: CaptureError) -> Self {
        Self::Capture(err)
    }
}

impl From<CodecError> for AppError {
    fn from(err: CodecError) -> Self {
        Self::Codec(err)
    }
}

impl From<SessionError> for AppError {
    fn from(err: SessionError) -> Self {
        Self::Session(err)
    }
}

impl From<AuthError> for AppError {
    fn from(err: AuthError) -> Self {
        Self::Auth(err)
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        Self::Other(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_error_display() {
        let err = ProtocolError::InvalidMessageType(99);
        assert_eq!(err.to_string(), "无效的消息类型: 99");

        let err = ProtocolError::InvalidMagic([0x00, 0x01, 0x02, 0x03]);
        assert!(err.to_string().contains("无效的魔数"));
    }

    #[test]
    fn test_network_error_display() {
        let err = NetworkError::ConnectionFailed("timeout".to_string());
        assert_eq!(err.to_string(), "连接失败: timeout");

        let err = NetworkError::ConnectionTimeout;
        assert_eq!(err.to_string(), "连接超时");
    }

    #[test]
    fn test_capture_error_display() {
        let err = CaptureError::PermissionDenied;
        assert!(err.to_string().contains("权限不足"));
    }

    #[test]
    fn test_app_error_conversion() {
        let net_err = NetworkError::Disconnected;
        let app_err: AppError = net_err.into();
        assert!(matches!(app_err, AppError::Network(_)));

        let cap_err = CaptureError::DisplayNotFound;
        let app_err: AppError = cap_err.into();
        assert!(matches!(app_err, AppError::Capture(_)));
    }
}

/// 错误恢复策略
/// 
/// # 示例
/// 
/// ```rust
/// use screenshare_lib::error::ErrorRecovery;
/// 
/// #[tokio::main]
/// async fn main() {
///     let mut recovery = ErrorRecovery::new(3, 100);
///     
///     // 同步操作重试
///     let result = recovery.retry_with_backoff(|| {
///         // 尝试执行可能失败的操作
///         Ok::<_, String>("成功")
///     }).await;
///     
///     // 异步操作重试
///     let result = recovery.retry_async_with_backoff(|| async {
///         // 尝试执行异步操作
///         Ok::<_, String>("成功")
///     }).await;
/// }
/// ```
pub struct ErrorRecovery {
    retry_count: u32,
    max_retries: u32,
    backoff_ms: u64,
}

impl ErrorRecovery {
    /// 创建新的错误恢复策略
    pub fn new(max_retries: u32, initial_backoff_ms: u64) -> Self {
        Self {
            retry_count: 0,
            max_retries,
            backoff_ms: initial_backoff_ms,
        }
    }

    /// 使用默认配置创建（最多重试3次，初始退避100ms）
    pub fn default_config() -> Self {
        Self::new(3, 100)
    }

    /// 重置重试计数器
    pub fn reset(&mut self) {
        self.retry_count = 0;
        self.backoff_ms = 100; // 重置为初始值
    }

    /// 检查是否还可以重试
    pub fn can_retry(&self) -> bool {
        self.retry_count < self.max_retries
    }

    /// 获取当前重试次数
    pub fn retry_count(&self) -> u32 {
        self.retry_count
    }

    /// 使用指数退避策略重试操作
    pub async fn retry_with_backoff<F, T, E>(&mut self, mut f: F) -> Result<T, E>
    where
        F: FnMut() -> Result<T, E>,
    {
        loop {
            match f() {
                Ok(result) => {
                    self.reset();
                    return Ok(result);
                }
                Err(_e) if self.can_retry() => {
                    self.retry_count += 1;
                    tracing::warn!(
                        "操作失败，将在 {}ms 后重试 ({}/{})",
                        self.backoff_ms,
                        self.retry_count,
                        self.max_retries
                    );
                    tokio::time::sleep(tokio::time::Duration::from_millis(self.backoff_ms)).await;
                    self.backoff_ms *= 2; // 指数退避
                }
                Err(e) => {
                    tracing::error!("操作失败，已达到最大重试次数 ({})", self.max_retries);
                    self.reset();
                    return Err(e);
                }
            }
        }
    }

    /// 使用指数退避策略重试异步操作
    pub async fn retry_async_with_backoff<F, Fut, T, E>(&mut self, mut f: F) -> Result<T, E>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T, E>>,
    {
        loop {
            match f().await {
                Ok(result) => {
                    self.reset();
                    return Ok(result);
                }
                Err(_e) if self.can_retry() => {
                    self.retry_count += 1;
                    tracing::warn!(
                        "异步操作失败，将在 {}ms 后重试 ({}/{})",
                        self.backoff_ms,
                        self.retry_count,
                        self.max_retries
                    );
                    tokio::time::sleep(tokio::time::Duration::from_millis(self.backoff_ms)).await;
                    self.backoff_ms *= 2; // 指数退避
                }
                Err(e) => {
                    tracing::error!("异步操作失败，已达到最大重试次数 ({})", self.max_retries);
                    self.reset();
                    return Err(e);
                }
            }
        }
    }
}

impl Default for ErrorRecovery {
    fn default() -> Self {
        Self::new(3, 100)
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;

    #[test]
    fn test_error_recovery_creation() {
        let recovery = ErrorRecovery::new(3, 100);
        assert_eq!(recovery.retry_count(), 0);
        assert!(recovery.can_retry());
    }

    #[test]
    fn test_error_recovery_default() {
        let recovery = ErrorRecovery::default();
        assert_eq!(recovery.retry_count(), 0);
        assert_eq!(recovery.max_retries, 3);
        assert_eq!(recovery.backoff_ms, 100);
    }

    #[test]
    fn test_can_retry() {
        let mut recovery = ErrorRecovery::new(2, 100);
        assert!(recovery.can_retry());
        
        recovery.retry_count = 1;
        assert!(recovery.can_retry());
        
        recovery.retry_count = 2;
        assert!(!recovery.can_retry());
    }

    #[test]
    fn test_reset() {
        let mut recovery = ErrorRecovery::new(3, 100);
        recovery.retry_count = 2;
        recovery.backoff_ms = 400;
        
        recovery.reset();
        assert_eq!(recovery.retry_count(), 0);
        assert_eq!(recovery.backoff_ms, 100);
    }

    #[tokio::test]
    async fn test_retry_with_backoff_success() {
        let mut recovery = ErrorRecovery::new(3, 10);
        let mut attempts = 0;
        
        let result = recovery
            .retry_with_backoff(|| {
                attempts += 1;
                if attempts < 2 {
                    Err("失败")
                } else {
                    Ok("成功")
                }
            })
            .await;
        
        assert_eq!(result, Ok("成功"));
        assert_eq!(attempts, 2);
        assert_eq!(recovery.retry_count(), 0); // 应该被重置
    }

    #[tokio::test]
    async fn test_retry_with_backoff_max_retries() {
        let mut recovery = ErrorRecovery::new(2, 10);
        let mut attempts = 0;
        
        let result = recovery
            .retry_with_backoff(|| {
                attempts += 1;
                Err::<(), _>("失败")
            })
            .await;
        
        assert_eq!(result, Err("失败"));
        assert_eq!(attempts, 3); // 初始尝试 + 2次重试
        assert_eq!(recovery.retry_count(), 0); // 应该被重置
    }

    #[tokio::test]
    async fn test_retry_async_with_backoff() {
        use std::sync::{Arc, Mutex};
        
        let mut recovery = ErrorRecovery::new(3, 10);
        let attempts = Arc::new(Mutex::new(0));
        
        let attempts_clone = attempts.clone();
        let result = recovery
            .retry_async_with_backoff(|| {
                let attempts = attempts_clone.clone();
                async move {
                    let mut count = attempts.lock().unwrap();
                    *count += 1;
                    if *count < 2 {
                        Err("失败")
                    } else {
                        Ok("成功")
                    }
                }
            })
            .await;
        
        assert_eq!(result, Ok("成功"));
        assert_eq!(*attempts.lock().unwrap(), 2);
    }

    #[tokio::test]
    async fn test_exponential_backoff() {
        let mut recovery = ErrorRecovery::new(3, 100);
        let mut attempts = 0;
        
        let start = std::time::Instant::now();
        let _ = recovery
            .retry_with_backoff(|| {
                attempts += 1;
                Err::<(), _>("失败")
            })
            .await;
        let elapsed = start.elapsed();
        
        // 应该等待: 100ms + 200ms + 400ms = 700ms
        // 允许一些误差
        assert!(elapsed.as_millis() >= 600);
        assert_eq!(attempts, 4); // 初始 + 3次重试
    }
}
