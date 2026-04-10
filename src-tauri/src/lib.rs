// 共享库入口，供 GUI 和 CLI 模式使用

pub mod capture;
pub mod codec;
pub mod network;

// 重新导出常用类型
pub use capture::CaptureManager;
pub use network::protocol::Message;
