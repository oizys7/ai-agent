//! AI Agent 助手库
//! 提供多AI供应商支持和统一接口

pub mod models;
pub mod providers;

// 重新导出主要类型，便于外部使用
pub use models::{ChatRequest, ChatResponse, Message, MessageRole, Usage, Result, Error};
pub use providers::AIProvider;