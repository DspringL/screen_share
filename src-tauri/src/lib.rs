// 共享库入口，供 GUI 和 CLI 模式使用
// 这些模块包含完整的公开 API，部分在当前 binary 中未直接调用，属于预留接口
#![allow(dead_code, unused_imports)]

pub mod agent;
pub mod capture;
pub mod codec;
pub mod config;
pub mod controller;
pub mod error;
pub mod logging;
pub mod network;
pub mod session;

// 重新导出常用类型
pub use agent::AgentManager;
pub use capture::CaptureManager;
pub use config::{AgentConfig, ControllerConfig};
pub use controller::{ConnectionManager, ControllerManager, DisplayManager};
pub use error::{AppError, AuthError, CaptureError, CodecError, NetworkError, ProtocolError, SessionError};
pub use logging::{init_cli_logging, init_default_logging, init_logging, LogConfig, LogLevel};
pub use network::protocol::Message;
pub use session::SessionManager;
