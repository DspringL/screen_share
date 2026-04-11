// 共享库入口，供 GUI 和 CLI 模式使用

pub mod agent;
pub mod capture;
pub mod codec;
pub mod controller;
pub mod network;
pub mod session;

// 重新导出常用类型
pub use agent::AgentManager;
pub use capture::CaptureManager;
pub use controller::ConnectionManager;
pub use network::protocol::Message;
pub use session::SessionManager;
